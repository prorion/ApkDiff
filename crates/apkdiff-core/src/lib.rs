use std::path::{Path, PathBuf};

use serde::Serialize;

pub mod cache;
pub mod decompile;
pub mod folder_compare;
pub mod line_diff;
pub mod smali_diff;

pub const TOOL_DIR_NAME: &str = "smali_tools";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct EnvironmentInfo {
    pub app_version: &'static str,
    pub workspace_root: String,
    pub tool_dir: String,
    pub tools: Vec<ToolInfo>,
    pub decompile_modes: Vec<DecompileModeInfo>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ToolInfo {
    pub id: &'static str,
    pub display_name: &'static str,
    pub relative_path: &'static str,
    pub available: bool,
    pub role: ToolRole,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ToolRole {
    DefaultFullDecompiler,
    OptionalFullDecompiler,
    FastSmaliDecompiler,
    Repackaging,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DecompileModeInfo {
    pub id: &'static str,
    pub display_name: &'static str,
    pub description: &'static str,
}

pub fn environment_info() -> EnvironmentInfo {
    let workspace_root = workspace_root();
    let tool_dir = workspace_root.join(TOOL_DIR_NAME);

    EnvironmentInfo {
        app_version: env!("CARGO_PKG_VERSION"),
        workspace_root: workspace_root.display().to_string(),
        tool_dir: tool_dir.display().to_string(),
        tools: known_tools(&tool_dir),
        decompile_modes: vec![
            DecompileModeInfo {
                id: "full",
                display_name: "전체 디컴파일",
                description: "smali와 resource를 포함해 APK 전체 비교에 적합한 기본 모드",
            },
            DecompileModeInfo {
                id: "fast_smali",
                display_name: "빠른 smali-only",
                description: "classes*.dex만 baksmali로 disassemble해 빠르게 비교하는 모드",
            },
        ],
    }
}

fn known_tools(tool_dir: &Path) -> Vec<ToolInfo> {
    let specs = [
        (
            "apktool",
            "apktool",
            "apktool.jar",
            ToolRole::DefaultFullDecompiler,
        ),
        (
            "apkeditor",
            "APKEditor",
            "apkeditor_148.jar",
            ToolRole::OptionalFullDecompiler,
        ),
        (
            "baksmali",
            "baksmali",
            "baksmali.jar",
            ToolRole::FastSmaliDecompiler,
        ),
        ("smali", "smali", "smali.jar", ToolRole::Repackaging),
        (
            "apksigner",
            "apksigner",
            "apksigner.jar",
            ToolRole::Repackaging,
        ),
        (
            "zipalign",
            "zipalign",
            "zipalign.exe",
            ToolRole::Repackaging,
        ),
    ];

    specs
        .into_iter()
        .map(|(id, display_name, file_name, role)| ToolInfo {
            id,
            display_name,
            relative_path: file_name,
            available: tool_dir.join(file_name).is_file(),
            role,
        })
        .collect()
}

pub fn workspace_root() -> PathBuf {
    if let Ok(root) = std::env::var("APKDIFF_WORKSPACE_ROOT") {
        return PathBuf::from(root);
    }

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .ancestors()
        .nth(2)
        .map(Path::to_path_buf)
        .unwrap_or(manifest_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn environment_lists_required_decompile_tools() {
        let info = environment_info();
        let tool_ids = info.tools.iter().map(|tool| tool.id).collect::<Vec<_>>();

        assert!(tool_ids.contains(&"apktool"));
        assert!(tool_ids.contains(&"apkeditor"));
        assert!(tool_ids.contains(&"baksmali"));
    }

    #[test]
    fn environment_lists_expected_decompile_modes() {
        let info = environment_info();
        let mode_ids = info
            .decompile_modes
            .iter()
            .map(|mode| mode.id)
            .collect::<Vec<_>>();

        assert_eq!(mode_ids, ["full", "fast_smali"]);
    }
}
