use std::fs;
use std::path::{Path, PathBuf};

use apkdiff_core::cache::CacheOptions;
use apkdiff_core::folder_compare::{CompareOptions, DiffStatus, HashMode, ScanOptions};
use apkdiff_core::smali_diff::{SmaliCompareOptions, SmaliDiffStatus};

fn test_root(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("apkdiff-e2e-{name}-{}", std::process::id()))
}

fn write_file(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, contents).unwrap();
}

#[test]
fn folder_compare_and_smali_detail_workflow() {
    let root = test_root("compare-workflow");
    let left = root.join("left");
    let right = root.join("right");
    let cache_root = root.join("cache");

    write_file(
        &left.join("smali/com/example/A.smali"),
        ".class public Lcom/example/A;\n.method public a()V\n    return-void\n.end method\n",
    );
    write_file(
        &right.join("smali/com/example/A.smali"),
        ".class public Lcom/example/A;\n.method public a()V\n    const/4 v0, 0x1\n    return-void\n.end method\n",
    );
    write_file(
        &left.join("smali/com/example/Deleted.smali"),
        ".class public LDeleted;\n",
    );
    write_file(
        &right.join("smali/com/example/Added.smali"),
        ".class public LAdded;\n",
    );
    write_file(&left.join("AndroidManifest.xml"), "<manifest />\n");
    write_file(&right.join("AndroidManifest.xml"), "<manifest />\n");

    let compare = apkdiff_core::folder_compare::compare_folders(&CompareOptions {
        left_root: left.clone(),
        right_root: right.clone(),
        scan: ScanOptions {
            include_hidden: true,
            follow_symlinks: false,
            hash_mode: HashMode::All,
        },
        include_unchanged: true,
        cache: CacheOptions {
            enabled: true,
            cache_root: Some(cache_root),
        },
    })
    .unwrap();

    assert_eq!(compare.summary.changed, 1);
    assert_eq!(compare.summary.added, 1);
    assert_eq!(compare.summary.deleted, 1);
    assert!(compare.results.iter().any(|diff| {
        diff.relative_path == "smali/com/example/A.smali" && diff.status == DiffStatus::Changed
    }));
    assert!(compare.results.iter().any(|diff| {
        diff.relative_path == "smali/com/example/Added.smali" && diff.status == DiffStatus::Added
    }));
    assert!(compare.results.iter().any(|diff| {
        diff.relative_path == "smali/com/example/Deleted.smali"
            && diff.status == DiffStatus::Deleted
    }));
    assert!(compare.results.iter().any(|diff| {
        diff.relative_path == "AndroidManifest.xml" && diff.status == DiffStatus::Unchanged
    }));

    let smali = apkdiff_core::smali_diff::compare_smali_files(&SmaliCompareOptions {
        left_path: left.join("smali/com/example/A.smali"),
        right_path: right.join("smali/com/example/A.smali"),
        include_debug_info: false,
    });

    assert!(smali.success);
    assert_eq!(smali.class_status, SmaliDiffStatus::Changed);
    assert_eq!(smali.method_summary.changed, 1);

    fs::remove_dir_all(root).unwrap();
}
