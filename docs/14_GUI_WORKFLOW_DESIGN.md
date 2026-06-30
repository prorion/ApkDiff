# GUI 비교 워크플로우 설계

마지막 갱신: 2026-06-30

## 목적

Milestone 5의 목적은 core에 구현된 decompile, folder compare, smali-aware diff 기능을 GUI에서 실제 작업 흐름으로 연결하는 것이다.

## 단계적 구현

### 1단계: 폴더 비교 워크플로우

이번 작업 단위의 범위:

- left/right folder 선택
- hash mode 선택
- unchanged 포함 여부 선택
- `compare_folders` backend command 호출
- summary 표시
- filter 가능한 결과 목록 표시
- 선택한 결과의 기본 metadata 표시
- error/log panel 표시

제외:

- APK 선택 후 decompile 자동 실행
- background cancel
- smali method detail panel
- line diff viewer
- 설정 저장

### 2단계: APK/decompile 워크플로우

- APK file 선택
- decompile tool/mode option 연결
- decompile 실행과 log 표시
- decompile output을 compare input으로 자동 연결

### 3단계: 상세 diff 워크플로우

- changed smali 파일 선택 시 `compare_smali_files` 호출
- method-level summary 표시
- lazy line diff viewer 연결

## UI 구조

```text
topbar
input row
  left folder picker
  right folder picker
option row
  hash mode segmented control
  include unchanged checkbox
  compare button
content
  result list with status filter
  detail panel
    summary
    selected item metadata
    logs/errors
```

## 상태 모델

```text
AppState
  environment
  leftPath
  rightPath
  hashMode
  includeUnchanged
  activeFilter
  compareResult
  selectedPath
  isRunning
  logs
  error
```

## 검증 기준

- 폴더를 선택할 수 있다.
- 비교 버튼이 left/right path가 있을 때만 활성화된다.
- 비교 결과 summary가 표시된다.
- added/deleted/changed/unchanged filter가 동작한다.
- 결과 항목을 선택하면 상세 metadata가 표시된다.
- backend error가 화면에 표시된다.

