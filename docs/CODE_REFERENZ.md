# Code-Referenz — Schreibmaschine RS `v1.2.0`

> Automatisch erzeugt durch `python tools/generate_docs.py` (reine Standardbibliothek).
> **Plugin-API:** `v3.0` · **Typst-API-Docs (Rust):** `cargo doc --workspace --no-deps`

---

## 1. Rust-Workspace & Crates

### `crates/audio-core`

- **`src/ambience.rs`**: Prozedurale, nahtlos loopbare Stereo-Ambience-Presets (portiert aus SchreibmaschinePY `synth.rs`). — Typen: struct `AmbiencePresetInfo` — Funktionen: `list_ambience_presets`, `is_valid_ambience_preset`, `normalize_ambience_preset`, `synthesize_ambience_stereo`
- **`src/dsp.rs`**: Reine Rust-DSP-Bausteine für organische Tasten-Variationen, prozedurale Fallbacks und nahtlose Raumton-Loops (ohne PyO3). — Typen: enum `UiClickStyle`, struct `Rng64`, struct `Biquad` — Funktionen: `new`, `next_u64`, `next_f32`, `next_bipolar`, `i16_to_f32`, `soft_limit`, `lowpass`, `highpass`, `bandpass`, `process` *(+9 weitere)*
- **`src/engine.rs`**: Typen: enum `KeySoundKind`, struct `AudioConfig`, struct `AudioEngine` — Funktionen: `new`, `trigger_key`, `trigger_ui_click`, `set_config`, `set_ambience_duck`
- **`src/lib.rs`**: —
- **`src/profile.rs`**: Typen: struct `SoundProfileManifest`, struct `DiscoveredSoundProfile`, struct `SampleClip`, struct `LoadedSoundBank` — Funktionen: `scan_sound_profiles`, `load`, `pick`, `pick_random`
- **`src/speech_prep.rs`**: Native Sprach-Vorverarbeitung (sauber getrennt vom Playback-Modul für Tippgeräusche & Ambience). Verbindliche Reihenfolge für `nnnoiseless` (RNNoise-Port, BSD-3-Clause): `nnnoisele… — Typen: struct `SpeechPrepConfig` — Funktionen: `downmix_to_mono`, `resample_mono`, `denoise_48k_mono`, `preprocess_speech`, `prepare_audio_for_speech`

### `crates/sm-cooklang`

- **`src/format.rs`**: Funktionen: `normalize_unit`, `format_number_de`, `format_quantity_de`
- **`src/lib.rs`**: Wiederverwendbares Cooklang-Modul (`cooklang-rs` v0.24.3, MIT) für Schreibmaschine RS und eine spätere eigenständige Kochmaschine. — Typen: enum `CooklangError`, struct `ParsedRecipeDto`, struct `RecipeIngredientDto`, struct `RecipeCookwareDto`, struct `RecipeTimerDto`, struct `RecipeSectionDto`, enum `RecipeContentDto`, enum `StepRunDto` — Funktionen: `parse_cooklang_recipe`
- **`src/matcher.rs`**: Typen: struct `WarenkundeEntry`, struct `IngredientWarenkundeMatch` — Funktionen: `match_ingredients_to_warenkunde`
- **`src/prosa_render.rs`**: Deterministischer Prosa-Typst-Renderer für Cooklang-Rezepte (Spec 027). Wandelt ein `ParsedRecipeDto` (inkl. skalierter Mengen) in sauber lesbaren, frei bearbeitbaren Prosa-Typst-Q… — Typen: struct `ProsaRecipeRenderOptions` — Funktionen: `render_recipe_to_prosa_typst`, `render_empty_recipe_template`
- **`src/staging.rs`**: Typen: struct `RecipeCall` — Funktionen: `stage_recipes_for_text`, `stage_recipes_for_text_with_options`, `empty_error_recipe`

### `crates/sm-core`

- **`src/apparatus.rs`**: Buch-Apparat: Glossar (`glossar.toml`), Register-Begriffe (`register_begriffe.toml`) und spoiler-sicherer TaxoLang-Abgleich (Spec 037 + Spec 039 vereint). — Typen: struct `GlossaryEntry`, struct `RegisterTerm`, struct `ProjectApparatusDto` — Funktionen: `read_project_apparatus`, `save_glossary_toml`, `save_register_terms_toml`, `collect_public_glossary_for_export`, `collect_margin_glossary_items`, `inject_auto_first_margin_glossary`
- **`src/archive.rs`**: Typen: struct `ZipSummary` — Funktionen: `create_zip_from_dir`, `extract_zip_safe`, `list_zip_entries`, `extract_single_file_safe`, `create_zip_from_entries`, `export_project_zip`, `import_project_zip`
- **`src/bib.rs`**: Verlustfreie BibTeX-Verwaltung (`literatur.bib`), Zitierschlüssel-Generator, Live-CSL-Vorschau via `hayagriva`, Verwendungs-Radar & 3-Schritt-Assistent (Spec 015). — Typen: struct `BibEntry`, struct `BibPreviewResult`, struct `BibRadarHit`, struct `ParsedReferenceCandidate`, struct `ManualBibSection`, struct `FootnoteMatchCandidate` — Funktionen: `get_field`, `get_field_any`, `set_field`, `is_manuscript`, `parse_bib_entries`, `serialize_bib_entry`, `resolve_bib_path`, `load_bib_entries`, `upsert_bib_entry`, `upsert_bib_raw` *(+13 weitere)*
- **`src/bib_fetch.rs`**: Strikter Opt-in- & SSRF-sicherer Quellenabruf für URLs, DOIs und ISBNs (Spec 015). Es erfolgen niemals automatische Netzwerkzugriffe – nur nach explizitem Klick. — Typen: struct `BibFetchResult` — Funktionen: `validate_url_scheme_only`, `sanitize_url`, `is_blocked_ip`, `validate_and_resolve_public_url`, `follow_redirects_with_policy`, `safe_http_get`, `extract_html_metadata_to_bib`, `is_valid_isbn_checksum`, `parse_dc_xml_to_bib`, `fetch_doi` *(+3 weitere)*
- **`src/bib_hygiene.rs`**: Wiederverwendbare Qualitätsprüfung für Literaturdatenbanken (`literatur.bib`, Spec 015). Wird sowohl in der Quellen-Werkstatt als auch im späteren Preflight (Spec 017) genutzt. — Typen: enum `BibHygieneSeverity`, enum `BibHygieneKind`, struct `BibHygieneFinding`, struct `BibHygieneReport` — Funktionen: `run_bib_hygiene`, `run_project_bib_hygiene`
- **`src/book_export.rs`**: Typen: struct `AuthorIndexEntry`, struct `TaxoDirectoryEntry`, struct `BookPlanBlock`, struct `BookPlanBibliography`, struct `BookPlanPayload`, struct `PreparedBookExport` — Funktionen: `sanitize_batch_filename`, `german_sort_key`, `derive_author_sort_key`, `build_authors_index`, `load_hyphenation_exceptions`, `apply_hyphenation_exceptions`, `load_bib_library`, `extract_cited_keys`, `inject_first_note_number_fallback`, `resolve_csl_file_and_style` *(+6 weitere)*
- **`src/comma_check.rs`**: Typen: enum `HintSource`, struct `CommaHint` — Funktionen: `analyze_commas`
- **`src/compiler.rs`**: Typen: struct `CompileRequest`, struct `CompileResult`, trait `TypstCompiler`, struct `CliTypstCompiler`, struct `StagedCompileRequest` — Funktionen: `new`, `compile_staged`, `compile_inline`, `to_typst_root_relative`
- **`src/cooklang_bridge.rs`**: Typen: struct `RecipeFileEntry`, struct `RecipePreviewPayload`, struct `RecipeFormatOptions` — Funktionen: `parse_recipe_with_warenkunde`, `list_project_recipes`, `read_recipe_file`, `write_recipe_file`, `create_recipe_file`, `read_standalone_recipe_file`, `save_standalone_recipe_file`, `parse_standalone_recipe_preview`, `build_standalone_recipe_typst`
- **`src/diff.rs`**: Redaktions-Diff (wort- und absatzgenau via `similar`) samt Übernahme in reguläre Prosa-Typst-Korrekturmarkierungen (`#ins`, `#del`, `#sub`, Spec 017). — Typen: enum `DiffHunkKind`, struct `DiffHunk`, struct `DiffStats`, struct `DiffResult` — Funktionen: `compute_editorial_diff`, `apply_diff_as_correction_marks`
- **`src/doc_header.rs`**: Typen: struct `DocHeaderConfig` — Funktionen: `parse_sm_header`, `format_sm_header`, `upsert_sm_header`, `remove_sm_header`
- **`src/document.rs`**: Funktionen: `read_manuscript`, `write_manuscript`
- **`src/error.rs`**: Typen: enum `CoreError`
- **`src/ghostscript.rs`**: Optionale Ghostscript-Nachbearbeitung für `/ebook`, `/screen`, PDF/X-3/X-4 & PDF/A-2b (Spec 017). — Typen: enum `GhostscriptProfile`, struct `GhostscriptOptions`, struct `GhostscriptResult` — Funktionen: `from_key`, `requires_ghostscript`, `is_pdfx`, `label`, `build_ghostscript_args`, `run_ghostscript`
- **`src/ghostwriter.rs`**: Offline-Hybrid-Ghostwriter (`crates/sm-core/src/ghostwriter.rs`, Spec 022 §2.1). Pflegt einen leichtgewichtigen Präfix-Index aus: 1. dem aktuellen Kapitel (höchstes Gewicht), 2. we… — Typen: struct `GhostwriterIndex` — Funktionen: `new`, `build`, `len`, `is_empty`, `suggest`
- **`src/hardware.rs`**: Typen: enum `GpuVendor`, struct `HardwareProfile`, struct `HardwareRecommendations` — Funktionen: `detect_hardware_profile`, `recommend_for_hardware`
- **`src/import.rs`**: Dokument-Import (.docx, .odt, .html, .md, .dj) nach sauberem Prosa-Typst sowie Struktur-Prüfung & Ein-Klick-Bereinigung (Spec 017). — Typen: struct `ImportResult`, enum `ImportIssueKind`, struct `ImportIssue`, struct `ImportAnalysis` — Funktionen: `convert_djot_to_prosa_typst`, `convert_markdown_fallback`, `convert_html_fallback`, `clean_imported_typst`, `import_document`, `analyze_import_structure`, `fix_import_issues`
- **`src/letter.rs`**: Typen: struct `LetterProfile`, struct `LetterProfileStore`, struct `LetterMeta`, struct `EffectiveLetterConfig` — Funktionen: `is_empty`, `load_letter_profiles`, `save_letter_profiles`, `upsert_letter_profile`, `duplicate_letter_profile`, `delete_letter_profile`, `resolve_letter_config`, `build_blindtext_letter_sample`
- **`src/lib.rs`**: —
- **`src/media.rs`**: Typen: struct `CsvPreview`, struct `CsvData` — Funktionen: `sanitize_filename`, `resolve_project_relative`, `import_image`, `detect_csv_delimiter`, `parse_csv`, `serialize_csv`, `import_csv`, `read_csv_preview`, `read_csv_full`, `write_csv_full`
- **`src/notes.rs`**: Reine UTF-8-Klartext-Notizen unter `<projekt>/notizen/` bzw. `<data_dir>/notizen/`. — Typen: struct `NoteEntry` — Funktionen: `list_notes`, `read_note`, `write_note`, `rename_note`, `delete_note`
- **`src/pandoc.rs`**: Optionaler Fremdformat-Export über Pandoc (DOCX, EPUB, ODT, HTML) samt Prosa-Typst-Vor-Übersetzer im Staging-Ordner (Spec 017). — Typen: enum `PandocFormat`, struct `PandocExportRequest`, struct `PandocExportResult` — Funktionen: `from_key`, `extension`, `pandoc_target`, `translate_prosa_for_pandoc`, `stage_pandoc_assets`, `run_pandoc_export`
- **`src/plugin.rs`**: Typen: struct `PluginManifest`, struct `DiscoveredPlugin` — Funktionen: `scan_plugins`, `resolve_plugin_asset`
- **`src/preflight.rs`**: Einheitlicher Druck-Preflight (ein einziger Traversierungs-Pass) sowie Übergabe-Paket „Verpacken“ (`.zip`, InDesign-Prinzip, Spec 017). — Typen: enum `PreflightSeverity`, enum `PreflightCategory`, struct `ImageDpiReport`, struct `PreflightFinding`, struct `PreflightReport` — Funktionen: `run_project_preflight`, `format_preflight_report_txt`, `create_print_package`
- **`src/preset.rs`**: Typen: struct `Preset`, struct `MarginColumnConfig`, struct `HistoricalConfig`, struct `MarginGlossaryItem`, struct `TableDefaultsConfig`, struct `RecipeDefaultsConfig`, struct `FootnoteConfig`, struct `PageConfig` *(+7 weitere)* — Funktionen: `to_effective_config`, `load_preset`, `load_presets_from_dir`, `load_all_presets`, `resolve_preset_template_path`
- **`src/project.rs`**: Typen: struct `ProjectLayoutOverrides`, struct `ProjectLayout`, struct `ProjectBibliography`, struct `ProjectFootnotes`, struct `BookAuthor`, struct `BookBlock`, struct `ProjectUiConfig`, struct `ProjectTypography` *(+4 weitere)* — Funktionen: `simple`, `chapter`, `effective_book`, `sync_chapters_from_book`, `save_project_manifest`, `create_project`, `create_project_with_template`, `update_project_settings`, `add_book_block`, `update_book_block` *(+10 weitere)*
- **`src/prosa_lexer.rs`**: Typen: enum `SpanKind`, struct `LexSpan` — Funktionen: `lex_prosa_typst`, `prose_spans`
- **`src/quotes.rs`**: Typen: struct `QuotePair`, struct `DetectedQuote`, struct `UnclosedQuote`, struct `QuoteConversionEdit`, struct `QuoteReport`, struct `ProjectQuoteFilePreview`, struct `ProjectQuoteConvertResult` — Funktionen: `by_id`, `resolve_quote_style`, `analyze_quotes`, `convert_text_quotes`, `preview_project_quote_conversion`, `apply_project_quote_conversion`
- **`src/resolver.rs`**: Typen: enum `ResourceLayer`, struct `ResolvedResource`, struct `ResourceResolver` — Funktionen: `new`, `resolve`, `list_dirs`
- **`src/resources.rs`**: Typen: struct `ResourceManifest`, struct `ResourceFileSpec`, struct `ResourceEntry`, struct `ResourceStatusDto` — Funktionen: `validate_resource_id`, `validate_resource_entry_hashes`, `load_resource_manifest`, `list_resources_with_status`, `compute_sha256_file`, `verify_sha256_file`, `install_verified_resource_from_file`, `install_verified_resource_files`, `remove_resource`
- **`src/search.rs`**: Typen: struct `ProjectSearchOptions`, struct `ProjectSearchMatch`, struct `ProjectFileMatches`, struct `ProjectReplaceResult` — Funktionen: `search_project`, `replace_in_project`
- **`src/settings.rs`**: Typen: struct `AtmosphereSettings`, struct `RulerButtonSlot`, struct `RulerButtonsSettings`, struct `RulerSettings`, struct `RecentEntry`, struct `EditorSettings`, struct `UiSettings`, struct `ThemeSettings` *(+9 weitere)* — Funktionen: `push_recent_item`, `build_lookup_url`, `push_search_history`, `load_search_store`, `save_search_store`, `validate_id`, `load_settings`, `save_settings`, `read_plugin_config`, `write_plugin_config`
- **`src/setzkasten.rs`**: Deklarative Buchschmuck-Stilpakete („Der Setzkasten“, Spec 023). Drei-Ebenen-Auflösung über `ResourceResolver` (`Project > User > Builtin`) unter `<ebene>/setzkasten/<paket>/paket.… — Typen: struct `SetzkastenColors`, struct `SetzkastenElements`, struct `SetzkastenManifest`, struct `DiscoveredSetzkasten`, struct `SetzkastenSummaryDto`, struct `ResolvedSetzkastenPayload`, struct `SetzkastenConfig` — Funktionen: `inject_svg_colors`, `discover_setzkasten_packages`, `load_setzkasten_package`, `resolve_setzkasten_runtime`
- **`src/snapshots.rs`**: Typen: struct `SnapshotInfo` — Funktionen: `create_snapshot`, `maybe_create_auto_snapshot`, `list_snapshots`, `list_snapshot_files`, `restore_snapshot`
- **`src/spellcheck.rs`**: Typen: struct `DictInfo`, struct `SpellIssue` — Funktionen: `list_available_dictionaries`, `read_hunspell_text`, `load_dictionary`, `suggest_word`, `check_text_spelling`
- **`src/tables.rs`**: UI-freier Tabellenkern für Schreibmaschine RS (Spec 027). Bietet: - Span-Normalisierung & Typst-Kopfzeilen-Schutz (Parität zu SchreibmaschinePY `core/tables.py`) - Defensives, roun… — Typen: struct `TableSpanDto`, struct `ImportedTableDto` — Funktionen: `normalize_spans`, `sanitize_spans_for_header`, `span_crosses_header_boundary`, `infer_safe_header_rows`, `escape_typst_cell_text`, `unescape_typst_cell_text`, `extract_docx_tables`, `extract_odt_tables`, `extract_office_tables`
- **`src/taxo.rs`**: TaxoLang-Notizkasten, dynamische Fachprofile, Kapitel-Radar und ProjektGedächtnis-Hooks (Spec 014). Unterstützt zwei austauschbare Engines: - `taxolang-native` (Standard): bindet d… — Typen: struct `TaxoFieldSpec`, struct `TaxoProfile`, struct `TaxoRelation`, struct `TaxoAttribute`, struct `TaxoCard`, struct `RadarHit`, struct `RadarSectionGroup`, struct `ChapterContextCard` *(+2 weitere)* — Funktionen: `to_card`, `taxo_engine_name`, `taxo_dir`, `slugify_taxo_id`, `taxo_body_to_plain`, `parse_taxo_card`, `serialize_taxo_card`, `load_taxo_profile`, `init_taxo_profile`, `list_taxo_cards` *(+9 weitere)*
- **`src/theme.rs`**: Typen: struct `ThemePreview`, struct `ThemeAtmosphere`, struct `ThemeDeskCorners`, struct `ThemeDeskProp`, struct `ThemeDesk`, struct `ThemeRuler`, struct `ThemeGear`, struct `ThemeMechanics` *(+3 weitere)* — Funktionen: `scan_themes`, `load_theme_css`, `resolve_theme_asset`, `rewrite_theme_css_urls`, `wcag_contrast_ratio`, `save_user_theme`, `export_theme_bundle`, `import_theme_bundle`
- **`src/thesaurus.rs`**: Typen: struct `SynonymEntry`, struct `SynonymGroup`, struct `ThesaurusIndex` — Funktionen: `from_file`, `from_str`, `is_empty`, `lookup`, `find_thesaurus_file`
- **`src/tools.rs`**: Automatische Erkennung optionaler externer Werkzeuge (Ghostscript, Pandoc) sowie installierter ECI-ICC-Farbprofile (Spec 017). — Typen: struct `ToolStatus`, struct `ToolsStatusReport`, struct `IccProfileInfo` — Funktionen: `missing`, `detect_ghostscript`, `detect_pandoc`, `detect_all_tools`, `list_installed_icc_profiles`
- **`src/vectorizer.rs`**: Eingebaute Offline-Vektor-Werkstatt auf Basis von `vtracer` (Spec 023 §3). Konvertiert Rastergrafiken (`.png`, `.jpg`, `.jpeg`, `.webp`) ohne externe Binaries in kompakte, skalierb… — Typen: enum `VectorizeMode`, struct `VectorizeOptions`, struct `VectorizeResult`, struct `VectorizeSaveResult` — Funktionen: `vectorize_image_bytes`, `vectorize_file`, `save_vectorized_svg`
- **`src/vocabulary.rs`**: Typen: struct `VocabularyDto`, struct `ProjectVocabulary` — Funktionen: `load`, `from_lists`, `extend_extra_terms`, `contains`, `all_words`, `to_dto`, `add_word_to_file`, `remove_word_from_file`, `load_style_marotten`
- **`src/word_letter.rs`**: Typen: struct `WordMarginsMm`, struct `ExtractedWordTemplateInfo`, struct `WordTemplateSummary` — Funktionen: `typst_str_literal`, `extract_word_letter_template`, `stage_template_media`, `list_word_letter_templates`, `delete_word_letter_template`, `word_template_preset_path`

### `crates/sm-speech`

- **`src/audio_file.rs`**: Funktionen: `decode_audio_file_to_16k`, `segment_audio_for_transcription`, `format_timestamp_mmss`
- **`src/capture.rs`**: Typen: struct `InputDeviceInfo`, struct `CaptureHandle` — Funktionen: `list_input_devices`, `start`
- **`src/engine.rs`**: Typen: enum `SpeechError`, struct `TranscribeOptions`, trait `SpeechEngine`, struct `ParakeetEngine` — Funktionen: `find_ort_dylib`, `shared_ort_environment`, `new`, `set_data_dir`, `model_is_present`
- **`src/lib.rs`**: CPU-First-Offline-Diktat für Schreibmaschine RS (Spec 020). Kapselt `altunenes/parakeet-rs` v0.5 (INT8 ONNX, `ort` mit `load-dynamic`), Silero VAD v5, native `cpal`-Mikrofonaufnahm…
- **`src/postprocess.rs`**: Typen: struct `PostProcessOptions` — Funktionen: `load_project_replacements`, `filter_repetitions`, `postprocess_transcript`
- **`src/vad.rs`**: Typen: struct `LevelPacket`, struct `PreRollBuffer`, struct `VadSegmenter` — Funktionen: `new`, `push_slice`, `drain_vec`, `clear`, `len`, `is_empty`, `compute_level_packet`, `calibrate_noise_floor`, `new`, `uses_silero` *(+5 weitere)*

### `crates/sm-typst`

- **`src/lib.rs`**: Eingebetteter Offline-Typst-Compiler (`typst 0.15.1`) für Schreibmaschine RS. Implementiert `sm_core::TypstCompiler` ohne externe `typst`-CLI-Abhängigkeit. Der Font-Index (System-S… — Typen: struct `EmbeddedTypstCompiler`, struct `AvailableFontDto` — Funktionen: `new`, `render_staged_preview`, `preview_cache_len`, `render_math_svg`, `math_cache_len`, `warmup`, `spawn_warmup`, `list_available_fonts`
- **`src/math.rs`**: Offline-Formel-Rendering (`$...$` / `$ ... $`) nach SVG über das eingebettete Typst 0.15.1. Enthält einen kleinen, thread-sicheren In-Memory-LRU-Cache (256 Einträge). — Typen: struct `MathCacheKey`, struct `MathLruCache` — Funktionen: `get`, `insert`, `len`, `is_empty`, `sanitize_hex_color`, `normalize_formula`, `compile_math_svg_uncached`
- **`src/preview.rs`**: Einheitliche Offline-SVG-Vorschaupipeline für `F5`-Lesevorschau & Buch-Leuchttisch (Spec 016). Kompiliert gestagete Kapitel oder gesamte Buch-Baupläne mit dem eingebetteten Typst-C… — Typen: struct `StagedPreviewRequest`, struct `PreviewPageMeta`, struct `PreviewDocumentResult`

### `crates/text-core`

- **`src/byom.rs`**: „Bring Your Own Model“ (BYOM): Optionale Eigen-Ablage für `.gguf`-Dateien unter `<data_dir>/models/llm/`. Es gibt bewusst **keinen** eingebauten LLM-Download in Schreibmaschine RS.… — Typen: struct `ByomModelInfo`, enum `LlmTaskKind`, struct `LlmRequest`, trait `LocalLlmEngine`, struct `CliLlamaLlmEngine` — Funktionen: `llm_models_dir`, `scan_gguf_models`, `new`, `set_data_dir`, `cli_available`, `run_deterministic_workshop_task`
- **`src/confusables.rs`**: T4: Verwechslungs-Radar (`distilbert-base-german-cased` INT8 ONNX Fill-Mask). Prüft klassische deutsche Stolperpaare im Satzkontext: das/dass, seid/seit, wieder/wider, viel/fiel, d… — Typen: struct `ConfusableCandidate`, struct `ConfusableHit` — Funktionen: `find_confusable_candidates`, `check_confusables`
- **`src/lang.rs`**: T6: Spracherkennung (0 MB, Trigramm + Funktionswörter, ohne ONNX) für Prosa-Typst. Erkennt fremdsprachige Zitate (`en`, `fr`, `la`, `it`, `es`) und bietet 1-Klick-Auszeichnung als … — Typen: struct `LanguageHit`, struct `LanguageClassification` — Funktionen: `classify_text`, `detect_foreign_languages`
- **`src/lib.rs`**: Natives `text_core`-Baukastensystem (T0–T6), ProjektGedächtnis & BYOM für Schreibmaschine RS (Spec 021). Leitprinzip: **Der Autor schreibt, die Technik prüft und ordnet.** Teilt si… — Typen: enum `TextCoreError`, struct `TextCoreModuleStatus`, struct `TextCoreStatusReport`
- **`src/mask.rs`**: T0: Längentreue Prosa-Typst-Maskierung, Offset-Umrechnung (UTF-16/Char/Byte) & Schutzschild. Baut direkt auf `sm_core::prosa_lexer` (Spec 006) auf. Alle geschützten Bausteine bleib… — Typen: struct `OffsetIndex`, struct `ProsaShield` — Funktionen: `new`, `char_len`, `char_to_byte`, `char_to_utf16`, `byte_to_utf16`, `byte_to_char`, `line_of_char`, `line_of_byte`, `slice_chars`, `context_snippet` *(+6 weitere)*
- **`src/memory.rs`**: T5: ProjektGedächtnis, Notiz-Echo (inkl. `@key` aus `literatur.bib`), Doppelungs-Radar und Konsistenz-Check auf Basis von `sm_core::taxo::build_chapter_context` (Spec 014). Funktio… — Typen: struct `MemoryChunk`, struct `NoteEchoHit`, struct `DuplicateHit`, struct `ConsistencyFinding`, struct `ConsistencyReport` — Funktionen: `l2_normalize`, `embed_texts`, `collect_project_chunks`, `find_note_echoes`, `find_duplicates`, `check_chapter_consistency`
- **`src/ner.rs`**: T2: Begriffs-, Orts- & Namen-Radar (GLiNER INT8 ONNX + 0-MB-Heuristik-Fallback). Übergibt Funde als `.taxo`-Zettelentwürfe passend zur aktiven `.profile.toml` (Spec 014) oder direk… — Typen: struct `EntityHit` — Funktionen: `extract_ner_entities`, `extract_entities_heuristic`, `entity_hit_to_taxo_draft`
- **`src/punct.rs`**: T1: Stummer Komma-Lektor (INT8 ONNX) & strikter Wort-Diff-Filter für Diktat-Glättung. Dockt direkt an `sm_core::CommaHint` mit `HintSource::Ai` (Spec 012) an. Strikte Garantie: Es … — Typen: struct `PunctWordPrediction` — Funktionen: `predict_punctuation`, `predict_punctuation_on_masked`, `filter_punctuation_to_comma_hints`, `reconstruct_punctuated_transcript`, `punctuate_transcript_strict`
- **`src/runtime.rs`**: Gemeinsame ONNX-Runtime-Nutzung (`ort` von Spec 020) & RAM-Hygiene (`unload()`). `text-core` ruft niemals ein eigenes `ort::init()` auf, sondern übernimmt die einmalig von `sm_spee… — Typen: enum `TextCoreSlot`, struct `LoadedOnnxModel`, struct `OnnxModelCache` — Funktionen: `subdir_name`, `resource_id`, `all`, `slot_model_dir`, `resolve_onnx_file`, `is_slot_installed`, `new`, `is_loaded`, `loaded_slots`, `unload` *(+2 weitere)*
- **`src/time_finder.rs`**: T3: Deterministischer deutscher Zeit- & Epochen-Finder (0 MB Rust). Erkennt exakte Daten, Jahreszahlen, Zeiträume, Jahrhunderte („Mitte des 18. Jahrhunderts“), Dekaden, Epochen und… — Typen: struct `TimeHit` — Funktionen: `extract_time_expressions`, `time_hit_to_taxo_draft`

