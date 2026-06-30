use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SmaliCompareOptions {
    pub left_path: PathBuf,
    pub right_path: PathBuf,
    pub include_debug_info: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SmaliCompareResult {
    pub success: bool,
    pub fallback_reason: Option<String>,
    pub class_status: SmaliDiffStatus,
    pub method_summary: SmaliMethodSummary,
    pub methods: Vec<MethodDiff>,
    pub left: Option<SmaliFileSummary>,
    pub right: Option<SmaliFileSummary>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SmaliMethodSummary {
    pub added: usize,
    pub deleted: usize,
    pub changed: usize,
    pub unchanged: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MethodDiff {
    pub signature: String,
    pub status: SmaliDiffStatus,
    pub left_range: Option<LineRange>,
    pub right_range: Option<LineRange>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SmaliFileSummary {
    pub path: PathBuf,
    pub class_hash: String,
    pub header_hash: String,
    pub field_hash: String,
    pub method_count: usize,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SmaliDiffStatus {
    Added,
    Deleted,
    Changed,
    Unchanged,
    Error,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct LineRange {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ParsedSmaliFile {
    header_lines: Vec<String>,
    field_lines: Vec<String>,
    trailing_lines: Vec<String>,
    methods: Vec<SmaliMethodBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SmaliMethodBlock {
    signature: String,
    range: LineRange,
    raw_hash: String,
    normalized_hash: String,
}

pub fn compare_smali_files(options: &SmaliCompareOptions) -> SmaliCompareResult {
    match compare_smali_files_inner(options) {
        Ok(result) => result,
        Err(error) => SmaliCompareResult {
            success: false,
            fallback_reason: Some(error.to_string()),
            class_status: SmaliDiffStatus::Error,
            method_summary: SmaliMethodSummary::default(),
            methods: Vec::new(),
            left: None,
            right: None,
        },
    }
}

fn compare_smali_files_inner(options: &SmaliCompareOptions) -> Result<SmaliCompareResult> {
    let left_source = fs::read_to_string(&options.left_path)
        .with_context(|| format!("left smali 파일 읽기 실패: {}", options.left_path.display()))?;
    let right_source = fs::read_to_string(&options.right_path).with_context(|| {
        format!(
            "right smali 파일 읽기 실패: {}",
            options.right_path.display()
        )
    })?;

    let left = parse_smali(&left_source, options.include_debug_info)?;
    let right = parse_smali(&right_source, options.include_debug_info)?;

    let left_summary = file_summary(options.left_path.clone(), &left);
    let right_summary = file_summary(options.right_path.clone(), &right);
    let methods = compare_methods(&left, &right);
    let method_summary = summarize_methods(&methods);
    let class_status = if left_summary.class_hash == right_summary.class_hash {
        SmaliDiffStatus::Unchanged
    } else {
        SmaliDiffStatus::Changed
    };

    Ok(SmaliCompareResult {
        success: true,
        fallback_reason: None,
        class_status,
        method_summary,
        methods,
        left: Some(left_summary),
        right: Some(right_summary),
    })
}

fn parse_smali(source: &str, include_debug_info: bool) -> Result<ParsedSmaliFile> {
    let mut header_lines = Vec::new();
    let mut field_lines = Vec::new();
    let mut trailing_lines = Vec::new();
    let mut methods = Vec::new();
    let mut current_method: Option<MethodBuilder> = None;
    let mut seen_method = false;

    for (index, line) in source.lines().enumerate() {
        let line_number = index + 1;
        let trimmed = line.trim_start();

        if trimmed.starts_with(".method") {
            if current_method.is_some() {
                bail!("중첩 method block을 발견했습니다: line {line_number}");
            }
            current_method = Some(MethodBuilder {
                signature: method_signature(trimmed),
                start_line: line_number,
                lines: vec![line.to_string()],
            });
            seen_method = true;
            continue;
        }

        if let Some(builder) = current_method.as_mut() {
            builder.lines.push(line.to_string());
            if trimmed == ".end method" {
                let builder = current_method.take().expect("method builder exists");
                methods.push(builder.finish(line_number, include_debug_info));
            }
            continue;
        }

        if trimmed == ".end method" {
            bail!("method 시작 없이 .end method를 발견했습니다: line {line_number}");
        }

        if trimmed.starts_with(".field") {
            field_lines.push(normalize_line(line, include_debug_info));
        } else if seen_method {
            trailing_lines.push(normalize_line(line, include_debug_info));
        } else {
            header_lines.push(normalize_line(line, include_debug_info));
        }
    }

    if let Some(builder) = current_method {
        bail!(".end method 없이 파일이 끝났습니다: {}", builder.signature);
    }

    Ok(ParsedSmaliFile {
        header_lines,
        field_lines,
        trailing_lines,
        methods,
    })
}

fn compare_methods(left: &ParsedSmaliFile, right: &ParsedSmaliFile) -> Vec<MethodDiff> {
    let left_methods = left
        .methods
        .iter()
        .map(|method| (method.signature.clone(), method))
        .collect::<BTreeMap<_, _>>();
    let right_methods = right
        .methods
        .iter()
        .map(|method| (method.signature.clone(), method))
        .collect::<BTreeMap<_, _>>();

    let mut signatures = left_methods
        .keys()
        .chain(right_methods.keys())
        .cloned()
        .collect::<Vec<_>>();
    signatures.sort();
    signatures.dedup();

    signatures
        .into_iter()
        .map(
            |signature| match (left_methods.get(&signature), right_methods.get(&signature)) {
                (Some(left), Some(right)) => MethodDiff {
                    signature,
                    status: if left.normalized_hash == right.normalized_hash {
                        SmaliDiffStatus::Unchanged
                    } else {
                        SmaliDiffStatus::Changed
                    },
                    left_range: Some(left.range),
                    right_range: Some(right.range),
                },
                (Some(left), None) => MethodDiff {
                    signature,
                    status: SmaliDiffStatus::Deleted,
                    left_range: Some(left.range),
                    right_range: None,
                },
                (None, Some(right)) => MethodDiff {
                    signature,
                    status: SmaliDiffStatus::Added,
                    left_range: None,
                    right_range: Some(right.range),
                },
                (None, None) => MethodDiff {
                    signature,
                    status: SmaliDiffStatus::Error,
                    left_range: None,
                    right_range: None,
                },
            },
        )
        .collect()
}

fn summarize_methods(methods: &[MethodDiff]) -> SmaliMethodSummary {
    let mut summary = SmaliMethodSummary::default();
    for method in methods {
        match method.status {
            SmaliDiffStatus::Added => summary.added += 1,
            SmaliDiffStatus::Deleted => summary.deleted += 1,
            SmaliDiffStatus::Changed => summary.changed += 1,
            SmaliDiffStatus::Unchanged => summary.unchanged += 1,
            SmaliDiffStatus::Error => {}
        }
    }
    summary
}

fn file_summary(path: PathBuf, file: &ParsedSmaliFile) -> SmaliFileSummary {
    let header_hash = hash_lines(&file.header_lines);
    let field_hash = hash_lines(&file.field_lines);
    let mut hasher = blake3::Hasher::new();
    hasher.update(header_hash.as_bytes());
    hasher.update(field_hash.as_bytes());
    for method in &file.methods {
        hasher.update(method.signature.as_bytes());
        hasher.update(method.normalized_hash.as_bytes());
    }
    hasher.update(hash_lines(&file.trailing_lines).as_bytes());

    SmaliFileSummary {
        path,
        class_hash: hasher.finalize().to_hex().to_string(),
        header_hash,
        field_hash,
        method_count: file.methods.len(),
    }
}

struct MethodBuilder {
    signature: String,
    start_line: usize,
    lines: Vec<String>,
}

impl MethodBuilder {
    fn finish(self, end_line: usize, include_debug_info: bool) -> SmaliMethodBlock {
        let normalized_lines = self
            .lines
            .iter()
            .map(|line| normalize_line(line, include_debug_info))
            .collect::<Vec<_>>();

        SmaliMethodBlock {
            signature: self.signature,
            range: LineRange {
                start: self.start_line,
                end: end_line,
            },
            raw_hash: hash_lines(&self.lines),
            normalized_hash: hash_lines(&normalized_lines),
        }
    }
}

fn method_signature(line: &str) -> String {
    line.trim().to_string()
}

fn normalize_line(line: &str, include_debug_info: bool) -> String {
    let trimmed = line.trim();
    if !include_debug_info && is_debug_info_line(trimmed) {
        String::new()
    } else {
        trimmed.to_string()
    }
}

fn is_debug_info_line(trimmed: &str) -> bool {
    [
        ".line",
        ".local",
        ".end local",
        ".restart local",
        ".prologue",
        ".epilogue",
        ".param",
    ]
    .iter()
    .any(|prefix| trimmed.starts_with(prefix))
}

fn hash_lines(lines: &[String]) -> String {
    let mut hasher = blake3::Hasher::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        hasher.update(line.as_bytes());
        hasher.update(b"\n");
    }
    hasher.finalize().to_hex().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn test_root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("apkdiff-smali-{name}-{}", std::process::id()))
    }

    #[test]
    fn compares_method_statuses() {
        let left = r#"
.class public LExample;
.super Ljava/lang/Object;

.field public value:I

.method public a()V
    .locals 0
    return-void
.end method

.method public b()V
    .locals 0
    return-void
.end method
"#;
        let right = r#"
.class public LExample;
.super Ljava/lang/Object;

.field public value:I

.method public a()V
    .locals 0
    const/4 v0, 0x1
    return-void
.end method

.method public c()V
    .locals 0
    return-void
.end method
"#;
        let root = test_root("method-status");
        fs::create_dir_all(&root).unwrap();
        let left_path = root.join("left.smali");
        let right_path = root.join("right.smali");
        fs::write(&left_path, left).unwrap();
        fs::write(&right_path, right).unwrap();

        let result = compare_smali_files(&SmaliCompareOptions {
            left_path,
            right_path,
            include_debug_info: true,
        });

        assert!(result.success);
        assert_eq!(result.method_summary.added, 1);
        assert_eq!(result.method_summary.deleted, 1);
        assert_eq!(result.method_summary.changed, 1);
        assert_eq!(result.method_summary.unchanged, 0);

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn can_ignore_debug_info_lines() {
        let left = r#"
.class public LExample;
.super Ljava/lang/Object;

.method public a()V
    .line 1
    .locals 0
    return-void
.end method
"#;
        let right = r#"
.class public LExample;
.super Ljava/lang/Object;

.method public a()V
    .line 99
    .locals 0
    return-void
.end method
"#;
        let root = test_root("debug-info");
        fs::create_dir_all(&root).unwrap();
        let left_path = root.join("left.smali");
        let right_path = root.join("right.smali");
        fs::write(&left_path, left).unwrap();
        fs::write(&right_path, right).unwrap();

        let result = compare_smali_files(&SmaliCompareOptions {
            left_path,
            right_path,
            include_debug_info: false,
        });

        assert!(result.success);
        assert_eq!(result.method_summary.unchanged, 1);

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn malformed_method_returns_fallback_result() {
        let root = test_root("malformed");
        fs::create_dir_all(&root).unwrap();
        let left_path = root.join("left.smali");
        let right_path = root.join("right.smali");
        fs::write(&left_path, ".method public a()V\n").unwrap();
        fs::write(&right_path, ".method public a()V\n.end method\n").unwrap();

        let result = compare_smali_files(&SmaliCompareOptions {
            left_path,
            right_path,
            include_debug_info: true,
        });

        assert!(!result.success);
        assert!(result.fallback_reason.is_some());

        fs::remove_dir_all(root).unwrap();
    }
}
