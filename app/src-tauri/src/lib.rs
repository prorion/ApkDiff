use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Read;
use std::path::PathBuf;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

use apkdiff_core::cache::{CacheStatus, DecompileCacheKey};
use apkdiff_core::decompile::{DecompileOptions, DecompilePlan, DecompileResult};
use apkdiff_core::folder_compare::{CompareOptions, CompareResult};
use apkdiff_core::line_diff::{LineDiffOptions, LineDiffResult};
use apkdiff_core::smali_diff::{SmaliCompareOptions, SmaliCompareResult};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

const RAW_VIEW_MAX_BYTES: usize = 10 * 1024 * 1024;
const RAW_VIEW_SAMPLE_BYTES: usize = 8192;

#[derive(Default)]
struct WorkflowRegistry {
    cancellations: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

#[derive(Debug, Clone, Serialize)]
struct WorkflowProgress {
    workflow_id: String,
    phase: String,
    message: String,
    current: Option<usize>,
    total: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
struct RawTextFile {
    path: PathBuf,
    text: String,
    bytes: usize,
    truncated: bool,
}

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
async fn run_decompile_progress(
    app: AppHandle,
    state: State<'_, WorkflowRegistry>,
    workflow_id: String,
    options: DecompileOptions,
) -> Result<DecompileResult, String> {
    let cancellation = workflow_cancellation(&state, &workflow_id);
    emit_progress(
        &app,
        &workflow_id,
        "decompile",
        "디컴파일 준비 중",
        None,
        None,
    );
    if cancellation.load(Ordering::SeqCst) {
        emit_progress(&app, &workflow_id, "cancelled", "작업 취소됨", None, None);
        return Err("작업이 취소되었습니다.".to_string());
    }

    let run_options = options.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        apkdiff_core::decompile::run_decompile(&run_options)
    })
    .await
    .map_err(|error| format!("디컴파일 작업 join 실패: {error}"))?
    .map_err(|error| error.to_string());

    if cancellation.load(Ordering::SeqCst) {
        emit_progress(&app, &workflow_id, "cancelled", "작업 취소됨", None, None);
        return Err("작업이 취소되었습니다.".to_string());
    }

    match &result {
        Ok(value) if value.success => {
            emit_progress(&app, &workflow_id, "decompile", "디컴파일 완료", None, None)
        }
        Ok(_) => emit_progress(&app, &workflow_id, "error", "디컴파일 실패", None, None),
        Err(message) => emit_progress(&app, &workflow_id, "error", message, None, None),
    }

    result
}