### `app/src-tauri`

- **`src/commands.rs`**: Typen: struct `OpenedFile`, struct `ChapterDto`, struct `BookBlockDto`, struct `ProjectDto`, struct `ProjectChapterContentDto`, struct `ThemeDto`, struct `ThemeListDto`, struct `LockKeyStatesDto` *(+26 weitere)* — `#[tauri::command]`: 208
- **`src/dictation_state.rs`**: Typen: struct `DictationStatusDto`, struct `DictationStartRequest`, struct `DictationFileRequest`, struct `DictationFileResult`, struct `SpeechCoordinator` — Funktionen: `new`, `bind_data_dir`, `model_dir`, `status`, `touch`, `unload_engine`, `stop_live`, `cancel_file`, `start_live`, `calibrate_noise` *(+1 weitere)*
- **`src/lib.rs`**: Funktionen: `run`
- **`src/main.rs`**: —
- **`src/paths.rs`**: Typen: struct `ActiveRootState`, struct `DataDirInfo` — Funktionen: `resolve_assets_dir`, `resolve_data_dir`, `plugin_entry_url`, `asset_base_url`, `theme_base_url`
- **`src/protocol.rs`**: Funktionen: `handle_plugin_protocol`, `handle_asset_protocol`, `handle_theme_protocol`
- **`src/text_core_state.rs`**: Typen: struct `AiStreamEvent`, struct `TextCoreCoordinator` — Funktionen: `new`, `bind_data_dir`, `touch`, `cancel`, `unload_all`, `status`, `list_byom_models`, `detect_languages`, `check_commas`, `polish_dictation_if_enabled` *(+9 weitere)*

