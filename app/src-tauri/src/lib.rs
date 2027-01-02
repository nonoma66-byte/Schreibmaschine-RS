mod commands;
mod dictation_state;
mod paths;
mod protocol;
#[cfg(feature = "local-ai")]
mod text_core_state;

fn extract_openable_arg(args: &[String]) -> Option<String> {
    args.iter().skip(1).find_map(|raw| {
        let lower = raw.to_ascii_lowercase();
        if (lower.ends_with(".smproj") || lower.ends_with(".typ") || lower.ends_with(".cook") || lower.ends_with("projekt.toml"))
            && std::path::Path::new(raw).is_file()
        {
            Some(raw.clone())
        } else {
            None
        }
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    use tauri::{Emitter, Manager};

    let typst_compiler = sm_typst::EmbeddedTypstCompiler::new();
    typst_compiler.spawn_warmup();

    let startup_args: Vec<String> = std::env::args().collect();
    let initial_open = extract_openable_arg(&startup_args);

    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
            }
            if let Some(path) = extract_openable_arg(&args) {
                let _ = app.emit("sm://open-file", path);
            }
        }))
        .manage(paths::ActiveRootState::default())
        .manage(audio_core::AudioEngine::new())
        .manage(typst_compiler)
        .manage(commands::SplashState::default())
        .manage(commands::LektoratState::default())
        .manage(commands::StartupOpenPathState(std::sync::Mutex::new(initial_open)))
        .manage(dictation_state::SpeechCoordinator::new());

    #[cfg(feature = "local-ai")]
    let builder = builder.manage(text_core_state::TextCoreCoordinator::new());

    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if matches!(event, tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed) {
                    if let Some(sp) = window.app_handle().try_state::<dictation_state::SpeechCoordinator>() {
                        sp.unload_engine();
                    }
                    #[cfg(feature = "local-ai")]
                    if let Some(tc) = window.app_handle().try_state::<text_core_state::TextCoreCoordinator>() {
                        tc.unload_all();
                    }
                }
            }
        })
        .setup(|app| {
            // System-Fensterrahmen anwenden, falls benutzerdefinierte Titelleiste deaktiviert ist.
            if let Ok(data_dir) = paths::resolve_data_dir(app.handle()) {
                if let Ok(settings) = sm_core::load_settings(&data_dir.path) {
                    if !settings.ui.custom_titlebar {
                        use tauri::Manager;
                        if let Some(main_win) = app.handle().get_webview_window("main") {
                            let _ = main_win.set_decorations(true);
                        }
                    }
                }
            }
            // Sicherheits-Watchdog: zeigt das Hauptfenster nach spätestens 10 s auch bei Ladefehlern.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(10));
                use std::sync::atomic::Ordering;
                use tauri::Manager;
                if let Some(state) = handle.try_state::<commands::SplashState>() {
                    if !state.closed.swap(true, Ordering::SeqCst) {
                        commands::reveal_main_and_close_splash(&handle);
                    }
                }
            });
            Ok(())
        })
        .register_uri_scheme_protocol("sm-plugin", |ctx, request| {
            protocol::handle_plugin_protocol(ctx.app_handle(), request)
        })
        .register_uri_scheme_protocol("sm-asset", |ctx, request| {
            protocol::handle_asset_protocol(ctx.app_handle(), request)
        })
        .register_uri_scheme_protocol("sm-theme", |ctx, request| {
            protocol::handle_theme_protocol(ctx.app_handle(), request)
        })
        .invoke_handler(tauri::generate_handler![
            commands::open_file,
            commands::save_file,
            commands::open_project,
            commands::create_project,
            commands::add_chapter,
            commands::rename_chapter,
            commands::move_chapter,
            commands::remove_chapter,
            commands::add_book_block,
            commands::update_book_block,
            commands::move_book_block,
            commands::remove_book_block,
            commands::list_csl_styles,
            commands::bib_list,
            commands::bib_save_entry,
            commands::bib_save_raw,
            commands::bib_delete_entry,
            commands::bib_generate_key,
            commands::bib_preview_csl,
            commands::bib_scan_radar,
            commands::bib_fetch_source,
            commands::fetch_safe_html,
            commands::bib_import_clipboard,
            commands::bib_parse_manual_list,
            commands::bib_detect_manual_section,
            commands::bib_scan_footnote_matches,
            commands::taxo_list,
            commands::taxo_save_card,
            commands::taxo_save_raw,
            commands::taxo_delete_card,
            commands::taxo_init_profile,
            commands::taxo_import_external,
            commands::taxo_migrate_yaml,
            commands::taxo_scan_radar,
            commands::taxo_build_chapter_context,
            commands::get_editor_settings,
            commands::save_editor_settings,
            commands::record_recent_item,
            commands::list_notes,
            commands::read_note,
            commands::write_note,
            commands::rename_note,
            commands::delete_note,
            commands::set_active_root,
            commands::get_asset_base_url,
            commands::import_image,
            commands::import_csv,
            commands::read_csv_preview,
            commands::read_csv_full,
            commands::list_project_assets,
            commands::read_project_apparatus_cmd,
            commands::save_project_glossary_cmd,
            commands::save_project_register_terms_cmd,
            commands::list_project_data_files,
            commands::write_csv_full,
            commands::read_project_chapters,
            commands::list_presets,
            commands::list_themes,
            commands::load_theme_css,
            commands::list_plugins,
            commands::set_plugin_enabled,
            commands::read_plugin_config,
            commands::write_plugin_config,
            commands::get_data_dir_info,
            commands::audio_trigger_key,
            commands::audio_trigger_ui_click,
            commands::audio_set_config,
            commands::audio_list_profiles,
            commands::audio_list_ambience_presets,
            commands::get_ruler_buttons,
            commands::save_ruler_buttons,
            commands::save_project_settings,
            commands::list_resources,
            commands::download_resource,
            commands::remove_resource,
            commands::list_snapshots,
            commands::list_snapshot_files,
            commands::create_snapshot,
            commands::restore_snapshot,
            commands::export_project_zip,
            commands::import_project_zip,
            commands::search_project,
            commands::replace_in_project,
            commands::get_lektorat_settings,
            commands::save_lektorat_settings,
            commands::list_dictionaries,
            commands::spellcheck_document,
            commands::spellcheck_suggest,
            commands::get_vocabulary,
            commands::add_vocabulary_word,
            commands::remove_vocabulary_word,
            commands::lookup_synonyms,
            commands::read_style_marotten,
            commands::open_lookup_url,
            commands::open_dicts_folder,
            commands::analyze_commas,
            commands::analyze_quotes,
            commands::preview_project_quotes,
            commands::convert_project_quotes,
            commands::get_atmosphere_settings,
            commands::save_atmosphere_settings,
            commands::export_pdf,
            commands::export_pandoc,
            commands::detect_external_tools,
            commands::get_tools_settings,
            commands::save_tools_settings,
            commands::list_icc_profiles,
            commands::import_external_document,
            commands::analyze_import_text,
            commands::fix_import_text,
            commands::run_project_preflight_cmd,
            commands::create_print_package_cmd,
            commands::compute_diff_against_snapshot,
            commands::compute_diff_against_file,
            commands::apply_diff_marks,
            commands::list_letter_profiles,
            commands::save_letter_profile,
            commands::duplicate_letter_profile,
            commands::delete_letter_profile,
            commands::extract_word_letter_template,
            commands::list_word_letter_templates,
            commands::delete_word_letter_template,
            commands::render_letter_blindtext_preview,
            commands::list_project_recipes,
            commands::read_recipe_file,
            commands::save_recipe_file,
            commands::create_recipe_file,
            commands::parse_recipe_preview,
            commands::get_hardware_profile,
            commands::get_dictation_settings,
            commands::save_dictation_settings,
            commands::dictation_list_devices,
            commands::dictation_status,
            commands::dictation_start,
            commands::dictation_stop,
            commands::dictation_calibrate_noise,
            commands::dictation_unload_model,
            commands::dictation_transcribe_file,
            commands::dictation_cancel_file,
            commands::get_text_core_settings,
            commands::save_text_core_settings,
            commands::text_core_status,
            commands::text_core_unload,
            commands::text_core_cancel,
            commands::text_core_detect_languages,
            commands::text_core_check_commas,
            commands::text_core_check_confusables,
            commands::text_core_extract_entities,
            commands::text_core_extract_times,
            commands::text_core_build_taxo_draft,
            commands::text_core_note_echoes,
            commands::text_core_find_duplicates,
            commands::text_core_consistency_check,
            commands::text_core_list_byom_models,
            commands::text_core_open_llm_folder,
            commands::text_core_run_workshop_task,
            commands::ghostwriter_suggest,
            commands::get_ghostwriter_settings,
            commands::save_ghostwriter_settings,
            commands::load_search_store_cmd,
            commands::save_search_store_cmd,
            commands::push_search_history_cmd,
            commands::save_user_theme_cmd,
            commands::export_theme_bundle_cmd,
            commands::import_theme_bundle_cmd,
            commands::read_standalone_recipe_cmd,
            commands::save_standalone_recipe_cmd,
            commands::parse_standalone_recipe_cmd,
            commands::export_single_recipe_pdf_cmd,
            commands::extract_office_tables_cmd,
            commands::render_recipe_as_prosa_cmd,
            commands::list_setzkasten_packages_cmd,
            commands::list_available_fonts_cmd,
            commands::vectorize_preview,
            commands::vectorize_save,
            commands::get_handbook_markdown,
            commands::get_app_about_info,
            commands::open_data_dir_folder,
            commands::get_startup_open_path,
            commands::render_preview_svgs,
            commands::open_exported_pdf,
            commands::render_math_svg,
            commands::get_theme_base_url,
            commands::get_ui_settings,
            commands::save_ui_settings,
            commands::get_theme_schedule_settings,
            commands::save_theme_schedule_settings,
            commands::set_window_decorations,
            commands::get_lock_key_states,
            commands::get_splash_info,
            commands::show_splashscreen,
            commands::set_splash_status,
            commands::close_splashscreen,
        ])
        .run(tauri::generate_context!())
        .expect("Fehler beim Starten von Schreibmaschine RS");
}
