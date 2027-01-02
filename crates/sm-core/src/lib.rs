pub mod apparatus;
pub mod archive;
pub mod bib;
pub mod bib_fetch;
pub mod bib_hygiene;
pub mod book_export;
pub mod comma_check;
pub mod compiler;
pub mod cooklang_bridge;
pub mod diff;
pub mod doc_header;
pub mod document;
pub mod error;
pub mod ghostwriter;
pub mod ghostscript;
pub mod hardware;
pub mod import;
pub mod letter;
pub mod media;
pub mod notes;
pub mod pandoc;
pub mod plugin;
pub mod preflight;
pub mod preset;
pub mod project;
pub mod prosa_lexer;
pub mod quotes;
pub mod resolver;
pub mod resources;
pub mod search;
pub mod settings;
pub mod setzkasten;
pub mod snapshots;
pub mod spellcheck;
pub mod tables;
pub mod taxo;
pub mod theme;
pub mod thesaurus;
pub mod tools;
pub mod vectorizer;
pub mod vocabulary;
pub mod word_letter;

pub use apparatus::{
    collect_public_glossary_for_export, read_project_apparatus, save_glossary_toml,
    save_register_terms_toml, GlossaryEntry, ProjectApparatusDto, RegisterTerm,
    EIGENNAMEN_FILE_NAME, GLOSSARY_FILE_NAME, REGISTER_TERMS_FILE_NAME,
};
pub use archive::{
    create_zip_from_dir, create_zip_from_entries, export_project_zip, extract_single_file_safe,
    extract_zip_safe, import_project_zip, list_zip_entries, ZipSummary,
};
pub use bib::{
    collect_bib_keys, delete_bib_entry, detect_manual_bib_section, find_duplicate_in_entries,
    generate_citation_key, import_bibtex_clipboard, library_has_enriched_manuscripts,
    load_bib_entries, normalize_latex_umlauts, parse_bib_entries, parse_bib_library_enriched,
    parse_manual_bibliography, render_entry_csl_preview, resolve_bib_path, scan_bib_radar,
    scan_footnote_citation_matches, serialize_bib_entry, upsert_bib_entry, upsert_bib_raw,
    BibEntry, BibPreviewResult, BibRadarHit, FootnoteMatchCandidate, ManualBibSection,
    ParsedReferenceCandidate, DEFAULT_BIB_FILE,
};
pub use bib_fetch::{
    extract_html_metadata_to_bib, fetch_doi, fetch_isbn, fetch_source, fetch_url,
    follow_redirects_with_policy, is_blocked_ip, is_valid_isbn_checksum, parse_dc_xml_to_bib,
    safe_http_get, sanitize_url, validate_and_resolve_public_url, validate_url_scheme_only,
    BibFetchResult, FETCH_TIMEOUT_SECS, MAX_REDIRECT_HOPS, MAX_RESPONSE_BYTES,
};
pub use bib_hygiene::{
    run_bib_hygiene, run_project_bib_hygiene, BibHygieneFinding, BibHygieneKind, BibHygieneReport,
    BibHygieneSeverity,
};
pub use book_export::{
    apply_hyphenation_exceptions, build_authors_index, derive_author_sort_key, extract_cited_keys,
    german_sort_key, list_available_csl_styles, load_bib_library, load_hyphenation_exceptions,
    prepare_book_export, prepare_book_export_with_options, prepare_chapter_preview,
    prepare_single_chapter_export, render_chapter_bibliography_typst, resolve_csl_file_and_style,
    sanitize_batch_filename, AuthorIndexEntry, BookPlanBibliography, BookPlanBlock,
    BookPlanPayload, PreparedBookExport, FRONTMATTER_BLOCK_TYPES, HYPHENATION_FILE_NAME,
    STAGED_BIB_DIR,
};
pub use diff::{
    apply_diff_as_correction_marks, compute_editorial_diff, DiffHunk, DiffHunkKind, DiffResult,
    DiffStats,
};
pub use ghostscript::{
    build_ghostscript_args, run_ghostscript, GhostscriptOptions, GhostscriptProfile,
    GhostscriptResult,
};
pub use import::{
    analyze_import_structure, clean_imported_typst, convert_djot_to_prosa_typst,
    convert_html_fallback, convert_markdown_fallback, fix_import_issues, import_document,
    ImportAnalysis, ImportIssue, ImportIssueKind, ImportResult,
};
pub use pandoc::{
    run_pandoc_export, stage_pandoc_assets, translate_prosa_for_pandoc, PandocExportRequest,
    PandocExportResult, PandocFormat,
};
pub use preflight::{
    create_print_package, format_preflight_report_txt, run_project_preflight, ImageDpiReport,
    PreflightCategory, PreflightFinding, PreflightReport, PreflightSeverity,
};
pub use tools::{
    detect_all_tools, detect_ghostscript, detect_pandoc, list_installed_icc_profiles,
    IccProfileInfo, ToolStatus, ToolsStatusReport,
};
pub use vectorizer::{
    save_vectorized_svg, vectorize_file, vectorize_image_bytes, VectorizeMode, VectorizeOptions,
    VectorizeResult, VectorizeSaveResult, MAX_RASTER_BYTES, MAX_VECTORIZE_DIM,
};
pub use cooklang_bridge::{
    build_standalone_recipe_typst, create_recipe_file, list_project_recipes,
    parse_recipe_with_warenkunde, parse_standalone_recipe_preview, read_recipe_file,
    read_standalone_recipe_file, save_standalone_recipe_file, write_recipe_file,
    RecipeFileEntry, RecipeFormatOptions, RecipePreviewPayload,
};
pub use ghostwriter::GhostwriterIndex;
pub use sm_cooklang;
pub use comma_check::{analyze_commas, CommaHint, HintSource};
pub use compiler::{
    compile_inline, compile_staged, to_typst_root_relative, CliTypstCompiler, CompileRequest,
    CompileResult, StagedCompileRequest, TypstCompiler,
};
pub use doc_header::{
    format_sm_header, parse_sm_header, remove_sm_header, upsert_sm_header, DocHeaderConfig,
};
pub use document::{read_manuscript, write_manuscript};
pub use error::CoreError;
pub use media::{
    detect_csv_delimiter, import_csv, import_image, parse_csv, read_csv_full, read_csv_preview,
    resolve_project_relative, sanitize_filename, serialize_csv, write_csv_full, CsvData,
    CsvPreview, ALLOWED_CSV_EXTS, ALLOWED_IMAGE_EXTS, DATA_DIR_NAME, IMAGES_DIR_NAME,
};
pub use notes::{
    delete_note, list_notes, read_note, rename_note, write_note, NoteEntry, ALLOWED_NOTE_EXTS,
    NOTES_DIR_NAME,
};
pub use plugin::{
    resolve_plugin_asset, scan_plugins, DiscoveredPlugin, PluginManifest, PLUGIN_MANIFEST_NAME,
};
pub use letter::{
    build_blindtext_letter_sample, delete_letter_profile, duplicate_letter_profile,
    load_letter_profiles, resolve_letter_config, save_letter_profiles, upsert_letter_profile,
    EffectiveLetterConfig, LetterMeta, LetterProfile, LetterProfileStore,
    BRIEF_PROFILES_FILE_NAME,
};
pub use word_letter::{
    delete_word_letter_template, extract_word_letter_template, list_word_letter_templates,
    stage_template_media, typst_str_literal, word_template_preset_path, ExtractedWordTemplateInfo,
    WordMarginsMm, WordTemplateSummary,
};
pub use preset::{
    load_all_presets, load_preset, load_presets_from_dir, resolve_preset_template_path,
    EffectiveExportConfig, ExportMeta, ExportOverrides, FootnoteConfig, HeaderConfig, PageConfig,
    Preset, RecipeDefaultsConfig, StructureConfig, TableDefaultsConfig, TypographyConfig,
};
pub use project::{
    add_book_block, add_project_chapter, create_project, create_project_with_template,
    load_project, move_book_block, move_project_chapter, remove_book_block, remove_project_chapter,
    rename_project_chapter, save_project_manifest, update_book_block, update_project_settings,
    BookAuthor, BookBlock, ChapterEntry, LoadedProject, ProjectBibliography, ProjectFootnotes,
    ProjectLayout, ProjectLayoutOverrides, ProjectManifest, ProjectMeta, ProjectTypography,
    ProjectUiConfig, PROJECT_MANIFEST_NAME,
};
pub use prosa_lexer::{lex_prosa_typst, prose_spans, LexSpan, SpanKind};
pub use quotes::{
    analyze_quotes, apply_project_quote_conversion, convert_text_quotes,
    preview_project_quote_conversion, resolve_quote_style, DetectedQuote,
    ProjectQuoteConvertResult, ProjectQuoteFilePreview, QuoteConversionEdit, QuotePair,
    QuoteReport, UnclosedQuote,
};
pub use resolver::{ResolvedResource, ResourceLayer, ResourceResolver};
pub use resources::{
    install_verified_resource_files, install_verified_resource_from_file,
    list_resources_with_status, load_resource_manifest, remove_resource,
    validate_resource_entry_hashes, verify_sha256_file, ResourceEntry, ResourceFileSpec,
    ResourceManifest, ResourceStatusDto, RESOURCES_MANIFEST_NAME,
};
pub use search::{
    replace_in_project, search_project, ProjectFileMatches, ProjectReplaceResult,
    ProjectSearchMatch, ProjectSearchOptions,
};
pub use hardware::{
    detect_hardware_profile, recommend_for_hardware, GpuVendor, HardwareProfile,
    HardwareRecommendations,
};
pub use settings::{
    build_lookup_url, load_search_store, load_settings, push_recent_item, push_search_history,
    read_plugin_config, save_search_store, save_settings, validate_id, write_plugin_config,
    AppSettings, AtmosphereSettings, DictationSettings, EditorSettings, GhostwriterSettings,
    LektoratSettings, LookupSource, RecentEntry, RegexFavorite, RulerButtonSlot,
    RulerButtonsSettings, RulerSettings, SearchHistoryStore, TextCoreSettings, ThemeSettings,
    ToolsSettings, UiSettings, PLUGIN_CONFIGS_DIR_NAME, REGEX_PATTERNS_FILE_NAME,
    SETTINGS_FILE_NAME,
};
pub use setzkasten::{
    discover_setzkasten_packages, inject_svg_colors, load_setzkasten_package,
    resolve_setzkasten_runtime, DiscoveredSetzkasten, ResolvedSetzkastenPayload,
    SetzkastenColors, SetzkastenConfig, SetzkastenElements, SetzkastenManifest,
    SetzkastenSummaryDto, SETZKASTEN_CATEGORY, SETZKASTEN_MANIFEST_NAME, VECTORS_SUBDIR,
};
pub use snapshots::{
    create_snapshot, list_snapshot_files, list_snapshots, maybe_create_auto_snapshot,
    restore_snapshot, SnapshotInfo, SNAPSHOTS_DIR_NAME,
};
pub use spellcheck::{
    check_text_spelling, list_available_dictionaries, load_dictionary, read_hunspell_text,
    suggest_word, DictInfo, SpellDictionary, SpellIssue,
};
pub use tables::{
    escape_typst_cell_text, extract_docx_tables, extract_odt_tables, extract_office_tables,
    infer_safe_header_rows, normalize_spans, sanitize_spans_for_header,
    span_crosses_header_boundary, unescape_typst_cell_text, ImportedTableDto, TableSpanDto,
    ALIGN_CENTER, ALIGN_DEFAULT, ALIGN_LEFT, ALIGN_RIGHT,
};
pub use taxo::{
    build_chapter_context, collect_taxo_vocabulary_terms, delete_taxo_card, find_co_occurrences,
    import_taxo_from_external, init_taxo_profile, list_taxo_cards, load_taxo_profile,
    migrate_legacy_yaml, parse_taxo_card, save_taxo_card, save_taxo_card_raw, scan_chapter_radar,
    serialize_taxo_card, slugify_taxo_id, taxo_body_to_plain, taxo_dir, taxo_engine_name,
    ChapterContextCard, ChapterContextPacket, RadarHit, RadarSectionGroup, TaxoAttribute,
    TaxoCard, TaxoDraft, TaxoFieldSpec, TaxoProfile, TaxoRelation, TAXO_DIR_NAME,
    TAXO_PROFILE_FILE_NAME,
};
pub use theme::{
    export_theme_bundle, import_theme_bundle, load_theme_css, resolve_theme_asset,
    rewrite_theme_css_urls, save_user_theme, scan_themes, wcag_contrast_ratio, DiscoveredTheme,
    ThemeAtmosphere, ThemeDesk, ThemeDeskCorners, ThemeDeskProp, ThemeGear, ThemeManifest,
    ThemeMechanics, ThemePreview, ThemeRuler, ThemeStudioPayload, THEME_CSS_NAME,
    THEME_MANIFEST_NAME,
};
pub use thesaurus::{find_thesaurus_file, SynonymEntry, SynonymGroup, ThesaurusIndex};
pub use vocabulary::{
    add_word_to_file, load_style_marotten, remove_word_from_file, ProjectVocabulary,
    VocabularyDto, STYLE_MAROTTEN_FILE_NAME, VOCABULARY_FILE_NAME,
};