---

## 2. Tauri-IPC-Commands (208)

| Command | Quelldatei |
| :--- | :--- |
| `add_book_block` | `app/src-tauri/src/commands.rs` |
| `add_chapter` | `app/src-tauri/src/commands.rs` |
| `add_vocabulary_word` | `app/src-tauri/src/commands.rs` |
| `analyze_commas` | `app/src-tauri/src/commands.rs` |
| `analyze_import_text` | `app/src-tauri/src/commands.rs` |
| `analyze_quotes` | `app/src-tauri/src/commands.rs` |
| `apply_diff_marks` | `app/src-tauri/src/commands.rs` |
| `audio_list_ambience_presets` | `app/src-tauri/src/commands.rs` |
| `audio_list_profiles` | `app/src-tauri/src/commands.rs` |
| `audio_set_config` | `app/src-tauri/src/commands.rs` |
| `audio_trigger_key` | `app/src-tauri/src/commands.rs` |
| `audio_trigger_ui_click` | `app/src-tauri/src/commands.rs` |
| `bib_delete_entry` | `app/src-tauri/src/commands.rs` |
| `bib_detect_manual_section` | `app/src-tauri/src/commands.rs` |
| `bib_fetch_source` | `app/src-tauri/src/commands.rs` |
| `bib_generate_key` | `app/src-tauri/src/commands.rs` |
| `bib_import_clipboard` | `app/src-tauri/src/commands.rs` |
| `bib_list` | `app/src-tauri/src/commands.rs` |
| `bib_parse_manual_list` | `app/src-tauri/src/commands.rs` |
| `bib_preview_csl` | `app/src-tauri/src/commands.rs` |
| `bib_save_entry` | `app/src-tauri/src/commands.rs` |
| `bib_save_raw` | `app/src-tauri/src/commands.rs` |
| `bib_scan_footnote_matches` | `app/src-tauri/src/commands.rs` |
| `bib_scan_radar` | `app/src-tauri/src/commands.rs` |
| `close_splashscreen` | `app/src-tauri/src/commands.rs` |
| `compute_diff_against_file` | `app/src-tauri/src/commands.rs` |
| `compute_diff_against_snapshot` | `app/src-tauri/src/commands.rs` |
| `convert_project_quotes` | `app/src-tauri/src/commands.rs` |
| `create_print_package_cmd` | `app/src-tauri/src/commands.rs` |
| `create_project` | `app/src-tauri/src/commands.rs` |
| `create_recipe_file` | `app/src-tauri/src/commands.rs` |
| `create_snapshot` | `app/src-tauri/src/commands.rs` |
| `delete_letter_profile` | `app/src-tauri/src/commands.rs` |
| `delete_note` | `app/src-tauri/src/commands.rs` |
| `delete_word_letter_template` | `app/src-tauri/src/commands.rs` |
| `detect_external_tools` | `app/src-tauri/src/commands.rs` |
| `dictation_calibrate_noise` | `app/src-tauri/src/commands.rs` |
| `dictation_cancel_file` | `app/src-tauri/src/commands.rs` |
| `dictation_list_devices` | `app/src-tauri/src/commands.rs` |
| `dictation_start` | `app/src-tauri/src/commands.rs` |
| `dictation_status` | `app/src-tauri/src/commands.rs` |
| `dictation_stop` | `app/src-tauri/src/commands.rs` |
| `dictation_transcribe_file` | `app/src-tauri/src/commands.rs` |
| `dictation_unload_model` | `app/src-tauri/src/commands.rs` |
| `download_resource` | `app/src-tauri/src/commands.rs` |
| `duplicate_letter_profile` | `app/src-tauri/src/commands.rs` |
| `export_pandoc` | `app/src-tauri/src/commands.rs` |
| `export_pdf` | `app/src-tauri/src/commands.rs` |
| `export_project_zip` | `app/src-tauri/src/commands.rs` |
| `export_single_recipe_pdf_cmd` | `app/src-tauri/src/commands.rs` |
| `export_theme_bundle_cmd` | `app/src-tauri/src/commands.rs` |
| `extract_office_tables_cmd` | `app/src-tauri/src/commands.rs` |
| `extract_word_letter_template` | `app/src-tauri/src/commands.rs` |
| `fetch_safe_html` | `app/src-tauri/src/commands.rs` |
| `fix_import_text` | `app/src-tauri/src/commands.rs` |
| `get_app_about_info` | `app/src-tauri/src/commands.rs` |
| `get_asset_base_url` | `app/src-tauri/src/commands.rs` |
| `get_atmosphere_settings` | `app/src-tauri/src/commands.rs` |
| `get_data_dir_info` | `app/src-tauri/src/commands.rs` |
| `get_dictation_settings` | `app/src-tauri/src/commands.rs` |
| `get_editor_settings` | `app/src-tauri/src/commands.rs` |
| `get_ghostwriter_settings` | `app/src-tauri/src/commands.rs` |
| `get_handbook_markdown` | `app/src-tauri/src/commands.rs` |
| `get_hardware_profile` | `app/src-tauri/src/commands.rs` |
| `get_lektorat_settings` | `app/src-tauri/src/commands.rs` |
| `get_lock_key_states` | `app/src-tauri/src/commands.rs` |
| `get_ruler_buttons` | `app/src-tauri/src/commands.rs` |
| `get_splash_info` | `app/src-tauri/src/commands.rs` |
| `get_startup_open_path` | `app/src-tauri/src/commands.rs` |
| `get_text_core_settings` | `app/src-tauri/src/commands.rs` |
| `get_theme_base_url` | `app/src-tauri/src/commands.rs` |
| `get_theme_schedule_settings` | `app/src-tauri/src/commands.rs` |
| `get_tools_settings` | `app/src-tauri/src/commands.rs` |
| `get_ui_settings` | `app/src-tauri/src/commands.rs` |
| `get_vocabulary` | `app/src-tauri/src/commands.rs` |
| `ghostwriter_suggest` | `app/src-tauri/src/commands.rs` |
| `import_csv` | `app/src-tauri/src/commands.rs` |
| `import_external_document` | `app/src-tauri/src/commands.rs` |
| `import_image` | `app/src-tauri/src/commands.rs` |
| `import_project_zip` | `app/src-tauri/src/commands.rs` |
| `import_theme_bundle_cmd` | `app/src-tauri/src/commands.rs` |
| `list_available_fonts_cmd` | `app/src-tauri/src/commands.rs` |
| `list_csl_styles` | `app/src-tauri/src/commands.rs` |
| `list_dictionaries` | `app/src-tauri/src/commands.rs` |
| `list_icc_profiles` | `app/src-tauri/src/commands.rs` |
| `list_letter_profiles` | `app/src-tauri/src/commands.rs` |
| `list_notes` | `app/src-tauri/src/commands.rs` |
| `list_plugins` | `app/src-tauri/src/commands.rs` |
| `list_presets` | `app/src-tauri/src/commands.rs` |
| `list_project_assets` | `app/src-tauri/src/commands.rs` |
| `list_project_data_files` | `app/src-tauri/src/commands.rs` |
| `list_project_recipes` | `app/src-tauri/src/commands.rs` |
| `list_resources` | `app/src-tauri/src/commands.rs` |
| `list_setzkasten_packages_cmd` | `app/src-tauri/src/commands.rs` |
| `list_snapshot_files` | `app/src-tauri/src/commands.rs` |
| `list_snapshots` | `app/src-tauri/src/commands.rs` |
| `list_themes` | `app/src-tauri/src/commands.rs` |
| `list_word_letter_templates` | `app/src-tauri/src/commands.rs` |
| `load_search_store_cmd` | `app/src-tauri/src/commands.rs` |
| `load_theme_css` | `app/src-tauri/src/commands.rs` |
| `lookup_synonyms` | `app/src-tauri/src/commands.rs` |
| `move_book_block` | `app/src-tauri/src/commands.rs` |
| `move_chapter` | `app/src-tauri/src/commands.rs` |
| `open_data_dir_folder` | `app/src-tauri/src/commands.rs` |
| `open_dicts_folder` | `app/src-tauri/src/commands.rs` |
| `open_exported_pdf` | `app/src-tauri/src/commands.rs` |
| `open_file` | `app/src-tauri/src/commands.rs` |
| `open_lookup_url` | `app/src-tauri/src/commands.rs` |
| `open_project` | `app/src-tauri/src/commands.rs` |
| `parse_recipe_preview` | `app/src-tauri/src/commands.rs` |
| `parse_standalone_recipe_cmd` | `app/src-tauri/src/commands.rs` |
| `preview_project_quotes` | `app/src-tauri/src/commands.rs` |
| `push_search_history_cmd` | `app/src-tauri/src/commands.rs` |
| `read_csv_full` | `app/src-tauri/src/commands.rs` |
| `read_csv_preview` | `app/src-tauri/src/commands.rs` |
| `read_note` | `app/src-tauri/src/commands.rs` |
| `read_plugin_config` | `app/src-tauri/src/commands.rs` |
| `read_project_apparatus_cmd` | `app/src-tauri/src/commands.rs` |
| `read_project_chapters` | `app/src-tauri/src/commands.rs` |
| `read_recipe_file` | `app/src-tauri/src/commands.rs` |
| `read_standalone_recipe_cmd` | `app/src-tauri/src/commands.rs` |
| `read_style_marotten` | `app/src-tauri/src/commands.rs` |
| `record_recent_item` | `app/src-tauri/src/commands.rs` |
| `remove_book_block` | `app/src-tauri/src/commands.rs` |
| `remove_chapter` | `app/src-tauri/src/commands.rs` |
| `remove_resource` | `app/src-tauri/src/commands.rs` |
| `remove_vocabulary_word` | `app/src-tauri/src/commands.rs` |
| `rename_chapter` | `app/src-tauri/src/commands.rs` |
| `rename_note` | `app/src-tauri/src/commands.rs` |
| `render_letter_blindtext_preview` | `app/src-tauri/src/commands.rs` |
| `render_math_svg` | `app/src-tauri/src/commands.rs` |
| `render_preview_svgs` | `app/src-tauri/src/commands.rs` |
| `render_recipe_as_prosa_cmd` | `app/src-tauri/src/commands.rs` |
| `replace_in_project` | `app/src-tauri/src/commands.rs` |
| `restore_snapshot` | `app/src-tauri/src/commands.rs` |
| `run_project_preflight_cmd` | `app/src-tauri/src/commands.rs` |
| `save_atmosphere_settings` | `app/src-tauri/src/commands.rs` |
| `save_dictation_settings` | `app/src-tauri/src/commands.rs` |
| `save_editor_settings` | `app/src-tauri/src/commands.rs` |
| `save_file` | `app/src-tauri/src/commands.rs` |
| `save_ghostwriter_settings` | `app/src-tauri/src/commands.rs` |
| `save_lektorat_settings` | `app/src-tauri/src/commands.rs` |
| `save_letter_profile` | `app/src-tauri/src/commands.rs` |
| `save_project_glossary_cmd` | `app/src-tauri/src/commands.rs` |
| `save_project_register_terms_cmd` | `app/src-tauri/src/commands.rs` |
| `save_project_settings` | `app/src-tauri/src/commands.rs` |
| `save_recipe_file` | `app/src-tauri/src/commands.rs` |
| `save_ruler_buttons` | `app/src-tauri/src/commands.rs` |
| `save_search_store_cmd` | `app/src-tauri/src/commands.rs` |
| `save_standalone_recipe_cmd` | `app/src-tauri/src/commands.rs` |
| `save_text_core_settings` | `app/src-tauri/src/commands.rs` |
| `save_theme_schedule_settings` | `app/src-tauri/src/commands.rs` |
| `save_tools_settings` | `app/src-tauri/src/commands.rs` |
| `save_ui_settings` | `app/src-tauri/src/commands.rs` |
| `save_user_theme_cmd` | `app/src-tauri/src/commands.rs` |
| `search_project` | `app/src-tauri/src/commands.rs` |
| `set_active_root` | `app/src-tauri/src/commands.rs` |
| `set_plugin_enabled` | `app/src-tauri/src/commands.rs` |
| `set_splash_status` | `app/src-tauri/src/commands.rs` |
| `set_window_decorations` | `app/src-tauri/src/commands.rs` |
| `show_splashscreen` | `app/src-tauri/src/commands.rs` |
| `spellcheck_document` | `app/src-tauri/src/commands.rs` |
| `spellcheck_suggest` | `app/src-tauri/src/commands.rs` |
| `taxo_build_chapter_context` | `app/src-tauri/src/commands.rs` |
| `taxo_delete_card` | `app/src-tauri/src/commands.rs` |
| `taxo_import_external` | `app/src-tauri/src/commands.rs` |
| `taxo_init_profile` | `app/src-tauri/src/commands.rs` |
| `taxo_list` | `app/src-tauri/src/commands.rs` |
| `taxo_migrate_yaml` | `app/src-tauri/src/commands.rs` |
| `taxo_save_card` | `app/src-tauri/src/commands.rs` |
| `taxo_save_raw` | `app/src-tauri/src/commands.rs` |
| `taxo_scan_radar` | `app/src-tauri/src/commands.rs` |
| `text_core_build_taxo_draft` | `app/src-tauri/src/commands.rs` |
| `text_core_build_taxo_draft` | `app/src-tauri/src/commands.rs` |
| `text_core_cancel` | `app/src-tauri/src/commands.rs` |
| `text_core_cancel` | `app/src-tauri/src/commands.rs` |
| `text_core_check_commas` | `app/src-tauri/src/commands.rs` |
| `text_core_check_commas` | `app/src-tauri/src/commands.rs` |
| `text_core_check_confusables` | `app/src-tauri/src/commands.rs` |
| `text_core_check_confusables` | `app/src-tauri/src/commands.rs` |
| `text_core_consistency_check` | `app/src-tauri/src/commands.rs` |
| `text_core_consistency_check` | `app/src-tauri/src/commands.rs` |
| `text_core_detect_languages` | `app/src-tauri/src/commands.rs` |
| `text_core_detect_languages` | `app/src-tauri/src/commands.rs` |
| `text_core_extract_entities` | `app/src-tauri/src/commands.rs` |
| `text_core_extract_entities` | `app/src-tauri/src/commands.rs` |
| `text_core_extract_times` | `app/src-tauri/src/commands.rs` |
| `text_core_extract_times` | `app/src-tauri/src/commands.rs` |
| `text_core_find_duplicates` | `app/src-tauri/src/commands.rs` |
| `text_core_find_duplicates` | `app/src-tauri/src/commands.rs` |
| `text_core_list_byom_models` | `app/src-tauri/src/commands.rs` |
| `text_core_list_byom_models` | `app/src-tauri/src/commands.rs` |
| `text_core_note_echoes` | `app/src-tauri/src/commands.rs` |
| `text_core_note_echoes` | `app/src-tauri/src/commands.rs` |
| `text_core_open_llm_folder` | `app/src-tauri/src/commands.rs` |
| `text_core_open_llm_folder` | `app/src-tauri/src/commands.rs` |
| `text_core_run_workshop_task` | `app/src-tauri/src/commands.rs` |
| `text_core_run_workshop_task` | `app/src-tauri/src/commands.rs` |
| `text_core_status` | `app/src-tauri/src/commands.rs` |
| `text_core_status` | `app/src-tauri/src/commands.rs` |
| `text_core_unload` | `app/src-tauri/src/commands.rs` |
| `text_core_unload` | `app/src-tauri/src/commands.rs` |
| `update_book_block` | `app/src-tauri/src/commands.rs` |
| `vectorize_preview` | `app/src-tauri/src/commands.rs` |
| `vectorize_save` | `app/src-tauri/src/commands.rs` |
| `write_csv_full` | `app/src-tauri/src/commands.rs` |
| `write_note` | `app/src-tauri/src/commands.rs` |
| `write_plugin_config` | `app/src-tauri/src/commands.rs` |

