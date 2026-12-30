//! „Bring Your Own Model“ (BYOM): Optionale Eigen-Ablage für `.gguf`-Dateien unter `<data_dir>/models/llm/`.
//!
//! Es gibt bewusst **keinen** eingebauten LLM-Download in Schreibmaschine RS.
//! Liegt keine `.gguf`-Datei im Ordner, bleibt der Bereich ruhig eingeklappt und es wird keinerlei
//! LLM-Laufzeit geladen.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

use crate::mask::ProsaShield;
use crate::memory::ConsistencyReport;

pub const LLM_MODELS_SUBDIR: &str = "models/llm";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ByomModelInfo {
    pub filename: String,
    pub path: String,
    pub size_bytes: u64,
    pub size_gb: f64,
    pub quant_hint: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LlmTaskKind {
    SmoothParagraph,
    StyleFeedback,
    Abstract,
    ConsistencyCheck,
    FreeQuestion,
    PolishDictation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmRequest {
    pub task: LlmTaskKind,
    pub text: String,
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub context: String,
    #[serde(default = "default_low_temp")]
    pub temperature: f32,
}

fn default_low_temp() -> f32 {
    0.05
}

/// Fester Ablage-Ordner für nutzereigene `.gguf`-Dateien (`<data_dir>/models/llm/`).
pub fn llm_models_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("models").join("llm")
}

fn detect_quant_hint(filename: &str) -> String {
    let upper = filename.to_uppercase();
    for q in [
        "Q8_0", "Q6_K", "Q5_K_M", "Q5_K_S", "Q5_0", "Q4_K_M", "Q4_K_S", "Q4_0", "Q3_K_M", "Q2_K",
        "IQ4_XS", "F16",
    ] {
        if upper.contains(q) {
            return q.to_string();
        }
    }
    "GGUF".to_string()
}

/// Scannt `<data_dir>/models/llm/` nach `.gguf`-Dateien (Dateiname + Größe in GB).
pub fn scan_gguf_models(data_dir: &Path) -> Vec<ByomModelInfo> {
    let dir = llm_models_dir(data_dir);
    let Ok(rd) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut models = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let is_gguf = p
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("gguf"));
        if !is_gguf {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let size_bytes = meta.len();
        let size_gb = ((size_bytes as f64 / 1_073_741_824.0) * 100.0).round() / 100.0;
        let filename = entry.file_name().to_string_lossy().into_owned();
        models.push(ByomModelInfo {
            quant_hint: detect_quant_hint(&filename),
            filename,
            path: p.to_string_lossy().into_owned(),
            size_bytes,
            size_gb,
        });
    }
    models.sort_by(|a, b| a.filename.to_lowercase().cmp(&b.filename.to_lowercase()));
    models
}

/// Gekapselte Schnittstelle für optionale lokale GGUF-Sprachmodelle (BYOM).
pub trait LocalLlmEngine: Send + Sync {
    fn id(&self) -> &'static str;
    fn is_loaded(&self) -> bool;
    fn loaded_model_path(&self) -> Option<PathBuf>;
    fn load(&mut self, model_path: &Path) -> Result<(), String>;
    fn unload(&mut self);
    fn run_task_streaming(
        &self,
        req: &LlmRequest,
        cancel: &AtomicBool,
        on_chunk: &mut dyn FnMut(&str),
    ) -> Result<String, String>;
}

