use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

const MAX_LCS_CELLS: usize = 2_000_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LineDiffOptions {
    pub left_path: PathBuf,
    pub right_path: PathBuf,
    pub left_range: Option<LineSelection>,
    pub right_range: Option<LineSelection>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct LineSelection {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LineDiffResult {
    pub left_path: PathBuf,
    pub right_path: PathBuf,
    pub left_range: Option<LineSelection>,
    pub right_range: Option<LineSelection>,
    pub rows: Vec<LineDiffRow>,
    pub summary: LineDiffSummary,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LineDiffSummary {
    pub equal: usize,
    pub changed: usize,
    pub added: usize,
    pub deleted: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LineDiffRow {
    pub status: LineDiffStatus,
    pub left_line: Option<usize>,
    pub right_line: Option<usize>,
    pub left_text: Option<String>,
    pub right_text: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LineDiffStatus {
    Equal,
    Changed,
    Added,
    Deleted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DiffOp {
    Equal(usize, usize),
    Delete(usize),
    Add(usize),
}

pub fn compare_line_ranges(options: &LineDiffOptions) -> Result<LineDiffResult> {
    let left_source = fs::read_to_string(&options.left_path)
        .with_context(|| format!("left 파일 읽기 실패: {}", options.left_path.display()))?;
    let right_source = fs::read_to_string(&options.right_path)
        .with_context(|| format!("right 파일 읽기 실패: {}", options.right_path.display()))?;

    let left_all = split_lines(&left_source);
    let right_all = split_lines(&right_source);
    let left_slice = select_lines(&left_all, options.left_range)?;
    let right_slice = select_lines(&right_all, options.right_range)?;
    ensure_diff_size(&left_slice, &right_slice)?;

    let ops = lcs_diff(&left_slice.lines, &right_slice.lines);
    let rows = coalesce_rows(&ops, &left_slice, &right_slice);
    let summary = summarize_rows(&rows);

    Ok(LineDiffResult {
        left_path: options.left_path.clone(),
        right_path: options.right_path.clone(),
        left_range: options.left_range,
        right_range: options.right_range,
        rows,
        summary,
    })
}

fn ensure_diff_size(left: &SelectedLines, right: &SelectedLines) -> Result<()> {
    let cells = (left.lines.len() + 1)
        .checked_mul(right.lines.len() + 1)
        .context("line diff 크기 계산 overflow")?;
    if cells > MAX_LCS_CELLS {
        bail!(
            "line diff range가 너무 큽니다: left={} lines, right={} lines",
            left.lines.len(),
            right.lines.len()
        );
    }
    Ok(())
}

fn split_lines(source: &str) -> Vec<String> {
    source.lines().map(ToString::to_string).collect()
}

struct SelectedLines {
    first_line_number: usize,
    lines: Vec<String>,
}

fn select_lines(lines: &[String], range: Option<LineSelection>) -> Result<SelectedLines> {
    let Some(range) = range else {
        return Ok(SelectedLines {
            first_line_number: 1,
            lines: lines.to_vec(),
        });
    };

    if range.start == 0 || range.end < range.start {
        bail!("잘못된 line range입니다: {}-{}", range.start, range.end);
    }
    if range.start > lines.len() {
        return Ok(SelectedLines {
            first_line_number: range.start,
            lines: Vec::new(),
        });
    }

    let end = range.end.min(lines.len());
    Ok(SelectedLines {
        first_line_number: range.start,
        lines: lines[(range.start - 1)..end].to_vec(),
    })
}

fn lcs_diff(left: &[String], right: &[String]) -> Vec<DiffOp> {
    let rows = left.len();
    let columns = right.len();
    let mut lengths = vec![0_u32; (rows + 1) * (columns + 1)];

    for row in (0..rows).rev() {
        for column in (0..columns).rev() {
            let index = matrix_index(row, column, columns);
            lengths[index] = if left[row] == right[column] {
                lengths[matrix_index(row + 1, column + 1, columns)] + 1
            } else {
                lengths[matrix_index(row + 1, column, columns)]
                    .max(lengths[matrix_index(row, column + 1, columns)])
            };
        }
    }

    let mut ops = Vec::new();
    let mut row = 0;
    let mut column = 0;
    while row < rows && column < columns {
        if left[row] == right[column] {
            ops.push(DiffOp::Equal(row, column));
            row += 1;
            column += 1;
        } else if lengths[matrix_index(row + 1, column, columns)]
            >= lengths[matrix_index(row, column + 1, columns)]
        {
            ops.push(DiffOp::Delete(row));
            row += 1;
        } else {
            ops.push(DiffOp::Add(column));
            column += 1;
        }
    }

    while row < rows {
        ops.push(DiffOp::Delete(row));
        row += 1;
    }
    while column < columns {
        ops.push(DiffOp::Add(column));
        column += 1;
    }

    ops
}

fn matrix_index(row: usize, column: usize, columns: usize) -> usize {
    row * (columns + 1) + column
}

fn coalesce_rows(ops: &[DiffOp], left: &SelectedLines, right: &SelectedLines) -> Vec<LineDiffRow> {
    let mut rows = Vec::new();
    let mut index = 0;

    while index < ops.len() {
        match ops[index] {
            DiffOp::Equal(left_index, right_index) => {
                rows.push(LineDiffRow {
                    status: LineDiffStatus::Equal,
                    left_line: Some(left.first_line_number + left_index),
                    right_line: Some(right.first_line_number + right_index),
                    left_text: Some(left.lines[left_index].clone()),
                    right_text: Some(right.lines[right_index].clone()),
                });
                index += 1;
            }
            DiffOp::Delete(_) | DiffOp::Add(_) => {
                let start = index;
                while index < ops.len() && !matches!(ops[index], DiffOp::Equal(_, _)) {
                    index += 1;
                }
                rows.extend(coalesce_changed_block(&ops[start..index], left, right));
            }
        }
    }

    rows
}

fn coalesce_changed_block(
    ops: &[DiffOp],
    left: &SelectedLines,
    right: &SelectedLines,
) -> Vec<LineDiffRow> {
    let mut deleted = Vec::new();
    let mut added = Vec::new();
    for op in ops {
        match *op {
            DiffOp::Delete(index) => deleted.push(index),
            DiffOp::Add(index) => added.push(index),
            DiffOp::Equal(_, _) => {}
        }
    }

    let mut rows = Vec::new();
    let paired = deleted.len().min(added.len());
    for pair_index in 0..paired {
        let left_index = deleted[pair_index];
        let right_index = added[pair_index];
        rows.push(LineDiffRow {
            status: LineDiffStatus::Changed,
            left_line: Some(left.first_line_number + left_index),
            right_line: Some(right.first_line_number + right_index),
            left_text: Some(left.lines[left_index].clone()),
            right_text: Some(right.lines[right_index].clone()),
        });
    }

    for left_index in deleted.into_iter().skip(paired) {
        rows.push(LineDiffRow {
            status: LineDiffStatus::Deleted,
            left_line: Some(left.first_line_number + left_index),
            right_line: None,
            left_text: Some(left.lines[left_index].clone()),
            right_text: None,
        });
    }
    for right_index in added.into_iter().skip(paired) {
        rows.push(LineDiffRow {
            status: LineDiffStatus::Added,
            left_line: None,
            right_line: Some(right.first_line_number + right_index),
            left_text: None,
            right_text: Some(right.lines[right_index].clone()),
        });
    }

    rows
}

fn summarize_rows(rows: &[LineDiffRow]) -> LineDiffSummary {
    let mut summary = LineDiffSummary::default();
    for row in rows {
        match row.status {
            LineDiffStatus::Equal => summary.equal += 1,
            LineDiffStatus::Changed => summary.changed += 1,
            LineDiffStatus::Added => summary.added += 1,
            LineDiffStatus::Deleted => summary.deleted += 1,
        }
    }
    summary
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn test_root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("apkdiff-line-{name}-{}", std::process::id()))
    }

    #[test]
    fn compares_selected_ranges() {
        let root = test_root("selected-ranges");
        fs::create_dir_all(&root).unwrap();
        let left = root.join("left.txt");
        let right = root.join("right.txt");
        fs::write(&left, "a\nb\nc\nd\n").unwrap();
        fs::write(&right, "a\nb\nx\nd\n").unwrap();

        let result = compare_line_ranges(&LineDiffOptions {
            left_path: left,
            right_path: right,
            left_range: Some(LineSelection { start: 2, end: 4 }),
            right_range: Some(LineSelection { start: 2, end: 4 }),
        })
        .unwrap();

        assert_eq!(result.summary.equal, 2);
        assert_eq!(result.summary.changed, 1);
        assert_eq!(result.rows[1].left_line, Some(3));
        assert_eq!(result.rows[1].right_line, Some(3));

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn reports_added_and_deleted_lines() {
        let root = test_root("added-deleted");
        fs::create_dir_all(&root).unwrap();
        let left = root.join("left.txt");
        let right = root.join("right.txt");
        fs::write(&left, "a\nb\n").unwrap();
        fs::write(&right, "a\nb\nc\n").unwrap();

        let result = compare_line_ranges(&LineDiffOptions {
            left_path: left,
            right_path: right,
            left_range: None,
            right_range: None,
        })
        .unwrap();

        assert_eq!(result.summary.equal, 2);
        assert_eq!(result.summary.added, 1);

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_ranges_that_are_too_large_for_lcs() {
        let left = SelectedLines {
            first_line_number: 1,
            lines: vec!["a".to_string(); 2_000],
        };
        let right = SelectedLines {
            first_line_number: 1,
            lines: vec!["b".to_string(); 2_000],
        };

        let error = ensure_diff_size(&left, &right).unwrap_err().to_string();

        assert!(error.contains("너무 큽니다"));
    }
}