---

## 3. Frontend-Module (`app/ui/src/`)

- **`api/tauri.js`**: Exporte: `isTauriRuntime`, `openManuscriptFile`, `saveManuscriptFile`, `openProjectFolder`, `createProjectFolder`, `saveProjectSettings`, `listResources`, `downloadResource`, `removeResource`, `listSnapshots` *(+208 weitere)*
- **`desk.js`**: Dekorative 4-Ecken-Rahmen (aus 1 oder 2 Grafiken) und optionale Schreibtisch-Requisiten. Arbeitet vollständig mit `pointer-events: none` und 0 % Idle-CPU-Last. — Exporte: `setupDeskDecor`
- **`editor/bibCitations.js`**: Exporte: `setEditorBibEntries`, `createBibCitationsExtension`
- **`editor/blockWidgets.js`**: Exporte: `refreshBlockWidgetsEffect`, `createBlockWidgetsExtension`, `createBlockWidgetRegistry`
- **`editor/bookProsa.js`**: Exporte: `setFootnoteOffsetEffect`, `footnoteOffsetField`, `scanFootnotes`, `scanRegisterEntries`, `scanAnkers`, `createBookProsaExtension`
- **`editor/docHeader.js`**: Parst und formatiert den optionalen `// @sm ...`-Kopfkommentar in Zeile 1 einzelner `.typ`-Dateien. — Exporte: `parseDocHeader`, `formatDocHeader`, `upsertDocHeader`
- **`editor/editor.js`**: Exporte: `setSpellErrors`, `setFillerHighlights`, `setCommaHints`, `setQuoteHighlights`, `setUnclosedQuotes`, `setFootnoteOffset`, `refreshMathWidgets`, `setEditorFocusDimming`, `setGhostwriterConfig`, `setSearchHighlights` *(+10 weitere)*
- **`editor/floatingToolbar.js`**: Exporte: `createFloatingToolbarExtension`
- **`editor/ghostwriter.js`**: Exporte: `createGhostwriterExtension`
- **`editor/interactiveCards.js`**: Exporte: `refreshInteractiveCardsEffect`, `toggleRawBlockEffect`, `createInteractiveCardsExtension`
- **`editor/invisibleChars.js`**: Exporte: `invisibleCharsCompartment`, `createInvisibleCharsExtension`, `setShowInvisibleChars`
- **`editor/lektoratMarks.js`**: Exporte: `setSpellErrorsEffect`, `setFillerHighlightsEffect`, `refreshLektoratMarksEffect`, `scanCorrectionMarks`, `findAttachedNotizBefore`, `serializeCorrectionMark`, `insertCorrectionMark`, `acceptReplacementForMark`, `rejectReplacementForMark`, `applyMarkResolution` *(+8 weitere)*
- **`editor/livePreview.js`**: Exporte: `livePreviewPlugin`
- **`editor/mathWidgets.js`**: Findet Typst-Inline-Formeln (`$...$`) und Blockformeln (`$ ... $` + optional `<eq:label>`). Überspringt ` ``` `-Codeblöcke, Zeilenkommentare `//`, Inline-Raw ``… — Exporte: `refreshMathWidgetsEffect`, `scanMathSpans`, `createMathWidgetsExtension`
- **`editor/prosaBlocks.js`**: Reiner, DOM-freier Parser & Serializer für Prosa-Typst-Bausteine (Spec 003). — Exporte: `escapeTypstCellText`, `unescapeTypstCellText`, `normalizeAlignmentToken`, `parseTableAlignments`, `parseTableWidths`, `gridSpansCrossHeader`, `inferSafeHeaderRows`, `hasTableStyleOverrides`, `parseDelimitedText`, `rowsToGrid` *(+10 weitere)*
- **`editor/smartQuotes.js`**: Exporte: `setCommaHintsEffect`, `setQuoteHighlightsEffect`, `setUnclosedQuotesEffect`, `QUOTE_STYLES`, `resolveQuotePair`, `computeQuoteContextAt`, `createSmartQuotesExtension`, `createQuoteAndCommaDecorationsExtension`, `analyzeQuotesLocal`
- **`editor/tableHtmlImport.js`**: Konverter für HTML-Zwischenablage (Word, Writer, Excel, Calc, Browser) und Rust-ImportedTableDto (Spec 027). — Exporte: `parseHtmlTable`, `importedTableToModalData`
- **`editor/whitelistPaste.js`**: Exporte: `domToProsaTypst`, `extractLargeTableFromDom`, `extractLargeHtmlTable`, `htmlToProsaTypst`, `createWhitelistPasteExtension`, `pastePlainText`
- **`main.js`**: —
- **`mechanics.js`**: 60-FPS-Canvas-Mechanik-Engine 2.0 (0 % CPU-Last im Ruhezustand). Unterstützt Chassis-Blenden, tipp-gekoppelte Zahnräder (mit Übersetzungsverhältnis & fixem Scha… — Exporte: `createMechanicsEngine`
- **`plugin-api.js`**: Plugin-Host für Schreibmaschine RS (API v3.0). Lädt aktivierte Vanilla-JS-Plugins als ES-Module mit vollständiger Fehler-Isolation und sauberem Live-Neuladen. — Exporte: `createPluginHost`
- **`splash.js`**: —
- **`ui/aboutModal.js`**: „Über Schreibmaschine RS“-Dialog (Spec 022 §4): Dual-Medaillon (Sternbild Gemini & Human-Avatar), Version, aktive Features, Datenordner inkl. Öffnen-Button und … — Exporte: `setupAboutModal`
- **`ui/autoTheme.js`**: Automatischer Tag-/Nacht-Theme-Wechsel ohne Polling (0 % Idle-Last). Unterstützt `off`, `system` (`prefers-color-scheme`) und `schedule` (exakter Einzel-Timer). — Exporte: `createAutoThemeController`
- **`ui/bibAssistantModal.js`**: Interaktiver 3-Schritt-Assistent: Fließtext-Literaturverzeichnis & Fußnoten → BibTeX (Spec 015). 1. Markierung oder automatisch erkannten `== Literatur`-Abschni… — Exporte: `setupBibAssistantModal`
- **`ui/blindtext.js`**: Blindtext-Generator & editierbare Vorlagen-Verwaltung (Spec 022 §3): Klassisches Lorem Ipsum, deutscher Prosa-Blindtext, Prosa-Typst-Muster sowie eigene Benutze… — Exporte: `BLINDTEXT_LOREM`, `BLINDTEXT_GERMAN`, `BLINDTEXT_PROSA_TYPST`, `DEFAULT_BLINDTEXT_PRESETS`, `repeatBlindtext`, `createBlindtextStore`
- **`ui/bookBlueprint.js`**: Modularer Buch-Bauplan (`[[book]]`) im linken Projekt-Drawer (Spec 013). Unterstützt Drag & Drop, Export-Häkchen, Status-Badges, Wortzähler, + Baustein und Bear… — Exporte: `BOOK_BLOCK_TYPES`, `openBookBlockEditor`, `renderBookBlueprintList`
- **`ui/commandPalette.js`**: Schnelle Befehlspalette (`Strg+P`) für Kern- und Plugin-Befehle. — Exporte: `setupCommandPalette`
- **`ui/csvModal.js`**: Overlay-Modal zum Bearbeiten externer UTF-8-CSV/TSV-Tabellen (Spec 003). — Exporte: `setupCsvModal`
- **`ui/diagramModal.js`**: Exporte: `setupDiagramModal`
- **`ui/dictationDrawer.js`**: Rechtes Werkbank-Panel „Diktat“ (CPU-First Parakeet TDT v3, Silero VAD, 60-FPS-Pegelkurve, Ambience-Ducking, TurboBias-Hotwords & Audio-Datei-Transkription, Spe… — Exporte: `setupDictationDrawer`
- **`ui/diffModal.js`**: Redaktions-Diff Overlay-Modal (Spec 017 §7). Vergleicht das aktuelle Kapitel gegen einen Snapshot oder eine externe Datei (.typ/.docx/.odt/.md) und wandelt Abwe… — Exporte: `setupDiffModal`
- **`ui/drawers.js`**: Steuert statische und dynamische (Plugin-)Overlay-Drawer mit vertikalen Rand-Reiter-Gruppen. Öffnen verschiebt niemals das zentrierte Papierblatt. — Exporte: `setupDrawers`
- **`ui/editorContextMenu.js`**: Exporte: `setupEditorContextMenu`
- **`ui/findBar.js`**: Schwebende Suchen-&-Ersetzen-Leiste (Strg+F / Strg+H), inkl. Suchverlauf & Regex-Favoriten (Spec 022). — Exporte: `setupFindBar`
- **`ui/footnoteApparatus.js`**: 2-Modi-Fußnoten-Apparat (Spec 013, `Strg+Alt+F`): - Modus 1: „Alle im Kapitel“ - Modus 2: „Aktuelle Seite / Sichtbereich“ - Live-Sync zurück ins zugehörige `#fo… — Exporte: `setupFootnoteApparatus`
- **`ui/helpModal.js`**: Exporte: `setupHelpModal`
- **`ui/importAssistantModal.js`**: Schlanker Import-Struktur-Assistent (Spec 017 §5.2). Repariert ausgewählte Import-Altlasten in einem einzigen Strg+Z-Schritt und verweist für Literatur-Fußnoten… — Exporte: `setupImportAssistantModal`
- **`ui/lektoratDrawer.js`**: Exporte: `setupLektoratDrawer`
- **`ui/letterPane.js`**: Briefkopf-Editor (im linken Import-&-Export-Drawer) & Word-Briefvorlagen-Extraktor (Spec 018). — Exporte: `setupLetterPane`
- **`ui/letterProfileModal.js`**: Dialog zur Verwaltung wiederverwendbarer Absender-/Fußzeilen-Profile (`brief_profile.toml`, Spec 018). — Exporte: `setupLetterProfileModal`
- **`ui/lockKeys.js`**: Event-gesteuerter CapsLock-/NumLock-Indikator (0 % Idle-Last, kein Polling). Aktualisiert beim Tippen über `getModifierState` und beim Start/Fensterfokus über R… — Exporte: `setupLockKeys`
- **`ui/markdownRender.js`**: Schlanker, XSS-sicherer Offline-Markdown-Renderer für das Handbuch (F1) und die Lizenz-/Info-Ansicht im „Über Schreibmaschine RS“-Dialog. — Exporte: `renderMarkdown`
- **`ui/notesDrawer.js`**: Rechter Overlay-Drawer für reine UTF-8-Klartext-Notizen (`<projekt>/notizen/` oder `<data_dir>/notizen/`). — Exporte: `setupNotesDrawer`
- **`ui/outlineAndStats.js`**: Extrahiert = / == / === / ==== Überschriften (ignoriert ```-Codeblöcke) für die Gliederung. — Exporte: `extractHeadings`, `renderOutline`, `computeTextStats`, `renderStatsBar`
- **`ui/pageGuides.js`**: Zeichnet dezente, rein optische Seitentrennlinien ("Seite 2", "Normseite 2", "Brief S. 2") auf dem wachsenden Papierblatt, ohne das Manuskript zu verändern (Spe… — Exporte: `setupPageGuides`
- **`ui/preflightPane.js`**: Einheitlicher Druck-Preflight & Übergabe-Paket „Verpacken“ (.zip) als Sub-Tab im linken Import-&-Export-Drawer (Spec 017). — Exporte: `setupPreflightPane`
- **`ui/previewOverlay.js`**: Einheitliches `F5`-Papier-Lesevorschau-Overlay & Buch-Leuchttisch (Spec 016). Alle 3 Ansichtsmodi (Einzelseite, Doppelseiten-Aufschlag, Leuchttisch-Raster) nutz… — Exporte: `setupPreviewOverlay`
- **`ui/projectSearchModal.js`**: Projektweites Suchen & Ersetzen (`Strg+Umschalt+H`) mit automatischem Sicherheits-Snapshot. — Exporte: `setupProjectSearchModal`
- **`ui/promptModal.js`**: Schlanke, zuverlässige In-App-Modals (kein window.prompt/confirm in WebView2). — Exporte: `setupPromptModal`
- **`ui/recipeEditorModal.js`**: Exporte: `setupRecipeEditorModal`
- **`ui/recipeInsertModal.js`**: Exporte: `setupRecipeInsertModal`
- **`ui/resourcesModal.js`**: Opt-in Ressourcen-Manager (SHA-256-geprüft, Zip-Slip-sicher, portable-kompatibel). — Exporte: `setupResourcesModal`
- **`ui/ruler.js`**: Reiner Zustands-Tracker für die Wagenrücklauf-Klingel (1× pro Zeile beim Überschreiten der Grenze). — Exporte: `createBellTracker`, `setupRuler`
- **`ui/snapshotsModal.js`**: Dialog für rotierende Projekt-Snapshots (`.snapshots/`) inkl. Einzeldatei- und Komplett-Wiederherstellung. — Exporte: `setupSnapshotsModal`
- **`ui/sourcesDrawer.js`**: Linker Drawer: Quellen-Werkstatt (`literatur.bib`, Spec 015). - Filter: Alle | Im Text zitiert | Ungenutzt | Unvollständig - Hygiene-Warnleiste (`bib_hygiene`) … — Exporte: `setupSourcesDrawer`
- **`ui/sourcesEditorModal.js`**: Exporte: `setupSourcesEditorModal`
- **`ui/tableModal.js`**: Exporte: `setupTableModal`
- **`ui/taxoDrawer.js`**: Linker Drawer: TaxoLang-Notizkasten (Spec 014). - 3 Sichten: Baum (`parent:`), Kategorie, Chronologie (`date`/`year`) - Live-Filter nach Titel, `~`-Synonymen, `… — Exporte: `setupTaxoDrawer`
- **`ui/taxoEditorModal.js`**: Dynamischer Profil-Zettel-Editor (Spec 014 §3). Rendert Kernfelder + einklappbare Zusatzfelder + [+ Feld] dynamisch aus `.profile.toml`, unterstützt Formular ↔ … — Exporte: `setupTaxoEditorModal`
- **`ui/textCoreDrawer.js`**: Rechtes Werkbank-Panel „KI-Werkstatt“ (`text_core` T0–T6, ProjektGedächtnis & BYOM, Spec 021). Leitprinzip: Der Autor schreibt, die Technik prüft und ordnet. Ke… — Exporte: `setupTextCoreDrawer`
- **`ui/themeGallery.js`**: Rendert die visuelle 2-Spalten-Themengalerie mit optionalem `preview.png` oder automatischer Live-Miniaturkarte aus den Farben von `[preview]` in `theme.toml`. — Exporte: `renderThemeGallery`
- **`ui/themeStudioModal.js`**: Exporte: `wcagContrast`, `setupThemeStudioModal`
- **`ui/titlebar.js`**: Steuert die eigene, theme-fähige HTML-Titelleiste (34 px) inkl. Schnellaktionen, Fenstersteuerung, Fokus-Modus-Auto-Hide, Speicher-Lämpchen und Tagesziel-Faden. — Exporte: `setupTitlebar`
- **`ui/vectorizeModal.js`**: Overlay-Modal für die eingebaute Rust-Vektor-Werkstatt (`vtracer`, Spec 023). — Exporte: `createVectorizeModal`
- **`ui/workshopsDrawer.js`**: Exporte: `setupWorkshopsDrawer`
- **`wasmLoader.js`**: Gemeinsamer WebAssembly-Loader für die sprachagnostische WASM-Plugin-Schiene (Spec 028–033). Erwartete lineare Speicher-ABI: - memory: WebAssembly.Memory - allo… — Exporte: `pluginAssetUrl`, `createWasmAbiHandle`, `loadWasmModule`, `clearWasmCache`

---

## 4. Prosa-Typst-Bausteine (`assets/templates/universal.typ`)

Exportierte Makros im `_prosa_scope`: `#bild`, `#bildreihe`, `#umfluss`, `#vollbild`, `#vakat`, `#zweispaltig`, `#spaltenumbruch`, `#csv-tabelle`, `#rezept`, `#rezept-spalten`, `#zutat`, `#szene`, `#initiale`, `#brief`, `#zierkasten`, `#zierrahmen`, `#vignette`, `#tiny`, `#scriptsize`, `#footnotesize`, `#small`, `#large`, `#Large`, `#LARGE`, `#huge`, `#Huge`, `#gesperrt`, `#ins`, `#del`, `#sub`, `#mark`, `#notiz`, `#lang`, `#ohne-einzug`, `#einzug`, `#reg`, `#gl`, `#anker`, `#infobox`, `#tabelle`, `#rand`, `#randbild`, `#zeit`, `#glossar`, `#ueber`, `#rubrum`, `#rubr`, `#alinea`, `#synopse`, `#antiqua`, `#spitzkolumne`, `#manicula`, `#chem`, `#si`, `#sparkline`, `#massstab`, `#inschrift`, `#rn`, `#stelle`, `#rolle`, `#vers`, `#glosse`, `#satz`, `#definition`, `#beispiel`, `#beweis`, `#variablen`, `#art`, `#schluessel`, `#werk`, `#fund`, `#tafel`, `#vergleich`, `#verweis-rand`, `#unsicher`, `#b`, `#kreuz`, `#aufloesung`, `#gb`, `#akkord`

---

## 5. Eingebaute Presets, Themes & Plugins

### Presets (`assets/presets/`, 8)

- **`artikel_a4.toml`** — Artikel (DIN A4)
- **`brief_din5008.toml`** — Brief (DIN 5008, A4)
- **`jahrbuch.toml`** — Jahrbuch / Sammelband (170×240 mm)
- **`kochbuch.toml`** — Kochbuch (170×240 mm)
- **`manuskript_normseite.toml`** — Normseite (Manuskript, DIN A4)
- **`sachbuch.toml`** — Sachbuch / Fachbuch (170×240 mm)
- **`taschenbuch.toml`** — Taschenbuch (120×190 mm)
- **`tufte_marginalien.toml`** — Tufte-Marginalien & Historischer Satz

### Themes (`assets/themes/`, 4)

- **`nacht`** — Nacht (`dark`)
- **`papier-hell`** — Papier Hell (`light`)
- **`scifi`** — Sci-Fi 2300 (`dark`)
- **`steampunk`** — Steampunk (`dark`)

### Built-in-Plugins (`assets/plugins/`, 14)

- **`abcjs`** — Notensatz-Incipits (ABC / abcjs) (`v1.0.0`)
- **`buch_apparat`** — Buch-Apparat (Register & Glossar) (`v1.0.0`)
- **`daisy_wheel`** — Typenrad-Renderer (Daisy Wheel) (`v1.0.0`)
- **`fachsatz`** — MINT- & Fachsatz-Werkstatt (`v1.0.0`)
- **`glyphen`** — Glyphen-Picker (`v1.0.0`)
- **`histcalc`** — Historischer Quellenrechner (`v1.0.0`)
- **`manuskript_detektiv`** — Manuskript-Detektiv (`v1.0.0`)
- **`mermaid`** — Diagramm- & Daten-Werkstatt (`v2.0.0`)
- **`mikrotypografie`** — Mikrotypografie v2 (`v2.0.0`)
- **`ocr_fraktur`** — OCR-, Langes-s- & Editions-Werkstatt (`v1.0.0`)
- **`stilmetrik`** — Stilmetrik & Kapitel-Röntgen (`v1.0.0`)
- **`web_schaeler`** — Web-Schäler (Artikel, BibTeX & Rezept) (`v1.0.0`)
- **`zeitstrahl`** — Zeitstrahl- & Synchronopse-Werkstatt (`v1.0.0`)
- **`zierrat`** — Prozeduraler Zierrat & Schmuckinitialen (`v1.0.0`)
