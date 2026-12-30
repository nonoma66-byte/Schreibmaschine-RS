use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use sm_core::taxo::{list_taxo_cards, TaxoDraft};
use sm_core::{analyze_commas, CommaHint, ProjectVocabulary, TextCoreSettings};
use sm_speech::{find_ort_dylib, shared_ort_environment};
use tauri::{AppHandle, Emitter};
use text_core::{
    check_chapter_consistency, check_confusables, detect_foreign_languages,
    entity_hit_to_taxo_draft, extract_entities_heuristic, extract_ner_entities,
    extract_time_expressions, filter_punctuation_to_comma_hints, find_duplicates,
    find_note_echoes, is_slot_installed, llm_models_dir, predict_punctuation,
    punctuate_transcript_strict, run_deterministic_workshop_task, scan_gguf_models,
    time_hit_to_taxo_draft, ByomModelInfo, CliLlamaLlmEngine, ConfusableHit, ConsistencyReport,
    DuplicateHit, EntityHit, LanguageHit, LlmRequest, LocalLlmEngine, NoteEchoHit, OnnxModelCache,
    TextCoreModuleStatus, TextCoreSlot, TextCoreStatusReport, TimeHit,
};

use crate::dictation_state::SpeechCoordinator;

#[derive(Debug, Clone, Serialize)]
pub struct AiStreamEvent {
    pub request_id: String,
    pub kind: String,
    pub text: String,
    pub stage: String,
    pub percent: f32,
}

#[derive(Debug, Clone, Serialize)]
struct AiStatusEvent {
    pub state: String,
    pub busy: bool,
    pub loaded_count: usize,
}

/// Zentraler Koordinator für `text_core` (T0–T6, ProjektGedächtnis, BYOM & RAM-Hygiene, Spec 021).
/// Teilt sich die einmalig von `sm-speech` initialisierte ONNX-Runtime (`ort`).
#[derive(Clone)]
pub struct TextCoreCoordinator {
    inner: Arc<TextCoreInner>,
}

struct TextCoreInner {
    cache: Mutex<OnnxModelCache>,
    byom: Mutex<CliLlamaLlmEngine>,
    data_dir: Mutex<Option<PathBuf>>,
    last_activity: Mutex<Option<Instant>>,
    auto_unload_secs: Mutex<u64>,
    state_label: Mutex<String>,
    busy: AtomicBool,
    cancel_flag: AtomicBool,
}

impl TextCoreCoordinator {
    pub fn new() -> Self {
        let inner = Arc::new(TextCoreInner {
            cache: Mutex::new(OnnxModelCache::new()),
            byom: Mutex::new(CliLlamaLlmEngine::new(PathBuf::new())),
            data_dir: Mutex::new(None),
            last_activity: Mutex::new(None),
            auto_unload_secs: Mutex::new(600),
            state_label: Mutex::new("Bereit".to_string()),
            busy: AtomicBool::new(false),
            cancel_flag: AtomicBool::new(false),
        });

        // Hintergrund-Wächter für automatisches Entladen bei Inaktivität (RAM-Schutz für Diktat)
        let weak = Arc::downgrade(&inner);
        let _ = thread::Builder::new()
            .name("sm-text-core-idle".to_string())
            .spawn(move || loop {
                thread::sleep(Duration::from_secs(15));
                let Some(state) = weak.upgrade() else {
                    break;
                };
                if state.busy.load(Ordering::Relaxed) {
                    continue;
                }
                let limit_secs = *state.auto_unload_secs.lock().unwrap_or_else(|e| e.into_inner());
                if limit_secs == 0 {
                    continue;
                }
                let should_unload = {
                    let guard = state.last_activity.lock().unwrap_or_else(|e| e.into_inner());
                    guard
                        .map(|t| t.elapsed() >= Duration::from_secs(limit_secs))
                        .unwrap_or(false)
                };
                if should_unload {
                    let mut cache = state.cache.lock().unwrap_or_else(|e| e.into_inner());
                    let unloaded = cache.unload_all();
                    if unloaded > 0 {
                        *state.last_activity.lock().unwrap_or_else(|e| e.into_inner()) = None;
                        *state.state_label.lock().unwrap_or_else(|e| e.into_inner()) =
                            "Bereit (RAM freigegeben)".to_string();
                    }
                }
            });

        Self { inner }
    }

