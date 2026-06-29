#[tauri::command]
fn environment_info() -> apkdiff_core::EnvironmentInfo {
    apkdiff_core::environment_info()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![environment_info])
        .run(tauri::generate_context!())
        .expect("failed to run ApkDiff application");
}