fn find_llama_cli(data_dir: &Path) -> Option<PathBuf> {
    let names: &[&str] = if cfg!(target_os = "windows") {
        &["llama-completion.exe", "llama-cli.exe"]
    } else {
        &["llama-completion", "llama-cli"]
    };
    let bin_dir = data_dir.join("bin");
    for n in names {
        let local = bin_dir.join(n);
        if local.is_file() {
            return Some(local);
        }
    }
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            for n in names {
                let candidate = dir.join(n);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

fn build_prompt(task: LlmTaskKind, protected_text: &str, question: &str, context: &str) -> String {
    let instruction = match task {
        LlmTaskKind::SmoothParagraph => {
            "Glätte und straffe den folgenden deutschen Absatz behutsam. Bewahre den Autoren-Stil und lasse alle Platzhalter wie ⟦SM0⟧ unverändert. Gib nur den überarbeiteten Text zurück."
        }
        LlmTaskKind::StyleFeedback => {
            "Gib prägnantes, konstruktives Stil- und Lesbarkeits-Feedback (maximal 5 Stichpunkte) auf Deutsch zum folgenden Text. Verändere keine Platzhalter wie ⟦SM0⟧."
        }
        LlmTaskKind::Abstract => {
            "Verfasse eine sachliche deutsche Zusammenfassung (Abstract, 3–5 Sätze) des folgenden Textes."
        }
        LlmTaskKind::ConsistencyCheck => {
            "Prüfe den Text anhand des Projekt-Kontexts auf sachliche Widersprüche bei Namen, Jahreszahlen oder Orten. Nenne nur konkrete Auffälligkeiten auf Deutsch."
        }
        LlmTaskKind::FreeQuestion => {
            "Beantworte die folgende Frage präzise und knapp auf Deutsch auf Basis des markierten Textabschnitts."
        }
        LlmTaskKind::PolishDictation => {
            "Korrigiere behutsam Zeichensetzung und klare Diktat-Holperer ohne den Inhalt oder Stil umzuschreiben."
        }
    };

    let mut prompt = format!("Aufgabe: {instruction}\n");
    if !context.trim().is_empty() {
        prompt.push_str(&format!("\nKontext:\n{}\n", context.trim()));
    }
    if !question.trim().is_empty() {
        prompt.push_str(&format!("\nFrage:\n{}\n", question.trim()));
    }
    prompt.push_str(&format!("\nText:\n{protected_text}\n\nAntwort:\n"));
    prompt
}

/// Optionales CLI-Backend (`llama-cli` / `llama-completion`) für nutzereigene `.gguf`-Dateien.
pub struct CliLlamaLlmEngine {
    data_dir: PathBuf,
    model_path: Option<PathBuf>,
}

impl CliLlamaLlmEngine {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            model_path: None,
        }
    }

    pub fn set_data_dir(&mut self, data_dir: PathBuf) {
        self.data_dir = data_dir;
    }

    pub fn cli_available(&self) -> bool {
        find_llama_cli(&self.data_dir).is_some()
    }
}

impl LocalLlmEngine for CliLlamaLlmEngine {
    fn id(&self) -> &'static str {
        "byom-llama-cli"
    }

    fn is_loaded(&self) -> bool {
        self.model_path.is_some()
    }

    fn loaded_model_path(&self) -> Option<PathBuf> {
        self.model_path.clone()
    }

    fn load(&mut self, model_path: &Path) -> Result<(), String> {
        if !model_path.is_file() {
            return Err(format!("GGUF-Modell nicht gefunden: '{}'", model_path.display()));
        }
        self.model_path = Some(model_path.to_path_buf());
        Ok(())
    }

    fn unload(&mut self) {
        self.model_path = None;
    }

    fn run_task_streaming(
        &self,
        req: &LlmRequest,
        cancel: &AtomicBool,
        on_chunk: &mut dyn FnMut(&str),
    ) -> Result<String, String> {
        let Some(ref model_path) = self.model_path else {
            return Err("Kein eigenes GGUF-Modell ausgewählt.".to_string());
        };
        let Some(cli_path) = find_llama_cli(&self.data_dir) else {
            return Err(
                "Für die direkte GGUF-Ausführung wurde kein lokales `llama-cli` / `llama-completion` gefunden (in <data_dir>/bin/ oder PATH)."
                    .to_string(),
            );
        };

        // Prosa-Typst-Schutzschild vor Übergabe an das LLM
        let (protected_text, shield) = ProsaShield::protect(&req.text);
        let prompt = build_prompt(req.task, &protected_text, &req.question, &req.context);
        // Lektorats-Aufgaben laufen mit niedriger Temperatur (0.0–0.1)
        let temp = req.temperature.clamp(0.0, 0.1);

        let mut child = Command::new(cli_path)
            .args([
                "-m",
                &model_path.to_string_lossy(),
                "-p",
                &prompt,
                "--temp",
                &format!("{temp:.2}"),
                "-n",
                "512",
                "--no-display-prompt",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("BYOM-LLM konnte nicht gestartet werden: {e}"))?;

        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "Konnte stdout des BYOM-LLM nicht öffnen.".to_string())?;
        let reader = BufReader::new(stdout);
        let mut full_raw = String::new();

        for line_res in reader.lines() {
            if cancel.load(Ordering::Relaxed) {
                let _ = child.kill();
                break;
            }
            let Ok(line) = line_res else {
                break;
            };
            let chunk = if full_raw.is_empty() {
                line
            } else {
                format!("\n{line}")
            };
            full_raw.push_str(&chunk);
            on_chunk(&shield.restore(&chunk));
        }
        let _ = child.wait();
        Ok(shield.restore(&full_raw))
    }
}

