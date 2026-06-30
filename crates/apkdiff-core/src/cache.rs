use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use crate::folder_compare::{
    DirectoryFingerprint, EntryKind, HashMode, Manifest, ScanOptions, scan_manifest,
};
use crate::workspace_root;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CacheOptions {
    pub enabled: bool,
    pub cache_root: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CacheStatus {
    pub root: PathBuf,
    pub exists: bool,
    pub total_bytes: u64,
    pub buckets: Vec<CacheBucketStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CacheBucketStatus {
    pub name: String,
    pub path: PathBuf,
    pub exists: bool,
    pub file_count: usize,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DecompileCacheKey {
    pub key: String,
    pub entries: Vec<DexCacheEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DexCacheEntry {
    pub name: String,
    pub size: u64,
    pub content_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct CachedManifest {
    root: PathBuf,
    scan: ScanOptions,
    validation_entries: Vec<ManifestValidationEntry>,
    manifest: Manifest,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct CachedFingerprints {
    left_root: PathBuf,
    right_root: PathBuf,
    scan: ScanOptions,
    left_signature: String,
    right_signature: String,
    fingerprints: Vec<DirectoryFingerprint>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct ManifestValidationEntry {
    relative_path: String,
    kind: EntryKind,
    size: u64,
    modified_unix_ms: Option<u128>,
}

pub fn default_cache_root() -> PathBuf {
    workspace_root().join(".apkdiff").join("cache")
}

pub fn cache_root(options: &CacheOptions) -> PathBuf {
    options
        .cache_root
        .clone()
        .unwrap_or_else(default_cache_root)
}

pub fn cache_status(root: Option<PathBuf>) -> Result<CacheStatus> {
    let root = root.unwrap_or_else(default_cache_root);
    let buckets = ["decompile", "manifest", "fingerprint", "benchmark"]
        .into_iter()
        .map(|name| bucket_status(name, &root.join(name)))
        .collect::<Result<Vec<_>>>()?;
    let total_bytes = buckets.iter().map(|bucket| bucket.total_bytes).sum();

    Ok(CacheStatus {
        exists: root.exists(),
        root,
        total_bytes,
        buckets,
    })
}

pub fn cleanup_cache(root: Option<PathBuf>) -> Result<CacheStatus> {
    let root = root.unwrap_or_else(default_cache_root);
    if root.exists() {
        fs::remove_dir_all(&root)
            .with_context(|| format!("cache directory 삭제 실패: {}", root.display()))?;
    }
    cache_status(Some(root))
}

pub fn scan_manifest_cached(
    root: &Path,
    scan: &ScanOptions,
    cache: &CacheOptions,
) -> Result<Manifest> {
    if !cache.enabled {
        return scan_manifest(root, scan);
    }

    let canonical_root = dunce::canonicalize(root)
        .with_context(|| format!("cache root 경로 정규화 실패: {}", root.display()))?;
    let path = manifest_cache_path(&canonical_root, scan, cache)?;

    if let Ok(bytes) = fs::read(&path)
        && let Ok(cached) = serde_json::from_slice::<CachedManifest>(&bytes)
        && cached.root == canonical_root
        && cached.scan == *scan
    {
        let validation_manifest = scan_manifest(&canonical_root, &validation_scan_options(scan))?;
        if cached.validation_entries == manifest_validation_entries(&validation_manifest) {
            return Ok(cached.manifest);
        }
    }

    let manifest = scan_manifest(&canonical_root, scan)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("manifest cache directory 생성 실패: {}", parent.display()))?;
    }
    let cached = CachedManifest {
        root: canonical_root,
        scan: scan.clone(),
        validation_entries: manifest_validation_entries(&manifest),
        manifest: manifest.clone(),
    };
    fs::write(&path, serde_json::to_vec_pretty(&cached)?)
        .with_context(|| format!("manifest cache 쓰기 실패: {}", path.display()))?;

    Ok(manifest)
}

pub fn write_fingerprint_cache(
    left: &Manifest,
    right: &Manifest,
    scan: &ScanOptions,
    fingerprints: &[DirectoryFingerprint],
    cache: &CacheOptions,
) -> Result<()> {
    if !cache.enabled {
        return Ok(());
    }

    let left_root = dunce::canonicalize(&left.root)
        .with_context(|| format!("left cache root 경로 정규화 실패: {}", left.root.display()))?;
    let right_root = dunce::canonicalize(&right.root).with_context(|| {
        format!(
            "right cache root 경로 정규화 실패: {}",
            right.root.display()
        )
    })?;
    let left_signature = manifest_signature(left)?;
    let right_signature = manifest_signature(right)?;
    let path = fingerprint_cache_path(&left_root, &right_root, scan, cache)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| {
            format!(
                "fingerprint cache directory 생성 실패: {}",
                parent.display()
            )
        })?;
    }
    let cached = CachedFingerprints {
        left_root,
        right_root,
        scan: scan.clone(),
        left_signature,
        right_signature,
        fingerprints: fingerprints.to_vec(),
    };
    fs::write(&path, serde_json::to_vec_pretty(&cached)?)
        .with_context(|| format!("fingerprint cache 쓰기 실패: {}", path.display()))?;
    Ok(())
}

pub fn read_fingerprint_cache(
    left: &Manifest,
    right: &Manifest,
    scan: &ScanOptions,
    cache: &CacheOptions,
) -> Result<Option<Vec<DirectoryFingerprint>>> {
    if !cache.enabled {
        return Ok(None);
    }

    let left_root = dunce::canonicalize(&left.root)
        .with_context(|| format!("left cache root 경로 정규화 실패: {}", left.root.display()))?;
    let right_root = dunce::canonicalize(&right.root).with_context(|| {
        format!(
            "right cache root 경로 정규화 실패: {}",
            right.root.display()
        )
    })?;
    let left_signature = manifest_signature(left)?;
    let right_signature = manifest_signature(right)?;
    let path = fingerprint_cache_path(&left_root, &right_root, scan, cache)?;

    if let Ok(bytes) = fs::read(&path)
        && let Ok(cached) = serde_json::from_slice::<CachedFingerprints>(&bytes)
        && cached.left_root == left_root
        && cached.right_root == right_root
        && cached.scan == *scan
        && cached.left_signature == left_signature
        && cached.right_signature == right_signature
    {
        return Ok(Some(cached.fingerprints));
    }

    Ok(None)
}

pub fn manifest_signature(manifest: &Manifest) -> Result<String> {
    cache_key(&manifest_signature_entries(manifest))
}

pub fn decompile_cache_key(apk_path: &Path) -> Result<DecompileCacheKey> {
    let file = fs::File::open(apk_path)
        .with_context(|| format!("APK 파일 열기 실패: {}", apk_path.display()))?;
    let mut archive = ZipArchive::new(file)
        .with_context(|| format!("APK zip 구조 읽기 실패: {}", apk_path.display()))?;
    let mut entries = Vec::new();

    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .with_context(|| format!("APK zip entry 읽기 실패: index={index}"))?;
        let name = entry
            .name()
            .with_context(|| format!("APK zip entry 이름 읽기 실패: index={index}"))?;
        if !is_classes_dex(&name) {
            continue;
        }
        let name = name.to_string();

        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .with_context(|| format!("dex entry 읽기 실패: {name}"))?;
        entries.push(DexCacheEntry {
            name,
            size: bytes.len() as u64,
            content_hash: blake3::hash(&bytes).to_hex().to_string(),
        });
    }

    entries.sort_by(|left, right| left.name.cmp(&right.name));
    let key_material = serde_json::to_vec(&entries)?;
    Ok(DecompileCacheKey {
        key: blake3::hash(&key_material).to_hex().to_string(),
        entries,
    })
}

fn bucket_status(name: &str, path: &Path) -> Result<CacheBucketStatus> {
    let mut file_count = 0;
    let mut total_bytes = 0;

    if path.exists() {
        for entry in walkdir::WalkDir::new(path).into_iter() {
            let entry = entry.with_context(|| format!("cache walk 실패: {}", path.display()))?;
            if entry.file_type().is_file() {
                file_count += 1;
                total_bytes += entry.metadata().map(|metadata| metadata.len()).unwrap_or(0);
            }
        }
    }

    Ok(CacheBucketStatus {
        name: name.to_string(),
        path: path.to_path_buf(),
        exists: path.exists(),
        file_count,
        total_bytes,
    })
}

fn manifest_cache_path(root: &Path, scan: &ScanOptions, cache: &CacheOptions) -> Result<PathBuf> {
    Ok(cache_root(cache)
        .join("manifest")
        .join(format!("{}.json", cache_key(&(root, scan))?)))
}

fn fingerprint_cache_path(
    left_root: &Path,
    right_root: &Path,
    scan: &ScanOptions,
    cache: &CacheOptions,
) -> Result<PathBuf> {
    Ok(cache_root(cache).join("fingerprint").join(format!(
        "{}.json",
        cache_key(&(left_root, right_root, scan))?
    )))
}

fn cache_key<T: Serialize>(value: &T) -> Result<String> {
    Ok(blake3::hash(&serde_json::to_vec(value)?)
        .to_hex()
        .to_string())
}

fn is_classes_dex(name: &str) -> bool {
    if name == "classes.dex" {
        return true;
    }
    name.strip_prefix("classes")
        .and_then(|suffix| suffix.strip_suffix(".dex"))
        .is_some_and(|number| !number.is_empty() && number.chars().all(|ch| ch.is_ascii_digit()))
}

fn validation_scan_options(scan: &ScanOptions) -> ScanOptions {
    ScanOptions {
        include_hidden: scan.include_hidden,
        follow_symlinks: scan.follow_symlinks,
        hash_mode: HashMode::Never,
    }
}

fn manifest_validation_entries(manifest: &Manifest) -> Vec<ManifestValidationEntry> {
    let mut entries = manifest
        .entries
        .iter()
        .map(|entry| ManifestValidationEntry {
            relative_path: entry.relative_path.clone(),
            kind: entry.kind,
            size: entry.size,
            modified_unix_ms: entry.modified_unix_ms,
        })
        .collect::<Vec<_>>();
    entries.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    entries
}

fn manifest_signature_entries(manifest: &Manifest) -> Vec<ManifestSignatureEntry> {
    let mut entries = manifest
        .entries
        .iter()
        .map(|entry| ManifestSignatureEntry {
            relative_path: entry.relative_path.clone(),
            kind: entry.kind,
            size: entry.size,
            modified_unix_ms: entry.modified_unix_ms,
            content_hash: entry.content_hash.clone(),
        })
        .collect::<Vec<_>>();
    entries.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    entries
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct ManifestSignatureEntry {
    relative_path: String,
    kind: EntryKind,
    size: u64,
    modified_unix_ms: Option<u128>,
    content_hash: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::folder_compare::{DirectoryFingerprint, HashMode};

    fn test_root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("apkdiff-cache-{name}-{}", std::process::id()))
    }

    #[test]
    fn manifest_cache_round_trip_uses_cached_entry() {
        let root = test_root("manifest");
        let left = root.join("left");
        let cache_root = root.join("cache");
        fs::create_dir_all(&left).unwrap();
        fs::write(left.join("a.smali"), "a").unwrap();

        let scan = ScanOptions {
            hash_mode: HashMode::All,
            ..ScanOptions::default()
        };
        let cache = CacheOptions {
            enabled: true,
            cache_root: Some(cache_root),
        };

        let first = scan_manifest_cached(&left, &scan, &cache).unwrap();
        let second = scan_manifest_cached(&left, &scan, &cache).unwrap();

        assert_eq!(first, second);
        assert!(cache_status(cache.cache_root.clone()).unwrap().total_bytes > 0);

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn manifest_cache_invalidates_when_file_metadata_changes() {
        let root = test_root("manifest-invalidate");
        let left = root.join("left");
        let cache_root = root.join("cache");
        fs::create_dir_all(&left).unwrap();
        fs::write(left.join("a.smali"), "a").unwrap();

        let scan = ScanOptions {
            hash_mode: HashMode::All,
            ..ScanOptions::default()
        };
        let cache = CacheOptions {
            enabled: true,
            cache_root: Some(cache_root),
        };

        let first = scan_manifest_cached(&left, &scan, &cache).unwrap();
        fs::write(left.join("a.smali"), "abcd").unwrap();
        let second = scan_manifest_cached(&left, &scan, &cache).unwrap();

        assert_ne!(first.entries[0].size, second.entries[0].size);
        assert_ne!(
            first.entries[0].content_hash,
            second.entries[0].content_hash
        );

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn fingerprint_cache_round_trip_uses_cached_entry() {
        let root = test_root("fingerprint");
        let left = root.join("left");
        let right = root.join("right");
        let cache_root = root.join("cache");
        fs::create_dir_all(&left).unwrap();
        fs::create_dir_all(&right).unwrap();

        let scan = ScanOptions::default();
        let cache = CacheOptions {
            enabled: true,
            cache_root: Some(cache_root),
        };
        let fingerprints = vec![DirectoryFingerprint {
            relative_path: "smali".to_string(),
            equal: true,
            left_hash: Some("left".to_string()),
            right_hash: Some("left".to_string()),
        }];

        let left_manifest = scan_manifest(&left, &scan).unwrap();
        let right_manifest = scan_manifest(&right, &scan).unwrap();
        write_fingerprint_cache(
            &left_manifest,
            &right_manifest,
            &scan,
            &fingerprints,
            &cache,
        )
        .unwrap();
        let cached = read_fingerprint_cache(&left_manifest, &right_manifest, &scan, &cache)
            .unwrap()
            .unwrap();

        assert_eq!(cached, fingerprints);

        fs::remove_dir_all(root).unwrap();
    }
}
