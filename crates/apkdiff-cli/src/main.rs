use std::path::PathBuf;
use std::time::Instant;

use anyhow::Result;
use apkdiff_core::cache::CacheOptions;
use apkdiff_core::decompile::{DecompileMode, DecompileOptions, DecompileTool};
use apkdiff_core::folder_compare::{CompareOptions, HashMode, ScanOptions};
use apkdiff_core::line_diff::{LineDiffOptions, LineSelection};
use apkdiff_core::smali_diff::SmaliCompareOptions;
use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;

#[derive(Debug, Parser)]
#[command(name = "apkdiff")]
#[command(about = "APK 디컴파일 결과를 빠르게 비교하는 도구")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// 로컬 실행 환경과 smali_tools 감지 결과를 출력한다.
    Env,
    /// APK를 디컴파일한다.
    Decompile {
        /// 입력 APK 경로
        #[arg(long)]
        input: PathBuf,
        /// 출력 디렉터리
        #[arg(long)]
        output: PathBuf,
        /// 디컴파일 모드
        #[arg(long, value_enum, default_value_t = CliDecompileMode::Full)]
        mode: CliDecompileMode,
        /// 전체 디컴파일 도구
        #[arg(long, value_enum, default_value_t = CliDecompileTool::Apktool)]
        tool: CliDecompileTool,
        /// 기존 출력 디렉터리를 덮어쓴다.
        #[arg(long)]
        force: bool,
        /// resource 디코딩을 생략한다.
        #[arg(long)]
        no_resources: bool,
        /// assets 디코딩을 생략한다.
        #[arg(long)]
        no_assets: bool,
        /// debug info 출력을 생략한다.
        #[arg(long)]
        no_debug_info: bool,
        /// tool 작업 thread/job 수
        #[arg(long)]
        jobs: Option<usize>,
        /// 명령을 실행하지 않고 계획만 출력한다.
        #[arg(long)]
        dry_run: bool,
    },
    /// 두 폴더를 빠르게 비교한다.
    Compare {
        /// 왼쪽 비교 root
        #[arg(long)]
        left: PathBuf,
        /// 오른쪽 비교 root
        #[arg(long)]
        right: PathBuf,
        /// file hash 계산 정책
        #[arg(long, value_enum, default_value_t = CliHashMode::ChangedCandidates)]
        hash_mode: CliHashMode,
        /// hidden file을 제외한다.
        #[arg(long)]
        exclude_hidden: bool,
        /// symlink를 따라간다.
        #[arg(long)]
        follow_symlinks: bool,
        /// unchanged 결과도 results에 포함한다.
        #[arg(long)]
        include_unchanged: bool,
        /// summary만 출력한다.
        #[arg(long)]
        summary_only: bool,
        /// manifest/fingerprint cache를 사용한다.
        #[arg(long)]
        use_cache: bool,
        /// cache root directory
        #[arg(long)]
        cache_root: Option<PathBuf>,
    },
    /// 두 smali 파일을 method 단위로 비교한다.
    SmaliDiff {
        /// 왼쪽 smali 파일
        #[arg(long)]
        left: PathBuf,
        /// 오른쪽 smali 파일
        #[arg(long)]
        right: PathBuf,
        /// debug info line을 비교에서 제외한다.
        #[arg(long)]
        ignore_debug_info: bool,
    },
    /// 두 파일의 line range를 side-by-side row로 비교한다.
    LineDiff {
        /// 왼쪽 파일
        #[arg(long)]
        left: PathBuf,
        /// 오른쪽 파일
        #[arg(long)]
        right: PathBuf,
        /// 왼쪽 line range. 예: 10-30
        #[arg(long)]
        left_range: Option<String>,
        /// 오른쪽 line range. 예: 10-30
        #[arg(long)]
        right_range: Option<String>,
    },
    /// cache 상태를 출력한다.
    CacheStatus {
        /// cache root directory
        #[arg(long)]
        cache_root: Option<PathBuf>,
    },
    /// cache directory를 정리한다.
    CacheClean {
        /// cache root directory
        #[arg(long)]
        cache_root: Option<PathBuf>,
    },
    /// APK의 classes*.dex 기반 decompile cache key를 출력한다.
    DecompileCacheKey {
        /// 입력 APK 경로
        #[arg(long)]
        input: PathBuf,
    },
    /// folder compare 성능을 반복 측정한다.
    BenchCompare {
        /// 왼쪽 비교 root
        #[arg(long)]
        left: PathBuf,
        /// 오른쪽 비교 root
        #[arg(long)]
        right: PathBuf,
        /// 반복 횟수
        #[arg(long, default_value_t = 3)]
        iterations: usize,
        /// file hash 계산 정책
        #[arg(long, value_enum, default_value_t = CliHashMode::ChangedCandidates)]
        hash_mode: CliHashMode,
        /// manifest/fingerprint cache를 사용한다.
        #[arg(long)]
        use_cache: bool,
        /// cache root directory
        #[arg(long)]
        cache_root: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliDecompileMode {
    Full,
    FastSmali,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliDecompileTool {
    Apktool,
    Apkeditor,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliHashMode {
    Never,
    ChangedCandidates,
    All,
}

#[derive(Debug, Serialize)]
struct BenchCompareResult {
    iterations: usize,
    durations_ms: Vec<u128>,
    average_ms: u128,
    last_total_results: usize,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command.unwrap_or(Command::Env) {
        Command::Env => {
            let info = apkdiff_core::environment_info();
            println!("{}", serde_json::to_string_pretty(&info)?);
        }
        Command::Decompile {
            input,
            output,
            mode,
            tool,
            force,
            no_resources,
            no_assets,
            no_debug_info,
            jobs,
            dry_run,
        } => {
            let options = DecompileOptions {
                input_apk: input,
                output_dir: output,
                mode: mode.into(),
                tool: tool.into(),
                include_resources: !no_resources,
                include_assets: !no_assets,
                include_debug_info: !no_debug_info,
                jobs,
                force,
            };

            if dry_run {
                let plan = apkdiff_core::decompile::plan_decompile(&options)?;
                println!("{}", serde_json::to_string_pretty(&plan)?);
            } else {
                let result = apkdiff_core::decompile::run_decompile(&options)?;
                println!("{}", serde_json::to_string_pretty(&result)?);
                if !result.success {
                    std::process::exit(1);
                }
            }
        }
        Command::Compare {
            left,
            right,
            hash_mode,
            exclude_hidden,
            follow_symlinks,
            include_unchanged,
            summary_only,
            use_cache,
            cache_root,
        } => {
            let result = apkdiff_core::folder_compare::compare_folders(&CompareOptions {
                left_root: left,
                right_root: right,
                scan: ScanOptions {
                    include_hidden: !exclude_hidden,
                    follow_symlinks,
                    hash_mode: hash_mode.into(),
                },
                include_unchanged,
                cache: CacheOptions {
                    enabled: use_cache,
                    cache_root,
                },
            })?;

            if summary_only {
                println!("{}", serde_json::to_string_pretty(&result.summary)?);
            } else {
                println!("{}", serde_json::to_string_pretty(&result)?);
            }
        }
        Command::SmaliDiff {
            left,
            right,
            ignore_debug_info,
        } => {
            let result = apkdiff_core::smali_diff::compare_smali_files(&SmaliCompareOptions {
                left_path: left,
                right_path: right,
                include_debug_info: !ignore_debug_info,
            });
            println!("{}", serde_json::to_string_pretty(&result)?);
            if !result.success {
                std::process::exit(1);
            }
        }
        Command::LineDiff {
            left,
            right,
            left_range,
            right_range,
        } => {
            let result = apkdiff_core::line_diff::compare_line_ranges(&LineDiffOptions {
                left_path: left,
                right_path: right,
                left_range: parse_line_range(left_range.as_deref())?,
                right_range: parse_line_range(right_range.as_deref())?,
            })?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        Command::CacheStatus { cache_root } => {
            let status = apkdiff_core::cache::cache_status(cache_root)?;
            println!("{}", serde_json::to_string_pretty(&status)?);
        }
        Command::CacheClean { cache_root } => {
            let status = apkdiff_core::cache::cleanup_cache(cache_root)?;
            println!("{}", serde_json::to_string_pretty(&status)?);
        }
        Command::DecompileCacheKey { input } => {
            let key = apkdiff_core::cache::decompile_cache_key(&input)?;
            println!("{}", serde_json::to_string_pretty(&key)?);
        }
        Command::BenchCompare {
            left,
            right,
            iterations,
            hash_mode,
            use_cache,
            cache_root,
        } => {
            if iterations == 0 {
                anyhow::bail!("iterations는 1 이상이어야 합니다.");
            }

            let mut durations_ms = Vec::new();
            let mut last_total_results = 0;
            for _ in 0..iterations {
                let started = Instant::now();
                let result = apkdiff_core::folder_compare::compare_folders(&CompareOptions {
                    left_root: left.clone(),
                    right_root: right.clone(),
                    scan: ScanOptions {
                        include_hidden: true,
                        follow_symlinks: false,
                        hash_mode: hash_mode.into(),
                    },
                    include_unchanged: false,
                    cache: CacheOptions {
                        enabled: use_cache,
                        cache_root: cache_root.clone(),
                    },
                })?;
                durations_ms.push(started.elapsed().as_millis());
                last_total_results = result.summary.total_results;
            }
            let average_ms = durations_ms.iter().sum::<u128>() / durations_ms.len() as u128;
            println!(
                "{}",
                serde_json::to_string_pretty(&BenchCompareResult {
                    iterations,
                    durations_ms,
                    average_ms,
                    last_total_results,
                })?
            );
        }
    }

    Ok(())
}

fn parse_line_range(value: Option<&str>) -> Result<Option<LineSelection>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let Some((start, end)) = value.split_once('-') else {
        anyhow::bail!("line range는 start-end 형식이어야 합니다: {value}");
    };
    Ok(Some(LineSelection {
        start: start.parse()?,
        end: end.parse()?,
    }))
}

impl From<CliDecompileMode> for DecompileMode {
    fn from(value: CliDecompileMode) -> Self {
        match value {
            CliDecompileMode::Full => Self::Full,
            CliDecompileMode::FastSmali => Self::FastSmali,
        }
    }
}

impl From<CliDecompileTool> for DecompileTool {
    fn from(value: CliDecompileTool) -> Self {
        match value {
            CliDecompileTool::Apktool => Self::Apktool,
            CliDecompileTool::Apkeditor => Self::Apkeditor,
        }
    }
}

impl From<CliHashMode> for HashMode {
    fn from(value: CliHashMode) -> Self {
        match value {
            CliHashMode::Never => Self::Never,
            CliHashMode::ChangedCandidates => Self::ChangedCandidates,
            CliHashMode::All => Self::All,
        }
    }
}
