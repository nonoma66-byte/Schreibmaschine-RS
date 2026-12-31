use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sm_core::{load_preset, resolve_setzkasten_runtime, ExportOverrides, ResourceResolver};
use sm_typst::{EmbeddedTypstCompiler, StagedPreviewRequest};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_dir(prefix: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!("{prefix}_{}_{}", std::process::id(), n));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn setzkasten_macros_and_separated_fonts_compile_cleanly() {
    let assets_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let template_path = assets_dir.join("templates/universal.typ");
    let preset = load_preset(&assets_dir.join("presets/artikel_a4.toml")).unwrap();
    let root = temp_dir("sm023_typst");
    let data_dir = root.join("data");
    let resolver = ResourceResolver::new(None, data_dir, assets_dir.clone());

    let compiler = EmbeddedTypstCompiler::new();
    let fonts = compiler.list_available_fonts(None);
    assert!(
        fonts.iter().any(|f| f.family.to_lowercase().contains("libertinus")),
        "Expected embedded Libertinus font in {fonts:?}"
    );

    let body = r##"= Erstes Kapitel

#initiale[E]s war ein ruhiger Morgen im alten Satzkeller. Die Bleibuchstaben lagen geordnet in ihren Fächern, und ein feines #vignette("szene") zierte den Beginn des Buches.

#szene

#brief[
Sehr geehrte Leserin,

dieser Briefblock trägt ein dezentes Buchdruck-Siegel in der oberen rechten Ecke.
]

#zierkasten(titel: "Leitsatz")[
Gute Typografie fällt nicht auf — sie trägt den Gedanken.
]

#pagebreak()

= Zweites Kapitel

Auf der zweiten Seite wandert das kleine Motiv in der Fußzeile sichtbar weiter.
"##;

    for pkg_id in ["klassischer-buchdruck", "botanik", "lombarden"] {
        let mut cfg = preset.to_effective_config(&ExportOverrides {
            title: Some("Setzkasten-Test".to_string()),
            heading_font: Some("Libertinus Sans".to_string()),
            body_font: Some("Libertinus Serif".to_string()),
            two_sided: Some(true),
            setzkasten_paket: Some(pkg_id.to_string()),
            setzkasten_chapter_head: Some(true),
            setzkasten_framed_page_numbers: Some(true),
            setzkasten_mirror_corners: Some(true),
            setzkasten_footer_progress: Some(true),
            ..Default::default()
        });
        cfg.setzkasten.resolved =
            resolve_setzkasten_runtime(&resolver, None, &cfg.setzkasten, false).unwrap();
        assert!(cfg.setzkasten.resolved.is_some());

        let config_json = serde_json::to_string(&cfg).unwrap();
        let preview = compiler
            .render_staged_preview(&StagedPreviewRequest {
                template_path: template_path.clone(),
                source_root: Some(root.clone()),
                chapters: vec![("manuscript.typ".to_string(), body.to_string())],
                generated_assets: HashMap::new(),
                config_json,
                book_plan_json: None,
                cursor_ratio: Some(0.0),
            })
            .unwrap_or_else(|e| panic!("Setzkasten package '{pkg_id}' failed: {e}"));

        let fatal: Vec<_> = preview
            .warnings
            .iter()
            .filter(|w| !w.to_lowercase().contains("unknown font"))
            .collect();
        assert!(fatal.is_empty(), "Unexpected warnings for '{pkg_id}': {fatal:?}");
        assert!(preview.total_pages >= 2, "Expected >= 2 pages for '{pkg_id}'");
        assert!(preview.pages.iter().all(|p| p.svg.contains("<svg")));
    }

    let _ = fs::remove_dir_all(&root);
}
