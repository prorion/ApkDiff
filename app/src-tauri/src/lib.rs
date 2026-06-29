use apkdiff_core::decompile::{DecompileOptions, DecompilePlan, DecompileResult};
use apkdiff_core::folder_compare::{CompareOptions, CompareResult};

#[tauri::command]
fn environment_info() -> apkdiff_core::EnvironmentInfo {
    apkdiff_core::environment_info()
}

#[tauri::command]
fn decompile_plan(options: DecompileOptions) -> Result<DecompilePlan, String> {
    apkdiff_core::decompile::plan_decompile(&options).map_err(|error| error.to_string())
}

#[tauri::command]
fn run_decompile(options: DecompileOptions) -> Result<DecompileResult, String> {
    apkdiff_core::decompile::run_decompile(&options).map_err(|error| error.to_string())
}

#[tauri::command]
fn compare_folders(options: CompareOptions) -> Result<CompareResult, String> {
    apkdiff_core::folder_compare::compare_folders(&options).map_err(|error| error.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            environment_info,
            decompile_plan,
            run_decompile,
            compare_folders
        ])
        .run(tauri::generate_context!())
        .expect("failed to run ApkDiff application");
}