    pub fn bind_data_dir(&self, data_dir: &Path) {
        let mut dd = self.inner.data_dir.lock().unwrap_or_else(|e| e.into_inner());
        if dd.as_deref() != Some(data_dir) {
            *dd = Some(data_dir.to_path_buf());
            let mut byom = self.inner.byom.lock().unwrap_or_else(|e| e.into_inner());
            byom.set_data_dir(data_dir.to_path_buf());
        }
    }

    pub fn touch(&self, auto_unload_secs: u64) {
        *self.inner.auto_unload_secs.lock().unwrap_or_else(|e| e.into_inner()) = auto_unload_secs;
        *self.inner.last_activity.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    }

    pub fn cancel(&self) {
        self.inner.cancel_flag.store(true, Ordering::SeqCst);
    }

    /// Entlädt alle aktiven `text_core`-ONNX-Modelle & das BYOM-Handle (z. B. beim Start von Diktat).
    pub fn unload_all(&self) -> usize {
        self.inner.cancel_flag.store(true, Ordering::Relaxed);
        let count = {
            let mut cache = self.inner.cache.lock().unwrap_or_else(|e| e.into_inner());
            cache.unload_all()
        };
        {
            let mut byom = self.inner.byom.lock().unwrap_or_else(|e| e.into_inner());
            byom.unload();
        }
        *self.inner.last_activity.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *self.inner.state_label.lock().unwrap_or_else(|e| e.into_inner()) = if count > 0 {
            "Bereit (RAM freigegeben)".to_string()
        } else {
            "Bereit".to_string()
        };
        count
    }

    fn emit_status(&self, app: &AppHandle, label: &str) {
        *self.inner.state_label.lock().unwrap_or_else(|e| e.into_inner()) = label.to_string();
        let loaded_count = self
            .inner
            .cache
            .lock()
            .map(|c| c.loaded_slots().len())
            .unwrap_or(0);
        let _ = app.emit(
            "ai://status",
            AiStatusEvent {
                state: label.to_string(),
                busy: self.inner.busy.load(Ordering::Relaxed),
                loaded_count,
            },
        );
    }

    pub fn status(&self, data_dir: &Path) -> TextCoreStatusReport {
        self.bind_data_dir(data_dir);
        let runtime_installed = find_ort_dylib(data_dir).is_some();
        let loaded_slots = self
            .inner
            .cache
            .lock()
            .map(|c| c.loaded_slots())
            .unwrap_or_default();
        let modules = vec![
            TextCoreModuleStatus {
                id: "t6_lang".to_string(),
                label: "T6 Spracherkennung".to_string(),
                installed: true,
                loaded: true,
                requires_onnx: false,
            },
            TextCoreModuleStatus {
                id: "t1_punct".to_string(),
                label: "T1 Stummer Komma-Lektor".to_string(),
                installed: runtime_installed && is_slot_installed(data_dir, TextCoreSlot::T1Punct),
                loaded: loaded_slots.contains(&TextCoreSlot::T1Punct),
                requires_onnx: true,
            },
            TextCoreModuleStatus {
                id: "t4_confusables".to_string(),
                label: "T4 Verwechslungs-Radar".to_string(),
                installed: runtime_installed
                    && is_slot_installed(data_dir, TextCoreSlot::T4Confusables),
                loaded: loaded_slots.contains(&TextCoreSlot::T4Confusables),
                requires_onnx: true,
            },
            TextCoreModuleStatus {
                id: "t2_ner".to_string(),
                label: "T2 Begriffs-/Namen-Radar".to_string(),
                installed: runtime_installed && is_slot_installed(data_dir, TextCoreSlot::T2Ner),
                loaded: loaded_slots.contains(&TextCoreSlot::T2Ner),
                requires_onnx: true,
            },
            TextCoreModuleStatus {
                id: "t3_time".to_string(),
                label: "T3 Zeit- & Epochen-Finder".to_string(),
                installed: true,
                loaded: true,
                requires_onnx: false,
            },
            TextCoreModuleStatus {
                id: "t5_memory".to_string(),
                label: "T5 ProjektGedächtnis".to_string(),
                installed: true,
                loaded: loaded_slots.contains(&TextCoreSlot::T5Embed),
                requires_onnx: false,
            },
        ];

        let models = scan_gguf_models(data_dir);
        let cli_avail = self
            .inner
            .byom
            .lock()
            .map(|b| b.cli_available())
            .unwrap_or(false);
        let state_label = self
            .inner
            .state_label
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| "Bereit".to_string());

