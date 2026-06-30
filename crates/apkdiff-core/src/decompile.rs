use std::fs;
use std::fs::File;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use crate::{TOOL_DIR_NAME, workspace_root};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DecompileMode {
    Full,
    FastSmali,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DecompileTool {
    Apktool,
    Apkeditor,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DecompileOptions {
    pub input_apk: PathBuf,
    pub output_dir: PathBuf,
    pub mode: DecompileMode,
    pub tool: DecompileTool,
    pub include_resources: bool,
    pub include_assets: bool,
    pub include_debug_info: bool,
    pub jobs: Option<usize>,
    pub force: bool,
}

impl Default for DecompileOptions {
    fn default() -> Self {
        Self {
            input_apk: PathBuf::new(),
            output_dir: PathBuf::new(),
            mode: DecompileMode::Full,
            tool: DecompileTool::Apktool,
            include_resources: true,
            include_assets: true,
            include_debug_info: true,
            jobs: None,
            force: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DecompilePlan {
    pub mode: DecompileMode,
    pub tool: EffectiveDecompileTool,
    pub input_apk: PathBuf,
    pub output_dir: PathBuf,
    pub commands: Vec<CommandSpec>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EffectiveDecompileTool {
    Apktool,
    Apkeditor,
    Baksmali,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommandSpec {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DecompileResult {
    pub success: bool,
    pub mode: DecompileMode,
    pub tool: EffectiveDecompileTool,
    pub input_apk: PathBuf,
    pub output_dir: PathBuf,
    pub commands: Vec<CommandExecution>,
    pub logs: Vec<DecompileLog>,
    pub duration_ms: u128,
    pub failure_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommandExecution {
    pub spec: CommandSpec,
    pub exit_code: Option<i32>,
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u128,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DecompileLog {
    pub level: LogLevel,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DecompileEvent {
    pub kind: DecompileEventKind,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DecompileEventKind {
    Started,
    CommandStarted,
    CommandFinished,
    Finished,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct DecompileCacheMarker {
    key: String,
    mode: DecompileMode,
    tool: EffectiveDecompileTool,
    include_resources: bool,
    include_assets: bool,
    include_debug_info: bool,
}

pub fn plan_decompile(options: &DecompileOptions) -> Result<DecompilePlan> {
    validate_common_options(options)?;

    let workspace = workspace_root();
    let tool_dir = workspace.join(TOOL_DIR_NAME);
    let input_apk = dunce::canonicalize(&options.input_apk)
        .with_context(|| format!("입력 APK 경로 정규화 실패: {}", options.input_apk.display()))?;
    let output_dir = normalize_output_dir(&options.output_dir)?;
    let cwd = workspace;

    match options.mode {
        DecompileMode::Full => match options.tool {
            DecompileTool::Apktool => {
                let apktool = require_tool(&tool_dir, "apktool.jar")?;
                let mut args = vec![
                    "-jar".to_string(),
                    path_arg(&apktool),
                    "d".to_string(),
                    path_arg(&input_apk),
                    "--output".to_string(),
                    path_arg(&output_dir),
                ];

                if options.force {
                    args.push("--force".to_string());
                }
                if let Some(jobs) = options.jobs {
                    args.extend(["--jobs".to_string(), jobs.to_string()]);
                }
                if !options.include_resources {
                    args.push("--no-res".to_string());
                }
                if !options.include_assets {
                    args.push("--no-assets".to_string());
                }
                if !options.include_debug_info {
                    args.push("--no-debug-info".to_string());
                }

                Ok(DecompilePlan {
                    mode: options.mode.clone(),
                    tool: EffectiveDecompileTool::Apktool,
                    input_apk,
                    output_dir,
                    commands: vec![CommandSpec {
                        program: "java".to_string(),
                        args,
                        cwd,
                    }],
                    warnings: Vec::new(),
                })
            }
            DecompileTool::Apkeditor => {
                let apkeditor = require_tool(&tool_dir, "apkeditor_148.jar")?;
                let mut args = vec![
                    "-jar".to_string(),
                    path_arg(&apkeditor),
                    "d".to_string(),
                    "-i".to_string(),
                    path_arg(&input_apk),
                    "-o".to_string(),
                    path_arg(&output_dir),
                ];

                if options.force {
                    args.push("-f".to_string());
                }
                if !options.include_debug_info {
                    args.push("-no-dex-debug".to_string());
                }

                let mut warnings = Vec::new();
                if !options.include_resources {
                    warnings.push(
                        "apkeditor full mode는 resource 제외 옵션을 직접 매핑하지 않습니다."
                            .to_string(),
                    );
                }
                if !options.include_assets {
                    warnings.push(
                        "apkeditor full mode는 assets 제외 옵션을 직접 매핑하지 않습니다."
                            .to_string(),
                    );
                }
                if options.jobs.is_some() {
                    warnings.push(
                        "apkeditor wrapper는 현재 jobs 옵션을 직접 매핑하지 않습니다.".to_string(),
                    );
                }

                Ok(DecompilePlan {
                    mode: options.mode.clone(),
                    tool: EffectiveDecompileTool::Apkeditor,
                    input_apk,
                    output_dir,
                    commands: vec![CommandSpec {
                        program: "java".to_string(),
                        args,
                        cwd,
                    }],
                    warnings,
                })
            }
        },
        DecompileMode::FastSmali => {
            let baksmali = require_tool(&tool_dir, "baksmali.jar")?;
            let dex_entries = dex_entries(&input_apk)?;
            if dex_entries.is_empty() {
                bail!("APK 내부에서 classes*.dex 파일을 찾지 못했습니다.");
            }

            let commands = dex_entries
                .iter()
                .map(|entry| {
                    let mut args = vec![
                        "-jar".to_string(),
                        path_arg(&baksmali),
                        "disassemble".to_string(),
                    ];

                    if let Some(jobs) = options.jobs {
                        args.extend(["--jobs".to_string(), jobs.to_string()]);
                    }
                    if !options.include_debug_info {
                        args.push("--debug-info=false".to_string());
                    }

                    args.extend([
                        format!("{}/{}", input_apk.display(), entry),
                        "-o".to_string(),
                        path_arg(&output_dir.join(smali_output_dir_name(entry))),
                    ]);

                    CommandSpec {
                        program: "java".to_string(),
                        args,
                        cwd: cwd.clone(),
                    }
                })
                .collect();

            let mut warnings = Vec::new();
            if options.include_resources {
                warnings
                    .push("fast_smali mode는 resources와 assets를 항상 건너뜁니다.".to_string());
            }

            Ok(DecompilePlan {
                mode: options.mode.clone(),
                tool: EffectiveDecompileTool::Baksmali,
                input_apk,
                output_dir,
                commands,
                warnings,
            })
        }
    }
}

pub fn run_decompile(options: &DecompileOptions) -> Result<DecompileResult> {
    let started = Instant::now();
    let plan = plan_decompile(options)?;

    if let Some(result) = decompile_cache_hit(options, &plan, started.elapsed().as_millis())? {
        return Ok(result);
    }

    prepare_output_dir(&plan.output_dir, options.force)?;

    let mut logs = plan
        .warnings
        .iter()
        .map(|message| DecompileLog {
            level: LogLevel::Warning,
            message: message.clone(),
        })
        .collect::<Vec<_>>();

    logs.push(DecompileLog {
        level: LogLevel::Info,
        message: format!("디컴파일 시작: {}", plan.input_apk.display()),
    });

    let mut executions = Vec::new();
    let mut failure_hint = None;

    for command in &plan.commands {
        logs.push(DecompileLog {
            level: LogLevel::Info,
            message: format!("명령 실행: {}", command_line(command)),
        });

        let execution = run_command(command)?;
        let command_failed = !execution.success;
        if command_failed {
            failure_hint = Some(failure_hint_for(&execution));
            logs.push(DecompileLog {
                level: LogLevel::Error,
                message: format!("디컴파일 명령 실패: exit_code={:?}", execution.exit_code),
            });
        }

        executions.push(execution);

        if command_failed {
            break;
        }
    }

    let success = executions.iter().all(|execution| execution.success);
    logs.push(DecompileLog {
        level: if success {
            LogLevel::Info
        } else {
            LogLevel::Error
        },
        message: if success {
            "디컴파일 완료".to_string()
        } else {
            "디컴파일 실패".to_string()
        },
    });

    if success {
        write_decompile_cache_marker(options, &plan)?;
    }

    Ok(DecompileResult {
        success,
        mode: plan.mode,
        tool: plan.tool,
        input_apk: plan.input_apk,
        output_dir: plan.output_dir,
        commands: executions,
        logs,
        duration_ms: started.elapsed().as_millis(),
        failure_hint,
    })
}

fn decompile_cache_hit(
    options: &DecompileOptions,
    plan: &DecompilePlan,
    duration_ms: u128,
) -> Result<Option<DecompileResult>> {
    if options.force || !plan.output_dir.is_dir() {
        return Ok(None);
    }

    let marker_path = decompile_cache_marker_path(&plan.output_dir);
    let Ok(bytes) = fs::read(&marker_path) else {
        return Ok(None);
    };
    let Ok(marker) = serde_json::from_slice::<DecompileCacheMarker>(&bytes) else {
        return Ok(None);
    };

    if marker == decompile_cache_marker(options, plan)? {
        return Ok(Some(DecompileResult {
            success: true,
            mode: plan.mode.clone(),
            tool: plan.tool.clone(),
            input_apk: plan.input_apk.clone(),
            output_dir: plan.output_dir.clone(),
            commands: Vec::new(),
            logs: vec![DecompileLog {
                level: LogLevel::Info,
                message: "디컴파일 cache hit".to_string(),
            }],
            duration_ms,
            failure_hint: None,
        }));
    }

    Ok(None)
}

fn write_decompile_cache_marker(options: &DecompileOptions, plan: &DecompilePlan) -> Result<()> {
    let marker = decompile_cache_marker(options, plan)?;
    let marker_path = decompile_cache_marker_path(&plan.output_dir);
    fs::write(&marker_path, serde_json::to_vec_pretty(&marker)?).with_context(|| {
        format!(
            "decompile cache marker 쓰기 실패: {}",
            marker_path.display()
        )
    })?;
    Ok(())
}

fn decompile_cache_marker(
    options: &DecompileOptions,
    plan: &DecompilePlan,
) -> Result<DecompileCacheMarker> {
    let key = crate::cache::decompile_cache_key(&plan.input_apk)?.key;
    Ok(DecompileCacheMarker {
        key,
        mode: plan.mode.clone(),
        tool: plan.tool.clone(),
        include_resources: options.include_resources,
        include_assets: options.include_assets,
        include_debug_info: options.include_debug_info,
    })
}

fn decompile_cache_marker_path(output_dir: &Path) -> PathBuf {
    output_dir.join(".apkdiff-decompile-cache.json")
}

pub fn command_line(command: &CommandSpec) -> String {
    std::iter::once(command.program.as_str())
        .chain(command.args.iter().map(String::as_str))
        .map(shell_display)
        .collect::<Vec<_>>()
        .join(" ")
}

fn validate_common_options(options: &DecompileOptions) -> Result<()> {
    if options.input_apk.as_os_str().is_empty() {
        bail!("input_apk가 비어 있습니다.");
    }
    if options.output_dir.as_os_str().is_empty() {
        bail!("output_dir가 비어 있습니다.");
    }
    if !options.input_apk.is_file() {
        bail!(
            "입력 APK를 찾을 수 없습니다: {}",
            options.input_apk.display()
        );
    }
    if let Some(0) = options.jobs {
        bail!("jobs는 1 이상이어야 합니다.");
    }
    Ok(())
}

fn require_tool(tool_dir: &Path, file_name: &str) -> Result<PathBuf> {
    let path = tool_dir.join(file_name);
    if path.is_file() {
        Ok(path)
    } else {
        Err(anyhow!("필수 도구를 찾을 수 없습니다: {}", path.display()))
    }
}

fn normalize_output_dir(output_dir: &Path) -> Result<PathBuf> {
    let absolute = if output_dir.is_absolute() {
        output_dir.to_path_buf()
    } else {
        std::env::current_dir()
            .context("현재 작업 디렉터리를 확인하지 못했습니다.")?
            .join(output_dir)
    };

    Ok(normalize_lexically(&absolute))
}

fn normalize_lexically(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

fn prepare_output_dir(output_dir: &Path, force: bool) -> Result<()> {
    if output_dir.exists() {
        if !force {
            bail!(
                "output directory가 이미 존재합니다. force 옵션을 사용하거나 다른 경로를 선택하세요: {}",
                output_dir.display()
            );
        }
        ensure_safe_remove_target(output_dir)?;
        fs::remove_dir_all(output_dir).with_context(|| {
            format!("기존 output directory 삭제 실패: {}", output_dir.display())
        })?;
    }

    fs::create_dir_all(output_dir)
        .with_context(|| format!("output directory 생성 실패: {}", output_dir.display()))?;
    Ok(())
}

fn ensure_safe_remove_target(path: &Path) -> Result<()> {
    let canonical = path
        .canonicalize()
        .with_context(|| format!("삭제 대상 경로 확인 실패: {}", path.display()))?;
    let workspace = workspace_root()
        .canonicalize()
        .unwrap_or_else(|_| workspace_root());
    let tool_dir = workspace.join(TOOL_DIR_NAME);

    if canonical == workspace || canonical == tool_dir {
        bail!(
            "안전하지 않은 output directory 삭제를 거부했습니다: {}",
            canonical.display()
        );
    }
    if canonical.parent().is_none() || canonical.file_name().is_none() {
        bail!(
            "안전하지 않은 output directory 삭제를 거부했습니다: {}",
            canonical.display()
        );
    }

    Ok(())
}

fn run_command(spec: &CommandSpec) -> Result<CommandExecution> {
    let started = Instant::now();
    let output = Command::new(&spec.program)
        .args(&spec.args)
        .current_dir(&spec.cwd)
        .output()
        .with_context(|| format!("명령 실행 실패: {}", command_line(spec)))?;

    Ok(CommandExecution {
        spec: spec.clone(),
        exit_code: output.status.code(),
        success: output.status.success(),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        duration_ms: started.elapsed().as_millis(),
    })
}

fn dex_entries(apk_path: &Path) -> Result<Vec<String>> {
    let file = File::open(apk_path)
        .with_context(|| format!("APK 파일 열기 실패: {}", apk_path.display()))?;
    let mut archive = ZipArchive::new(file)
        .with_context(|| format!("APK zip 구조 읽기 실패: {}", apk_path.display()))?;

    let mut entries = Vec::new();
    for index in 0..archive.len() {
        let file = archive
            .by_index(index)
            .with_context(|| format!("APK zip entry 읽기 실패: index={index}"))?;
        let name = file
            .name()
            .with_context(|| format!("APK zip entry 이름 읽기 실패: index={index}"))?;
        if is_classes_dex(&name) {
            entries.push(name.to_string());
        }
    }

    entries.sort_by_key(|entry| dex_entry_order(entry));
    Ok(entries)
}

fn is_classes_dex(name: &str) -> bool {
    if name == "classes.dex" {
        return true;
    }

    name.strip_prefix("classes")
        .and_then(|suffix| suffix.strip_suffix(".dex"))
        .is_some_and(|number| !number.is_empty() && number.chars().all(|ch| ch.is_ascii_digit()))
}

fn dex_entry_order(entry: &str) -> usize {
    if entry == "classes.dex" {
        return 1;
    }

    entry
        .strip_prefix("classes")
        .and_then(|suffix| suffix.strip_suffix(".dex"))
        .and_then(|number| number.parse::<usize>().ok())
        .unwrap_or(usize::MAX)
}

fn smali_output_dir_name(dex_entry: &str) -> String {
    if dex_entry == "classes.dex" {
        "smali".to_string()
    } else {
        let number = dex_entry
            .strip_prefix("classes")
            .and_then(|suffix| suffix.strip_suffix(".dex"))
            .unwrap_or("unknown");
        format!("smali_classes{number}")
    }
}

fn failure_hint_for(execution: &CommandExecution) -> String {
    let combined = format!("{}\n{}", execution.stdout, execution.stderr);

    if combined.contains("OutOfMemoryError") {
        return "Java heap을 늘리거나 apkeditor -load-dex 조정을 검토하세요.".to_string();
    }
    if combined.contains("Invalid resource") || combined.contains("resources.arsc") {
        return "resource 디코딩 문제일 수 있습니다. apktool --no-res 또는 smali-only fast mode를 검토하세요."
            .to_string();
    }
    if combined.contains("Unable to access jarfile") {
        return "`smali_tools/` 아래 tool jar 경로를 확인하세요.".to_string();
    }
    if execution.exit_code.is_none() {
        return "프로세스가 signal 또는 외부 요인으로 종료되었습니다.".to_string();
    }

    "tool log의 stderr/stdout을 확인하세요.".to_string()
}

fn path_arg(path: &Path) -> String {
    path.display().to_string()
}

fn shell_display(value: &str) -> String {
    if value.contains(' ') {
        format!("\"{value}\"")
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_options() -> DecompileOptions {
        DecompileOptions {
            input_apk: workspace_root().join("Cargo.toml"),
            output_dir: workspace_root().join(".apkdiff/test-output"),
            mode: DecompileMode::Full,
            tool: DecompileTool::Apktool,
            include_resources: true,
            include_assets: true,
            include_debug_info: true,
            jobs: Some(4),
            force: true,
        }
    }

    #[test]
    fn classes_dex_names_are_detected() {
        assert!(is_classes_dex("classes.dex"));
        assert!(is_classes_dex("classes2.dex"));
        assert!(is_classes_dex("classes12.dex"));
        assert!(!is_classes_dex("classes.dex.bak"));
        assert!(!is_classes_dex("other/classes.dex"));
    }

    #[test]
    fn smali_output_dir_matches_dex_entry() {
        assert_eq!(smali_output_dir_name("classes.dex"), "smali");
        assert_eq!(smali_output_dir_name("classes2.dex"), "smali_classes2");
    }

    #[test]
    fn empty_jobs_are_rejected() {
        let mut options = base_options();
        options.jobs = Some(0);

        let error = validate_common_options(&options).unwrap_err().to_string();

        assert!(error.contains("jobs"));
    }
}
