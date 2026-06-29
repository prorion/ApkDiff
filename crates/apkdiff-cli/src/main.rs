use std::path::PathBuf;

use anyhow::Result;
use apkdiff_core::decompile::{DecompileMode, DecompileOptions, DecompileTool};
use clap::{Parser, Subcommand, ValueEnum};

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
    }

    Ok(())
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
