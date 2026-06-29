# 아키텍처

마지막 갱신: 2026-06-29

## 권장 기술 스택

```text
Desktop GUI: Tauri + React 또는 Svelte
Core engine: Rust
CLI: 같은 core engine을 사용하는 Rust binary
Decompiler orchestration: smali_tools를 호출하는 Rust process wrapper
```

핵심 비교 엔진은 GUI에 의존하지 않아야 한다. GUI는 CLI와 같은 core API를 Tauri command를 통해 호출한다.

## 상위 컴포넌트

```text
app/
  frontend UI
  Tauri command bindings

crates/apkdiff-core/
  decompile orchestration
  manifest indexing
  hashing and fingerprints
  folder comparison
  smali structure parsing
  lazy line diff
  cache management

crates/apkdiff-cli/
  command-line access to core features

smali_tools/
  bundled external APK/smali tools
```

scaffold 과정에서 폴더명은 조정될 수 있지만, GUI/CLI/core의 분리는 유지한다.

## 디컴파일 파이프라인

```text
Input APK A / APK B
  -> decompile mode 선택
  -> decompile tool 선택
  -> 비교 가능한 output directory 생성
  -> manifest 생성
  -> compare
```

### 전체 디컴파일 모드

기본 동작이다.

도구 옵션:

- `apktool`
- `apkeditor`

목적:

- smali와 resource-level output을 모두 포함
- APK 전체 리뷰에 적합

### 빠른 smali-only 모드

목적:

- resources와 assets 생략
- `classes*.dex` -> smali에 집중
- 대형 APK에서 속도 우선

예상 경로:

```text
APK zip entries
  -> classes.dex, classes2.dex, ...
  -> baksmali disassemble
  -> smali/, smali_classes2/, ...
```

## 비교 파이프라인

```text
Decompiled output A / B
  -> directory walk
  -> normalized relative paths
  -> sorted manifests
  -> two-pointer path comparison
  -> metadata/hash classification
  -> directory Merkle fingerprints
  -> smali block fingerprints
  -> lazy detailed diff
```

## 데이터 모델 초안

```text
CompareSession
  left input
  right input
  decompile options
  manifest summaries
  compare result index

FileEntry
  relative path
  absolute path
  size
  modified time
  content hash
  kind

DirectoryFingerprint
  relative path
  child fingerprints
  aggregate hash

SmaliClassFingerprint
  relative path
  class header hash
  field hashes
  method signature -> method body hash

DiffStatus
  unchanged
  changed
  added
  deleted
  moved_or_renamed_candidate
  error
```

## 성능 원칙

- 상세 file diff보다 folder-level 결과를 먼저 보여준다.
- metadata와 cache로 충분하면 파일 내용을 읽지 않는다.
- 필요한 경우에만 content hash를 계산한다.
- APK/dex identity와 decompile option 기준으로 decompile output을 캐시한다.
- manifest와 fingerprint를 캐시한다.
- directory traversal과 hashing은 병렬화한다.
- GUI의 대형 결과 목록은 virtualized list로 처리한다.

## 캐시 전략 초안

반복 비교와 대형 APK 처리를 위해 decompile, manifest, fingerprint를 분리해서 캐시한다.

### Decompile Cache

APK 전체 파일명만 cache key로 쓰지 않는다. 같은 APK가 다른 경로에 있거나 파일명이 바뀌어도 dex가 같으면 재사용 가능해야 한다.

예상 key 요소:

- APK absolute path
- APK size
- APK modified time
- `classes*.dex` entry name
- `classes*.dex` CRC
- `classes*.dex` compressed size
- `classes*.dex` uncompressed size
- decompile tool
- decompile mode
- decompile option hash

smali-only fast mode에서는 `classes*.dex` 단위 cache 재사용을 우선 검토한다.

### Manifest Cache

비교 root와 scan option이 같고 파일 metadata가 변하지 않았다면 manifest를 재사용한다.

Manifest에는 최소한 다음 값을 둔다.

- normalized relative path
- file size
- modified time
- file kind
- optional content hash

### Fingerprint Cache

파일 content hash, directory Merkle fingerprint, smali method fingerprint는 별도 cache로 둔다.

hash가 필요한 시점:

1. path가 양쪽에 모두 존재한다.
2. file size 또는 metadata만으로 unchanged 판정이 불충분하다.
3. 이전 cache가 없거나 invalid 상태다.

## Smali-aware 비교 전략

변경된 smali 파일은 바로 전체 line diff로 보내지 않는다.

1. `.class`, `.super`, `.source` 등 header block fingerprint 생성
2. `.field` block fingerprint 생성
3. `.method`부터 `.end method`까지 method block 추출
4. method signature를 key로 body fingerprint 비교
5. added/deleted/changed/unchanged method 분류
6. 사용자가 열어본 changed method 또는 selected file만 line diff 계산

이 방식은 큰 smali 파일에서 일부 method만 바뀐 경우를 빠르게 처리하기 위한 기본 전략이다.

## Line Diff 전략

초기 구현은 안정적인 라이브러리를 사용한다. 대형 smali 파일에는 반복 라인이 많으므로, 가능하면 Myers만 고정하지 않고 Histogram 또는 Patience 계열 알고리즘도 선택 가능하게 둔다.

초기 화면에서는 line diff 결과가 아니라 changed file/method summary를 먼저 보여준다.

## GUI 원칙

- 첫 화면은 marketing page가 아니라 비교 작업 공간이어야 한다.
- 디컴파일 옵션을 명확히 노출한다.
  - tool: `apktool` 또는 `apkeditor`
  - mode: full 또는 smali-only fast
  - resource 포함/제외
  - debug info 처리
  - job/thread count
- Beyond Compare 스타일 layout을 따른다.
  - left/right input
  - filter toolbar
  - folder tree 또는 grouped file list
  - details panel
  - lazy file diff viewer