/// Deterministischer 0-MB-Werkstatt-Helfer (funktioniert sofort auch ohne `.gguf`-Modell).
pub fn run_deterministic_workshop_task(
    req: &LlmRequest,
    consistency: Option<&ConsistencyReport>,
) -> String {
    let (_protected, shield) = ProsaShield::protect(&req.text);
    let plain = req.text.trim();
    let words: Vec<&str> = plain.split_whitespace().collect();
    let sentences: Vec<&str> = plain
        .split(['.', '!', '?'])
        .map(str::trim)
        .filter(|s| s.split_whitespace().count() >= 3)
        .collect();

    match req.task {
        LlmTaskKind::StyleFeedback => {
            let avg = if sentences.is_empty() {
                words.len() as f64
            } else {
                words.len() as f64 / sentences.len() as f64
            };
            let long_sentences = sentences
                .iter()
                .filter(|s| s.split_whitespace().count() >= 28)
                .count();
            let mut out = format!(
                "Stil- & Lesbarkeits-Überblick (deterministisch, ohne LLM)\n• Wörter: {} · Sätze: {} · Ø Satzlänge: {:.1} Wörter\n• Geschützte Prosa-Typst-Bausteine: {}",
                words.len(),
                sentences.len(),
                avg,
                shield.token_count()
            );
            if long_sentences > 0 {
                out.push_str(&format!(
                    "\n• {long_sentences} sehr lange(r) Satz/Sätze (≥ 28 Wörter) — eventuell aufteilen."
                ));
            } else {
                out.push_str("\n• Satzlängen wirken ausgewogen und gut lesbar.");
            }
            if avg > 22.0 {
                out.push_str("\n• Tipp: Kurze Einschubsätze auflockern.");
            }
            out
        }
        LlmTaskKind::Abstract => {
            if sentences.is_empty() {
                plain.to_string()
            } else {
                let mut picked: Vec<&str> = Vec::new();
                picked.push(sentences[0]);
                if sentences.len() >= 3 {
                    picked.push(sentences[sentences.len() / 2]);
                }
                if sentences.len() >= 2 {
                    picked.push(sentences[sentences.len() - 1]);
                }
                format!(
                    "Extraktives Abstract (ohne LLM):\n{}.",
                    picked.join(". ")
                )
            }
        }
        LlmTaskKind::ConsistencyCheck => {
            if let Some(rep) = consistency {
                let mut out = format!("ProjektGedächtnis-Konsistenz-Check:\n{}", rep.summary);
                for f in &rep.findings {
                    out.push_str(&format!("\n• [{}] {}", f.card_title, f.message));
                }
                out
            } else {
                "Kein Projekt geöffnet — bitte ein Projekt für den TaxoLang-Konsistenz-Check öffnen."
                    .to_string()
            }
        }
        LlmTaskKind::SmoothParagraph | LlmTaskKind::PolishDictation => {
            format!(
                "Hinweis: Für freies Umformulieren oder Glätten wird ein eigenes `.gguf`-Modell in <data_dir>/models/llm/ (Bereich „Eigene Sprachmodelle (optional)“) benötigt.\nNutze alternativ „Prüfen (T6/T1/T4)“ für deterministische Komma-, Sprach- und Verwechslungshinweise.\n\n(Geschützte Bausteine erkannt: {})",
                shield.token_count()
            )
        }
        LlmTaskKind::FreeQuestion => {
            "Hinweis: Für freie Rückfragen bitte eine eigene `.gguf`-Datei im Bereich „Eigene Sprachmodelle (optional)“ ablegen und ein lokales `llama-cli` / `llama-completion` bereitstellen.".to_string()
        }
    }
}
