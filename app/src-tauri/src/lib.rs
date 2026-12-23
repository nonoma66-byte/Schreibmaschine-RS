mod commands;
mod paths;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::open_file,
            commands::save_file,
            commands::open_project,
            commands::list_presets,
            commands::export_pdf,
        ])
        .run(tauri::generate_context!())
        .expect("Fehler beim Starten von Schreibmaschine RS");
}
