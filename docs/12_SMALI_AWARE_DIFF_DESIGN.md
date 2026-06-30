# Smali-aware Diff 설계

마지막 갱신: 2026-06-30

## 목적

Milestone 4의 목적은 changed smali 파일을 전체 line diff로 보내기 전에 구조 단위로 비교하는 것이다. 큰 smali 파일에서 일부 method만 변경된 경우를 빠르게 파악하고, 이후 lazy line diff 대상 범위를 줄인다.

## 범위

포함:

- smali file parsing
- header/field/method block 분리
- method signature 기준 fingerprint
- added/deleted/changed/unchanged method 분류
- parser 실패 시 file-level fallback 정보 반환
- CLI와 Tauri backend command

제외:

- full line diff viewer
- syntax highlighting
- GUI method tree
- semantic bytecode analysis

## Block Model

```text
SmaliFile
  header_lines
  fields: Vec<SmaliBlock>
  methods: Vec<SmaliMethodBlock>
  trailing_lines

SmaliMethodBlock
  signature
  start_line
  end_line
  normalized_hash
  raw_hash
```

line number는 1-based로 둔다.

## Parsing Rules

- `.method` line부터 `.end method` line까지 method block으로 본다.
- `.field` line은 field block으로 본다. field annotation이 이어지는 경우는 초기 구현에서 field line 중심 fingerprint로 처리한다.
- method 밖의 나머지 line은 header/trailing으로 합쳐 class-level fingerprint에 반영한다.
- 중첩 method는 malformed로 간주한다.
- `.end method` 없이 파일이 끝나면 malformed로 간주하고 fallback한다.

## Normalization

diff noise를 줄이기 위해 선택적으로 debug info line을 제외한다.

debug info line:

- `.line`
- `.local`
- `.end local`
- `.restart local`
- `.prologue`
- `.epilogue`
- `.param`

기본값은 debug info 포함이다. 사용자가 noise를 줄이고 싶을 때 제외한다.

## Compare Result

```text
SmaliCompareResult
  success
  fallback_reason
  class_status
  method_summary
  methods

MethodDiff
  signature
  status
  left_range
  right_range
```

## Fallback

parser가 실패해도 오류로 중단하지 않는다.

fallback 상황:

- method block 중첩
- `.end method` 누락
- 파일 읽기 실패
- UTF-8 decoding 실패

fallback 시 `success=false`와 `fallback_reason`을 반환하고, 상위 compare 단계는 기존 file-level diff로 처리할 수 있다.