        TextCoreStatusReport {
            runtime_installed,
            state_label,
            busy: self.inner.busy.load(Ordering::Relaxed),
            loaded_count: loaded_slots.len(),
            modules,
            byom_models_dir: llm_models_dir(data_dir).to_string_lossy().into_owned(),
            byom_models_count: models.len(),
            byom_cli_available: cli_avail,
        }
    }

    pub fn list_byom_models(&self, data_dir: &Path) -> Vec<ByomModelInfo> {
        self.bind_data_dir(data_dir);
        scan_gguf_models(data_dir)
    }

    fn prepare_onnx_slot(
        &self,
        data_dir: &Path,
        speech: &SpeechCoordinator,
        settings: &TextCoreSettings,
        slot: TextCoreSlot,
    ) -> Result<sm_speech::ort::environment::Environment, String> {
        self.bind_data_dir(data_dir);
        if settings.coordinate_with_dictation {
            speech.unload_engine();
        }
        if !is_slot_installed(data_dir, slot) {
            return Err(format!(
                "Modul '{}' ist noch nicht installiert. Bitte im Ressourcen-Manager (Diktat & KI) laden.",
                slot.resource_id()
            ));
        }
        shared_ort_environment(data_dir).map_err(|e| e.to_string())
    }

    pub fn detect_languages(
        &self,
        text: &str,
        default_lang: &str,
    ) -> Vec<LanguageHit> {
        detect_foreign_languages(text, default_lang, 3, 14, 0.54)
    }

    /// Kombiniert die schnellen 80/20-Regeln (Spec 012) optional mit T1-ONNX (`HintSource::Ai`).
    pub fn check_commas(
        &self,
        app: &AppHandle,
        data_dir: &Path,
        speech: &SpeechCoordinator,
        settings: &TextCoreSettings,
        text: &str,
        include_ai: bool,
    ) -> Result<Vec<CommaHint>, String> {
        let mut hints = analyze_commas(text);
        if !include_ai || !settings.t1_enabled || !is_slot_installed(data_dir, TextCoreSlot::T1Punct)
        {
            return Ok(hints);
        }
        if find_ort_dylib(data_dir).is_none() {
            return Ok(hints);
        }

        let env = self.prepare_onnx_slot(data_dir, speech, settings, TextCoreSlot::T1Punct)?;
        self.emit_status(app, "T1 Komma-Prüfung…");
        let preds = {
            let mut cache = self.inner.cache.lock().unwrap_or_else(|e| e.into_inner());
            let model = cache.get_or_load(&env, data_dir, TextCoreSlot::T1Punct)?;
            predict_punctuation(model, text)?
        };
        self.touch(settings.auto_unload_secs);
        self.emit_status(app, "Bereit");

        let ai_hints = filter_punctuation_to_comma_hints(text, &preds, settings.t1_min_confidence);
        for ah in ai_hints {
            // Keine doppelte Markierung an exakt derselben Position wie die Regel-Engine
            if !hints.iter().any(|h| h.start == ah.start && h.end == ah.end) {
                hints.push(ah);
            }
        }
        hints.sort_by_key(|h| h.start);
        Ok(hints)
    }

    /// Optionales Nachpolieren von Parakeet-Diktaten (Spec 020) mit T1 (strikter Wort-Diff).
    pub fn polish_dictation_if_enabled(
        &self,
        data_dir: &Path,
        settings: &TextCoreSettings,
        raw_text: &str,
    ) -> String {
        if !settings.t1_polish_dictation
            || raw_text.trim().is_empty()
            || !is_slot_installed(data_dir, TextCoreSlot::T1Punct)
            || find_ort_dylib(data_dir).is_none()
        {
            return raw_text.to_string();
        }
        let Ok(env) = shared_ort_environment(data_dir) else {
            return raw_text.to_string();
        };
        let mut cache = self.inner.cache.lock().unwrap_or_else(|e| e.into_inner());
        let Ok(model) = cache.get_or_load(&env, data_dir, TextCoreSlot::T1Punct) else {
            return raw_text.to_string();
        };
        let polished = punctuate_transcript_strict(model, raw_text, settings.t1_min_confidence.min(0.75))
            .unwrap_or_else(|_| raw_text.to_string());
        self.touch(settings.auto_unload_secs);
        polished
    }

    pub fn check_confusables(
        &self,
        app: &AppHandle,
        data_dir: &Path,
        speech: &SpeechCoordinator,
        settings: &TextCoreSettings,
        text: &str,
    ) -> Result<Vec<ConfusableHit>, String> {
        let env = self.prepare_onnx_slot(data_dir, speech, settings, TextCoreSlot::T4Confusables)?;
        self.emit_status(app, "T4 Verwechslungs-Radar…");
        let hits = {
            let mut cache = self.inner.cache.lock().unwrap_or_else(|e| e.into_inner());
            let model = cache.get_or_load(&env, data_dir, TextCoreSlot::T4Confusables)?;
            check_confusables(model, text, settings.t4_min_confidence, settings.t4_min_margin)?
        };
        self.touch(settings.auto_unload_secs);
        self.emit_status(app, "Bereit");
        Ok(hits)
    }

    pub fn extract_entities(
        &self,
        app: &AppHandle,
        data_dir: &Path,
        speech: &SpeechCoordinator,
        settings: &TextCoreSettings,
        project_dir: Option<&Path>,
        text: &str,
        labels: &[String],
    ) -> Result<Vec<EntityHit>, String> {
        let known_taxo: Vec<String> = project_dir
            .map(sm_core::collect_taxo_vocabulary_terms)
            .unwrap_or_default();
        let known_vocab: Vec<String> = ProjectVocabulary::load(project_dir, data_dir)
            .map(|v| v.all_words())
            .unwrap_or_default();

        if settings.t2_enabled
            && find_ort_dylib(data_dir).is_some()
            && is_slot_installed(data_dir, TextCoreSlot::T2Ner)
        {
            let env = self.prepare_onnx_slot(data_dir, speech, settings, TextCoreSlot::T2Ner)?;
            self.emit_status(app, "T2 Begriffs-Radar (GLiNER)…");
            let eff_labels = if labels.is_empty() {
                &settings.t2_labels
            } else {
                labels
            };
            let res = {
                let mut cache = self.inner.cache.lock().unwrap_or_else(|e| e.into_inner());
                let model = cache.get_or_load(&env, data_dir, TextCoreSlot::T2Ner)?;
                extract_ner_entities(
                    model,
                    text,
                    eff_labels,
                    settings.t2_threshold,
                    &known_taxo,
                    &known_vocab,
                )
            };
            self.touch(settings.auto_unload_secs);
            self.emit_status(app, "Bereit");
            return res;
        }

        // 0-MB-Heuristik-Fallback, wenn GLiNER noch nicht geladen ist
        Ok(extract_entities_heuristic(text, &known_taxo, &known_vocab))
    }

    pub fn extract_times(&self, text: &str) -> Vec<TimeHit> {
        extract_time_expressions(text)
    }

    pub fn build_taxo_draft_from_entity(
        &self,
        project_dir: Option<&Path>,
        hit: &EntityHit,
    ) -> TaxoDraft {
        let profile = project_dir.and_then(|p| list_taxo_cards(p).ok().map(|(prof, _)| prof));
        entity_hit_to_taxo_draft(hit, profile.as_ref())
    }

    pub fn build_taxo_draft_from_time(
        &self,
        project_dir: Option<&Path>,
        hit: &TimeHit,
        chapter_name: &str,
    ) -> TaxoDraft {
        let profile = project_dir.and_then(|p| list_taxo_cards(p).ok().map(|(prof, _)| prof));
        time_hit_to_taxo_draft(hit, chapter_name, profile.as_ref())
    }

    pub fn note_echoes(
        &self,
        app: &AppHandle,
        data_dir: &Path,
        speech: &SpeechCoordinator,
        settings: &TextCoreSettings,
        project_dir: &Path,
        query_text: &str,
        limit: usize,
    ) -> Vec<NoteEchoHit> {
        if settings.t5_use_onnx
            && find_ort_dylib(data_dir).is_some()
            && is_slot_installed(data_dir, TextCoreSlot::T5Embed)
        {
            if let Ok(env) =
                self.prepare_onnx_slot(data_dir, speech, settings, TextCoreSlot::T5Embed)
            {
                self.emit_status(app, "T5 Notiz-Echo (Semantik)…");
                let hits = {
                    let mut cache = self.inner.cache.lock().unwrap_or_else(|e| e.into_inner());
                    match cache.get_or_load(&env, data_dir, TextCoreSlot::T5Embed) {
                        Ok(model) => find_note_echoes(query_text, project_dir, Some(model), limit),
                        Err(_) => find_note_echoes(query_text, project_dir, None, limit),
                    }
                };
                self.touch(settings.auto_unload_secs);
                self.emit_status(app, "Bereit");
                return hits;
            }
        }
        find_note_echoes(query_text, project_dir, None, limit)
    }

    pub fn find_duplicates(
        &self,
        app: &AppHandle,
        data_dir: &Path,
        speech: &SpeechCoordinator,
        settings: &TextCoreSettings,
        project_dir: &Path,
        min_score: f64,
        limit: usize,
    ) -> Vec<DuplicateHit> {
        if settings.t5_use_onnx
            && find_ort_dylib(data_dir).is_some()
            && is_slot_installed(data_dir, TextCoreSlot::T5Embed)
        {
            if let Ok(env) =
                self.prepare_onnx_slot(data_dir, speech, settings, TextCoreSlot::T5Embed)
            {
                self.emit_status(app, "T5 Doppelungs-Radar (Semantik)…");
                let hits = {
                    let mut cache = self.inner.cache.lock().unwrap_or_else(|e| e.into_inner());
                    match cache.get_or_load(&env, data_dir, TextCoreSlot::T5Embed) {
                        Ok(model) => find_duplicates(project_dir, Some(model), min_score, limit),
                        Err(_) => find_duplicates(project_dir, None, min_score, limit),
                    }
                };
                self.touch(settings.auto_unload_secs);
                self.emit_status(app, "Bereit");
                return hits;
            }
        }
        find_duplicates(project_dir, None, min_score, limit)
    }

    pub fn consistency_check(
        &self,
        project_dir: &Path,
        chapter_path: &str,
        content: &str,
    ) -> ConsistencyReport {
        check_chapter_consistency(project_dir, chapter_path, content)
    }

    /// Führt eine Werkstatt-Aufgabe asynchron mit Streaming (`ai://stream`) aus.
    /// Nutzt optional ein gewähltes BYOM-`.gguf`-Modell, sonst den deterministischen 0-MB-Helfer.
    pub fn run_workshop_task(
        &self,
        app: &AppHandle,
        data_dir: &Path,
        speech: &SpeechCoordinator,
        settings: &TextCoreSettings,
        project_dir: Option<&Path>,
        chapter_path: &str,
        mut req: LlmRequest,
        request_id: String,
    ) -> Result<String, String> {
        self.bind_data_dir(data_dir);
        if self
            .inner
            .busy
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err("Es läuft bereits eine KI-Werkstatt-Aufgabe.".to_string());
        }
        self.inner.cancel_flag.store(false, Ordering::SeqCst);
        self.emit_status(app, "Werkstatt arbeitet…");

        let result = (|| -> Result<String, String> {
            let consistency = project_dir
                .map(|p| check_chapter_consistency(p, chapter_path, &req.text));
            if req.context.trim().is_empty() {
                if let Some(ref rep) = consistency {
                    if !rep.chapter_context.cards.is_empty() {
                        req.context = rep
                            .chapter_context
                            .cards
                            .iter()
                            .map(|c| format!("- {} ({}): {}", c.title, c.category, c.summary))
                            .collect::<Vec<_>>()
                            .join("\n");
                    }
                }
            }
            req.temperature = settings.byom_temperature.clamp(0.0, 0.1);

            let selected_gguf = settings.byom_selected_model.trim();
            let models = scan_gguf_models(data_dir);
            let matched_model = models
                .iter()
                .find(|m| !selected_gguf.is_empty() && (m.filename == selected_gguf || m.path == selected_gguf));

            if let Some(model_info) = matched_model {
                if settings.coordinate_with_dictation {
                    speech.unload_engine();
                }
                let cli_ok = self
                    .inner
                    .byom
                    .lock()
                    .map(|b| b.cli_available())
                    .unwrap_or(false);
                if cli_ok {
                    let mut byom = self.inner.byom.lock().unwrap_or_else(|e| e.into_inner());
                    byom.load(Path::new(&model_info.path))?;
                    let mut on_chunk = |chunk: &str| {
                        let _ = app.emit(
                            "ai://stream",
                            AiStreamEvent {
                                request_id: request_id.clone(),
                                kind: "chunk".to_string(),
                                text: chunk.to_string(),
                                stage: "streaming".to_string(),
                                percent: 0.5,
                            },
                        );
                    };
                    let out = byom.run_task_streaming(&req, &self.inner.cancel_flag, &mut on_chunk)?;
                    let _ = app.emit(
                        "ai://stream",
                        AiStreamEvent {
                            request_id,
                            kind: "done".to_string(),
                            text: String::new(),
                            stage: "done".to_string(),
                            percent: 1.0,
                        },
                    );
                    return Ok(out);
                }
            }

            // Deterministischer 0-MB-Fallback (funktioniert sofort ohne `.gguf`)
            let text = run_deterministic_workshop_task(&req, consistency.as_ref());
            let _ = app.emit(
                "ai://stream",
                AiStreamEvent {
                    request_id: request_id.clone(),
                    kind: "chunk".to_string(),
                    text: text.clone(),
                    stage: "done".to_string(),
                    percent: 1.0,
                },
            );
            let _ = app.emit(
                "ai://stream",
                AiStreamEvent {
                    request_id,
                    kind: "done".to_string(),
                    text: String::new(),
                    stage: "done".to_string(),
                    percent: 1.0,
                },
            );
            Ok(text)
        })();

        self.inner.busy.store(false, Ordering::SeqCst);
        self.touch(settings.auto_unload_secs);
        self.emit_status(app, "Bereit");
        result
    }
}

impl Default for TextCoreCoordinator {
    fn default() -> Self {
        Self::new()
    }
}
