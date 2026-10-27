mod spike;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            spike::cache_input,        // SPIKE: Step 2
            spike::save_output,        // SPIKE: Step 3
            spike::inspect_backup_cmd  // SPIKE: Step 5
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
