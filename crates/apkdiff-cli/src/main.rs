use anyhow::Result;
use clap::{Parser, Subcommand};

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
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command.unwrap_or(Command::Env) {
        Command::Env => {
            let info = apkdiff_core::environment_info();
            println!("{}", serde_json::to_string_pretty(&info)?);
        }
    }

    Ok(())
}
