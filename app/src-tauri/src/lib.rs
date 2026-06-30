use std::path::PathBuf;

use apkdiff_core::cache::{CacheStatus, DecompileCacheKey};
use apkdiff_core::decompile::{DecompileOptions, DecompilePlan, DecompileResult};
use apkdiff_core::folder_compare::{CompareOptions, CompareResult};
use apkdiff_core::line_diff::{LineDiffOptions, LineDiffResult};
use apkdiff_core::smali_diff::{SmaliCompareOptions, SmaliCompareResult};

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

#[tauri::command]
fn compare_smali_files(options: SmaliCompareOptions) -> SmaliCompareResult {
    apkdiff_core::smali_diff::compare_smali_files(&options)
}

#[tauri::command]
fn compare_line_ranges(options: LineDiffOptions) -> Result<LineDiffResult, String> {
    apkdiff_core::line_diff::compare_line_ranges(&options).map_err(|error| error.to_string())
}

#[tauri::command]
fn cache_status(root: Option<PathBuf>) -> Result<CacheStatus, String> {
    apkdiff_core::cache::cache_status(root).map_err(|error| error.to_string())
}

#[tauri::command]
fn cleanup_cache(root: Option<PathBuf>) -> Result<CacheStatus, String> {
    apkdiff_core::cache::cleanup_cache(root).map_err(|error| error.to_string())
}

#[tauri::command]
fn decompile_cache_key(apk_path: PathBuf) -> Result<DecompileCacheKey, String> {
    apkdiff_core::cache::decompile_cache_key(&apk_path).map_err(|error| error.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            environment_info,
            decompile_plan,
            run_decompile,
            compare_folders,
            compare_smali_files,
            compare_line_ranges,
            cache_status,
            cleanup_cache,
            decompile_cache_key
        ])
        .run(tauri::generate_context!())
        .expect("failed to run ApkDiff application");
}
