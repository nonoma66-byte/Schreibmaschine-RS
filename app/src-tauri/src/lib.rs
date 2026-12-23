mod commands;
mod paths;
mod protocol;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(paths::ActiveRootState::default())
        .manage(audio_core::AudioEngine::new())
        .plugin(tauri_plugin_dialog::init())
        .register_uri_scheme_protocol("sm-plugin", |ctx, request| {
            protocol::handle_plugin_protocol(ctx.app_handle(), request)
        })
        .register_uri_scheme_protocol("sm-asset", |ctx, request| {
            protocol::handle_asset_protocol(ctx.app_handle(), request)
        })
        .invoke_handler(tauri::generate_handler![
            commands::open_file,
            commands::save_file,
            commands::open_project,
            commands::set_active_root,
            commands::get_asset_base_url,
            commands::import_image,
            commands::import_csv,
            commands::read_csv_preview,
            commands::read_csv_full,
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
            commands::audio_set_config,
            commands::audio_list_profiles,
            commands::audio_list_ambience_presets,
            commands::get_atmosphere_settings,
            commands::save_atmosphere_settings,
            commands::export_pdf,
        ])
        .run(tauri::generate_context!())
        .expect("Fehler beim Starten von Schreibmaschine RS");
}
