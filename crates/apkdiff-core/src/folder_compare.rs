use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use anyhow::{Context, Result, bail};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

use crate::cache::{
    CacheOptions, read_fingerprint_cache, scan_manifest_cached, write_fingerprint_cache,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CompareOptions {
    pub left_root: PathBuf,
    pub right_root: PathBuf,
    pub scan: ScanOptions,
    pub include_unchanged: bool,
    #[serde(default)]
    pub cache: CacheOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScanOptions {
    pub include_hidden: bool,
    pub follow_symlinks: bool,
    pub hash_mode: HashMode,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            include_hidden: true,
            follow_symlinks: false,
            hash_mode: HashMode::ChangedCandidates,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HashMode {
    Never,
    ChangedCandidates,
    All,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Manifest {
    pub root: PathBuf,
    pub entries: Vec<FileEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileEntry {
    pub relative_path: String,
    pub absolute_path: PathBuf,
    pub size: u64,
    pub modified_unix_ms: Option<u128>,
    pub kind: EntryKind,
    pub content_hash: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    File,
    Directory,
    Symlink,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CompareResult {
    pub left_root: PathBuf,
    pub right_root: PathBuf,
    pub summary: CompareSummary,
    pub results: Vec<PathDiff>,
    pub directory_fingerprints: Vec<DirectoryFingerprint>,
    pub move_candidates: Vec<MoveCandidate>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CompareSummary {
    pub added: usize,
    pub deleted: usize,
    pub changed: usize,
    pub unchanged: usize,
    pub moved_or_renamed_candidates: usize,
    pub total_results: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PathDiff {
    pub relative_path: String,
    pub status: DiffStatus,
    pub left: Option<FileEntry>,
    pub right: Option<FileEntry>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum DiffStatus {
    Added,
    Deleted,
    Changed,
    Unchanged,
    MovedOrRenamedCandidate,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DirectoryFingerprint {
    pub relative_path: String,
    pub left_hash: Option<String>,
    pub right_hash: Option<String>,
    pub equal: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MoveCandidate {
    pub deleted_path: String,
    pub added_path: String,
    pub reason: MoveCandidateReason,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MoveCandidateReason {
    SameHash,
    SameSize,
}

pub fn scan_manifest(root: &Path, options: &ScanOptions) -> Result<Manifest> {
    if !root.is_dir() {
        bail!("비교 root가 directory가 아닙니다: {}", root.display());
    }

    let root = dunce::canonicalize(root)
        .with_context(|| format!("비교 root 경로 정규화 실패: {}", root.display()))?;

    let mut entries = Vec::new();
    for entry in WalkDir::new(&root)
        .follow_links(options.follow_symlinks)
        .into_iter()
    {
        let entry = entry.with_context(|| format!("directory walk 실패: {}", root.display()))?;
        let path = entry.path();
        if path == root {
            continue;
        }
        if !options.include_hidden && is_hidden(path) {
            continue;
        }

        entries.push(file_entry(&root, path, options)?);
    }

    entries.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    Ok(Manifest { root, entries })
}

pub fn compare_folders(options: &CompareOptions) -> Result<CompareResult> {
    let mut left = scan_manifest_cached(&options.left_root, &options.scan, &options.cache)?;
    let mut right = scan_manifest_cached(&options.right_root, &options.scan, &options.cache)?;

    if matches!(options.scan.hash_mode, HashMode::All) {
        hash_all_files(&mut left)?;
        hash_all_files(&mut right)?;
    }

    let mut results = compare_manifests(&mut left, &mut right, &options.scan.hash_mode)?;
    let move_candidates = move_candidates(&results);
    let directory_fingerprints = if let Some(cached) =
        read_fingerprint_cache(&left, &right, &options.scan, &options.cache)?
    {
        cached
    } else {
        let fingerprints = directory_fingerprints(&left, &right);
        write_fingerprint_cache(&left, &right, &options.scan, &fingerprints, &options.cache)?;
        fingerprints
    };
    let summary = summarize(&results, move_candidates.len());

    if !options.include_unchanged {
        results.retain(|diff| diff.status != DiffStatus::Unchanged);
    }

    let total_results = results.len();
    let mut summary = summary;
    summary.total_results = total_results;

    Ok(CompareResult {
        left_root: left.root,
        right_root: right.root,
        summary,
        results,
        directory_fingerprints,
        move_candidates,
    })
}

fn compare_manifests(
    left: &mut Manifest,
    right: &mut Manifest,
    hash_mode: &HashMode,
) -> Result<Vec<PathDiff>> {
    let mut left_index = 0;
    let mut right_index = 0;
    let mut results = Vec::new();

    while left_index < left.entries.len() || right_index < right.entries.len() {
        match (left.entries.get(left_index), right.entries.get(right_index)) {
            (Some(left_entry), Some(right_entry)) => {
                if left_entry.relative_path < right_entry.relative_path {
                    results.push(PathDiff {
                        relative_path: left_entry.relative_path.clone(),
                        status: DiffStatus::Deleted,
                        left: Some(left_entry.clone()),
                        right: None,
                    });
                    left_index += 1;
                } else if left_entry.relative_path > right_entry.relative_path {
                    results.push(PathDiff {
                        relative_path: right_entry.relative_path.clone(),
                        status: DiffStatus::Added,
                        left: None,
                        right: Some(right_entry.clone()),
                    });
                    right_index += 1;
                } else {
                    let mut left_entry = left_entry.clone();
                    let mut right_entry = right_entry.clone();
                    let status = compare_entry_pair(&mut left_entry, &mut right_entry, hash_mode)?;

                    left.entries[left_index] = left_entry.clone();
                    right.entries[right_index] = right_entry.clone();
                    results.push(PathDiff {
                        relative_path: left_entry.relative_path.clone(),
                        status,
                        left: Some(left_entry),
                        right: Some(right_entry),
                    });
                    left_index += 1;
                    right_index += 1;
                }
            }
            (Some(left_entry), None) => {
                results.push(PathDiff {
                    relative_path: left_entry.relative_path.clone(),
                    status: DiffStatus::Deleted,
                    left: Some(left_entry.clone()),
                    right: None,
                });
                left_index += 1;
            }
            (None, Some(right_entry)) => {
                results.push(PathDiff {
                    relative_path: right_entry.relative_path.clone(),
                    status: DiffStatus::Added,
                    left: None,
                    right: Some(right_entry.clone()),
                });
                right_index += 1;
            }
            (None, None) => break,
        }
    }

    Ok(results)
}

fn compare_entry_pair(
    left: &mut FileEntry,
    right: &mut FileEntry,
    hash_mode: &HashMode,
) -> Result<DiffStatus> {
    if left.kind != right.kind {
        return Ok(DiffStatus::Changed);
    }

    if left.kind == EntryKind::Directory {
        return Ok(DiffStatus::Unchanged);
    }

    if left.kind != EntryKind::File {
        return Ok(if left.size == right.size {
            DiffStatus::Unchanged
        } else {
            DiffStatus::Changed
        });
    }

    if left.size != right.size {
        if matches!(hash_mode, HashMode::ChangedCandidates | HashMode::All) {
            ensure_hash(left)?;
            ensure_hash(right)?;
        }
        return Ok(DiffStatus::Changed);
    }

    match hash_mode {
        HashMode::Never => {
            if left.modified_unix_ms == right.modified_unix_ms {
                Ok(DiffStatus::Unchanged)
            } else {
                Ok(DiffStatus::Changed)
            }
        }
        HashMode::ChangedCandidates => {
            if left.modified_unix_ms == right.modified_unix_ms {
                Ok(DiffStatus::Unchanged)
            } else {
                ensure_hash(left)?;
                ensure_hash(right)?;
                Ok(if left.content_hash == right.content_hash {
                    DiffStatus::Unchanged
                } else {
                    DiffStatus::Changed
                })
            }
        }
        HashMode::All => {
            ensure_hash(left)?;
            ensure_hash(right)?;
            Ok(if left.content_hash == right.content_hash {
                DiffStatus::Unchanged
            } else {
                DiffStatus::Changed
            })
        }
    }
}

fn hash_all_files(manifest: &mut Manifest) -> Result<()> {
    manifest
        .entries
        .par_iter_mut()
        .filter(|entry| entry.kind == EntryKind::File)
        .try_for_each(ensure_hash)
}

fn ensure_hash(entry: &mut FileEntry) -> Result<()> {
    if entry.kind != EntryKind::File || entry.content_hash.is_some() {
        return Ok(());
    }

    let bytes = fs::read(&entry.absolute_path)
        .with_context(|| format!("파일 hash 읽기 실패: {}", entry.absolute_path.display()))?;
    entry.content_hash = Some(blake3::hash(&bytes).to_hex().to_string());
    Ok(())
}

fn file_entry(root: &Path, path: &Path, options: &ScanOptions) -> Result<FileEntry> {
    let metadata = if options.follow_symlinks {
        fs::metadata(path)
    } else {
        fs::symlink_metadata(path)
    }
    .with_context(|| format!("metadata 읽기 실패: {}", path.display()))?;

    let file_type = metadata.file_type();
    let kind = if file_type.is_file() {
        EntryKind::File
    } else if file_type.is_dir() {
        EntryKind::Directory
    } else if file_type.is_symlink() {
        EntryKind::Symlink
    } else {
        EntryKind::Other
    };

    let modified_unix_ms = metadata
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis());

    let mut entry = FileEntry {
        relative_path: relative_path(root, path)?,
        absolute_path: path.to_path_buf(),
        size: if kind == EntryKind::File {
            metadata.len()
        } else {
            0
        },
        modified_unix_ms,
        kind,
        content_hash: None,
    };

    if matches!(options.hash_mode, HashMode::All) {
        ensure_hash(&mut entry)?;
    }

    Ok(entry)
}

fn relative_path(root: &Path, path: &Path) -> Result<String> {
    let relative = path
        .strip_prefix(root)
        .with_context(|| format!("relative path 계산 실패: {}", path.display()))?;

    Ok(relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(value) => Some(value.to_string_lossy().to_string()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/"))
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with('.'))
}

fn directory_fingerprints(left: &Manifest, right: &Manifest) -> Vec<DirectoryFingerprint> {
    let left_map = fingerprint_map(left);
    let right_map = fingerprint_map(right);
    let mut paths = left_map
        .keys()
        .chain(right_map.keys())
        .cloned()
        .collect::<Vec<_>>();
    paths.sort();
    paths.dedup();

    paths
        .into_iter()
        .map(|relative_path| {
            let left_hash = left_map.get(&relative_path).cloned();
            let right_hash = right_map.get(&relative_path).cloned();
            DirectoryFingerprint {
                relative_path,
                equal: left_hash.is_some() && left_hash == right_hash,
                left_hash,
                right_hash,
            }
        })
        .collect()
}

fn fingerprint_map(manifest: &Manifest) -> BTreeMap<String, String> {
    let mut children = BTreeMap::<String, Vec<&FileEntry>>::new();
    for entry in &manifest.entries {
        let parent = parent_path(&entry.relative_path);
        children.entry(parent).or_default().push(entry);
    }

    children
        .into_iter()
        .map(|(directory, mut entries)| {
            entries.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
            let mut hasher = blake3::Hasher::new();
            for entry in entries {
                hasher.update(entry.relative_path.as_bytes());
                hasher.update(format!("{:?}", entry.kind).as_bytes());
                hasher.update(&entry.size.to_le_bytes());
                if let Some(hash) = &entry.content_hash {
                    hasher.update(hash.as_bytes());
                } else if let Some(modified) = entry.modified_unix_ms {
                    hasher.update(&modified.to_le_bytes());
                }
            }
            (directory, hasher.finalize().to_hex().to_string())
        })
        .collect()
}

fn parent_path(relative_path: &str) -> String {
    relative_path
        .rsplit_once('/')
        .map(|(parent, _)| parent.to_string())
        .unwrap_or_default()
}

fn move_candidates(results: &[PathDiff]) -> Vec<MoveCandidate> {
    let deleted = results
        .iter()
        .filter_map(|diff| match (&diff.status, &diff.left) {
            (DiffStatus::Deleted, Some(entry)) if entry.kind == EntryKind::File => Some(entry),
            _ => None,
        })
        .collect::<Vec<_>>();
    let added = results
        .iter()
        .filter_map(|diff| match (&diff.status, &diff.right) {
            (DiffStatus::Added, Some(entry)) if entry.kind == EntryKind::File => Some(entry),
            _ => None,
        })
        .collect::<Vec<_>>();

    let mut by_hash = HashMap::<String, Vec<&FileEntry>>::new();
    let mut by_size = HashMap::<u64, Vec<&FileEntry>>::new();
    for entry in added {
        if let Some(hash) = &entry.content_hash {
            by_hash.entry(hash.clone()).or_default().push(entry);
        }
        by_size.entry(entry.size).or_default().push(entry);
    }

    let mut candidates = Vec::new();
    for entry in deleted {
        if let Some(hash) = &entry.content_hash
            && let Some(matches) = by_hash.get(hash)
        {
            candidates.extend(matches.iter().map(|added_entry| MoveCandidate {
                deleted_path: entry.relative_path.clone(),
                added_path: added_entry.relative_path.clone(),
                reason: MoveCandidateReason::SameHash,
            }));
            continue;
        }

        if let Some(matches) = by_size.get(&entry.size) {
            candidates.extend(matches.iter().map(|added_entry| MoveCandidate {
                deleted_path: entry.relative_path.clone(),
                added_path: added_entry.relative_path.clone(),
                reason: MoveCandidateReason::SameSize,
            }));
        }
    }

    candidates
}

fn summarize(results: &[PathDiff], move_candidate_count: usize) -> CompareSummary {
    let mut summary = CompareSummary {
        moved_or_renamed_candidates: move_candidate_count,
        total_results: results.len(),
        ..CompareSummary::default()
    };

    for result in results {
        match result.status {
            DiffStatus::Added => summary.added += 1,
            DiffStatus::Deleted => summary.deleted += 1,
            DiffStatus::Changed => summary.changed += 1,
            DiffStatus::Unchanged => summary.unchanged += 1,
            DiffStatus::MovedOrRenamedCandidate => summary.moved_or_renamed_candidates += 1,
            DiffStatus::Error => {}
        }
    }

    summary
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn test_root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("apkdiff-{name}-{}", std::process::id()))
    }

    #[test]
    fn relative_paths_use_forward_slashes() {
        let root = PathBuf::from("C:/root");
        let path = PathBuf::from("C:/root/a/b.smali");

        assert_eq!(relative_path(&root, &path).unwrap(), "a/b.smali");
    }

    #[test]
    fn compare_classifies_added_deleted_changed_unchanged() {
        let root = test_root("compare");
        let left = root.join("left");
        let right = root.join("right");
        fs::create_dir_all(&left).unwrap();
        fs::create_dir_all(&right).unwrap();

        fs::write(left.join("same.smali"), "same").unwrap();
        fs::write(right.join("same.smali"), "same").unwrap();
        fs::write(left.join("changed.smali"), "left").unwrap();
        fs::write(right.join("changed.smali"), "right").unwrap();
        fs::write(left.join("deleted.smali"), "deleted").unwrap();
        fs::write(right.join("added.smali"), "added").unwrap();

        let result = compare_folders(&CompareOptions {
            left_root: left.clone(),
            right_root: right.clone(),
            scan: ScanOptions {
                hash_mode: HashMode::All,
                ..ScanOptions::default()
            },
            include_unchanged: true,
            cache: CacheOptions::default(),
        })
        .unwrap();

        assert_eq!(result.summary.added, 1);
        assert_eq!(result.summary.deleted, 1);
        assert_eq!(result.summary.changed, 1);
        assert_eq!(result.summary.unchanged, 1);

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn unchanged_results_can_be_filtered() {
        let root = test_root("filter");
        let left = root.join("left");
        let right = root.join("right");
        fs::create_dir_all(&left).unwrap();
        fs::create_dir_all(&right).unwrap();
        fs::write(left.join("same.smali"), "same").unwrap();
        fs::write(right.join("same.smali"), "same").unwrap();

        let result = compare_folders(&CompareOptions {
            left_root: left.clone(),
            right_root: right.clone(),
            scan: ScanOptions {
                hash_mode: HashMode::All,
                ..ScanOptions::default()
            },
            include_unchanged: false,
            cache: CacheOptions::default(),
        })
        .unwrap();

        assert_eq!(result.summary.unchanged, 1);
        assert_eq!(result.summary.total_results, 0);
        assert!(result.results.is_empty());

        fs::remove_dir_all(root).unwrap();
    }
}