#[tauri::command]
async fn compare_folders_progress(
    app: AppHandle,
    state: State<'_, WorkflowRegistry>,
    workflow_id: String,
    options: CompareOptions,
) -> Result<CompareResult, String> {
    let cancellation = workflow_cancellation(&state, &workflow_id);
    emit_progress(
        &app,
        &workflow_id,
        "compare",
        "파일 manifest와 hash 비교 중",
        None,
        None,
    );
    if cancellation.load(Ordering::SeqCst) {
        emit_progress(&app, &workflow_id, "cancelled", "작업 취소됨", None, None);
        return Err("작업이 취소되었습니다.".to_string());
    }

    let compare_options = options.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        apkdiff_core::folder_compare::compare_folders(&compare_options)
    })
    .await
    .map_err(|error| format!("비교 작업 join 실패: {error}"))?
    .map_err(|error| error.to_string());

    if cancellation.load(Ordering::SeqCst) {
        emit_progress(&app, &workflow_id, "cancelled", "작업 취소됨", None, None);
        return Err("작업이 취소되었습니다.".to_string());
    }

    match &result {
        Ok(value) => emit_progress(
            &app,
            &workflow_id,
            "compare",
            &format!("비교 완료: 결과 {}개", value.summary.total_results),
            Some(value.summary.total_results),
            Some(value.summary.total_results),
        ),
        Err(message) => emit_progress(&app, &workflow_id, "error", message, None, None),
    }

    result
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
async fn read_text_file(path: PathBuf) -> Result<RawTextFile, String> {
    tauri::async_runtime::spawn_blocking(move || read_text_file_blocking(path))
        .await
        .map_err(|error| format!("파일 읽기 작업 join 실패: {error}"))?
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

#[tauri::command]
fn cancel_workflow(state: State<'_, WorkflowRegistry>, workflow_id: String) -> Result<(), String> {
    let cancellation = workflow_cancellation(&state, &workflow_id);
    cancellation.store(true, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
fn finish_workflow(state: State<'_, WorkflowRegistry>, workflow_id: String) -> Result<(), String> {
    state
        .cancellations
        .lock()
        .map_err(|_| "workflow registry lock 실패".to_string())?
        .remove(&workflow_id);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(WorkflowRegistry::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            environment_info,
            decompile_plan,
            run_decompile,
            compare_folders,
            run_decompile_progress,
            compare_folders_progress,
            compare_smali_files,
            compare_line_ranges,
            read_text_file,
            cache_status,
            cleanup_cache,
            decompile_cache_key,
            cancel_workflow,
            finish_workflow
        ])
        .run(tauri::generate_context!())
        .expect("failed to run ApkDiff application");
}

fn workflow_cancellation(
    state: &State<'_, WorkflowRegistry>,
    workflow_id: &str,
) -> Arc<AtomicBool> {
    let mut cancellations = state
        .cancellations
        .lock()
        .expect("workflow registry lock poisoned");
    cancellations
        .entry(workflow_id.to_string())
        .or_insert_with(|| Arc::new(AtomicBool::new(false)))
        .clone()
}

fn emit_progress(
    app: &AppHandle,
    workflow_id: &str,
    phase: &str,
    message: &str,
    current: Option<usize>,
    total: Option<usize>,
) {
    let _ = app.emit(
        "workflow_progress",
        WorkflowProgress {
            workflow_id: workflow_id.to_string(),
            phase: phase.to_string(),
            message: message.to_string(),
            current,
            total,
        },
    );
}

fn read_text_file_blocking(path: PathBuf) -> Result<RawTextFile, String> {
    let metadata = fs::metadata(&path)
        .map_err(|error| format!("파일 metadata 읽기 실패: {}: {error}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("파일이 아닙니다: {}", path.display()));
    }
    if is_known_binary_extension(path.extension()) {
        return Err(format!(
            "binary 파일은 raw diff 보기에서 제외합니다: {}",
            path.display()
        ));
    }

    let mut file = File::open(&path)
        .map_err(|error| format!("파일 열기 실패: {}: {error}", path.display()))?;
    let mut sample = vec![0_u8; RAW_VIEW_SAMPLE_BYTES.min(metadata.len() as usize)];
    let sample_len = file
        .read(&mut sample)
        .map_err(|error| format!("파일 sample 읽기 실패: {}: {error}", path.display()))?;
    sample.truncate(sample_len);
    if looks_binary(&sample) {
        return Err(format!(
            "binary 파일은 raw diff 보기에서 제외합니다: {}",
            path.display()
        ));
    }

    let mut file = File::open(&path)
        .map_err(|error| format!("파일 열기 실패: {}: {error}", path.display()))?;
    let read_limit = RAW_VIEW_MAX_BYTES.saturating_add(1);
    let mut bytes = Vec::with_capacity(RAW_VIEW_MAX_BYTES.min(metadata.len() as usize));
    file.by_ref()
        .take(read_limit as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("파일 읽기 실패: {}: {error}", path.display()))?;
    let truncated =
        bytes.len() > RAW_VIEW_MAX_BYTES || metadata.len() as usize > RAW_VIEW_MAX_BYTES;
    if bytes.len() > RAW_VIEW_MAX_BYTES {
        bytes.truncate(RAW_VIEW_MAX_BYTES);
    }

    Ok(RawTextFile {
        path,
        text: String::from_utf8_lossy(&bytes).to_string(),
        bytes: metadata.len() as usize,
        truncated,
    })
}

fn is_known_binary_extension(extension: Option<&OsStr>) -> bool {
    let Some(extension) = extension.and_then(OsStr::to_str) else {
        return false;
    };
    matches!(
        extension.to_ascii_lowercase().as_str(),
        "apk"
            | "apks"
            | "aab"
            | "arsc"
            | "bin"
            | "class"
            | "dat"
            | "dex"
            | "dll"
            | "dylib"
            | "exe"
            | "gif"
            | "ico"
            | "jar"
            | "jpg"
            | "jpeg"
            | "keystore"
            | "mp3"
            | "mp4"
            | "ogg"
            | "pdf"
            | "png"
            | "so"
            | "ttf"
            | "webp"
            | "zip"
    )
}

fn looks_binary(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }
    if bytes.contains(&0) {
        return true;
    }
    std::str::from_utf8(bytes).is_err()
}
