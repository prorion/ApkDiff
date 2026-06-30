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

현재 구현 범위:

- left/right 각각 APK 또는 folder를 선택할 수 있다.
- APK 입력은 `run_decompile` 실행 후 output directory를 folder compare 입력으로 사용한다.
- full mode에서는 `apktool` 또는 `apkeditor`를 선택할 수 있다.
- fast smali mode에서는 backend 정책에 따라 `baksmali`가 사용된다.
- resource/assets/debug/jobs/force output 옵션을 GUI에서 설정한다.

남은 범위:

- 장기 작업의 background progress event stream
- 외부 tool process 강제 종료

### 3단계: 상세 diff 워크플로우

- changed smali 파일 선택 시 `compare_smali_files` 호출
- method-level summary 표시
- lazy line diff viewer 연결

현재 구현 범위:

- folder compare 결과에서 양쪽에 존재하는 `.smali` 파일을 선택하면 `compare_smali_files`를 호출한다.
- method-level added/deleted/changed/unchanged summary를 표시한다.
- 변경 method 목록과 left/right line range를 표시한다.
- method row를 선택하면 해당 left/right line range에 대해서만 `compare_line_ranges`를 lazy 호출한다.
- line diff row를 side-by-side로 표시한다.
- parser fallback 사유를 상세 패널과 log에 표시한다.

남은 범위:

- syntax highlighting
- 대형 method 목록 virtualization

## UI 구조

```text
topbar
input row
  left APK/folder picker
  right APK/folder picker
option row
  decompile mode/tool/resources/assets/debug/jobs/force
  hash mode segmented control
  include unchanged checkbox
  compare button
  cancel button
content
  result list with status filter
  detail panel
    summary
    selected item metadata
    smali method-level detail
    lazy line diff viewer
    logs/errors
```

## 상태 모델

```text
AppState
  environment
  leftPath
  rightPath
  leftInputKind
  rightInputKind
  decompileMode
  decompileTool
  decompileOutputRoot
  hashMode
  includeUnchanged
  activeFilter
  compareResult
  selectedPath
  smaliDetail
  lineDiff
  workflowRequestId
  isRunning
  logs
  error
```

## 검증 기준

- 폴더를 선택할 수 있다.
- APK를 선택할 수 있다.
- APK 입력이 포함된 경우 디컴파일 output directory를 비교 입력으로 사용한다.
- 비교 버튼이 left/right path가 있을 때만 활성화된다.
- 비교 결과 summary가 표시된다.
- added/deleted/changed/unchanged filter가 동작한다.
- 결과 항목을 선택하면 상세 metadata가 표시된다.
- 양쪽에 존재하는 `.smali` 파일을 선택하면 method-level summary가 표시된다.
- method row를 선택하면 해당 범위의 line diff가 표시된다.
- 실행 중 취소를 누르면 현재 결과 반영을 중단하고 재실행할 수 있다.
- 마지막 입력 경로와 옵션이 다음 실행 시 복원된다.
- backend error가 화면에 표시된다.
