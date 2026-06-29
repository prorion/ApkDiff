# 빠른 폴더 비교 설계

마지막 갱신: 2026-06-29

## 목적

Milestone 3의 목적은 디컴파일 output 또는 기존 폴더를 빠르게 스캔하고, 모든 line diff 없이 added/deleted/changed/unchanged를 분류하는 것이다.

## 범위

포함:

- normalized relative path indexing
- sorted manifest
- two-pointer path comparison
- file metadata comparison
- optional content hash
- directory Merkle fingerprint
- compare summary
- status filter model

제외:

- line-level diff
- smali method-level diff
- persistent manifest cache
- rename/move 확정 판정

## Scan Options

```text
ScanOptions
  include_hidden
  follow_symlinks
  hash_mode: never | changed_candidates | all
```

초기 기본값:

- hidden file 포함
- symlink는 따라가지 않음
- hash는 changed candidate에만 계산

## File Manifest

```text
Manifest
  root
  entries: Vec<FileEntry>

FileEntry
  relative_path
  absolute_path
  size
  modified_unix_ms
  kind: file | directory | symlink | other
  content_hash
```

상대 경로는 `/` separator로 정규화한다. Windows에서도 내부 비교는 `/` 기준으로 수행한다.

## Compare Pipeline

```text
left manifest
right manifest
  -> entries를 relative_path 기준 정렬
  -> two-pointer merge
  -> path가 한쪽에만 있으면 added/deleted
  -> 양쪽에 있으면 kind/size/metadata/hash로 changed/unchanged 판정
  -> directory fingerprint로 subtree summary 생성
```

## Hash Policy

- `never`: path/kind/size/modified time만 사용
- `changed_candidates`: size 또는 modified time이 다를 때만 content hash 계산
- `all`: 모든 file content hash 계산

기본값은 `changed_candidates`다. 같은 크기지만 내용이 바뀐 파일을 잡고 싶으면 `all`을 사용한다.

## Directory Fingerprint

directory fingerprint는 child relative path, kind, size, content hash 또는 metadata로 계산한다.

초기 구현은 persistent cache 없이 한 번의 compare result 안에서만 사용한다. 이후 Milestone 6에서 cache로 확장한다.

동일 경로의 directory 자체는 양쪽에 존재하면 unchanged로 분류한다. 하위 변경 여부는 child file result와 directory fingerprint에서 표현한다.

## Rename/Move 정책

초기 구현에서는 rename/move를 확정 판정하지 않는다.

대신 deleted file과 added file 중 size/hash가 같은 항목을 `moved_or_renamed_candidate`로 별도 후보 목록에 노출할 수 있게 데이터 구조를 둔다. GUI에서 확정 표현은 이후 샘플과 UX 검토 후 결정한다.

## Symlink/Hidden/Binary 정책

- symlink는 기본적으로 follow하지 않고 `symlink` kind로 기록한다.
- hidden file은 기본 포함한다. Android 디컴파일 output에는 `.yml`, `.cache`류가 의미를 가질 수 있다.
- binary file도 manifest에는 포함한다. line diff 대상 여부는 이후 상세 diff 단계에서 판단한다.

## CLI

```powershell
cargo run -p apkdiff-cli -- compare --left path\a --right path\b
```

기본 출력은 summary JSON이다. `--include-unchanged`를 주면 unchanged 항목도 results에 포함한다.
