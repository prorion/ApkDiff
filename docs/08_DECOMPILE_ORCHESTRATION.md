# 디컴파일 오케스트레이션 설계

마지막 갱신: 2026-06-29

## 목적

Milestone 2의 목적은 `smali_tools/` 아래 외부 도구를 일관된 Rust API로 호출하고, CLI와 GUI가 같은 결과 구조를 소비하게 만드는 것이다.

## 범위

포함:

- `apktool` 전체 디컴파일 wrapper
- `apkeditor` 전체 디컴파일 wrapper
- `baksmali` 기반 빠른 smali-only 모드
- command dry-run
- stdout/stderr/exit status 수집
- 실패 원인 hint
- progress event model 초안

제외:

- GUI 파일 선택 UX
- 장기 작업의 실제 UI 취소 버튼
- decompile cache
- compare 실행

## 옵션 모델

```text
DecompileOptions
  input_apk
  output_dir
  mode: full | fast_smali
  tool: apktool | apkeditor
  include_resources
  include_assets
  include_debug_info
  jobs
  force
```

`fast_smali` 모드는 tool 선택과 무관하게 `baksmali`를 사용한다.

## Command Mapping

### apktool full

```text
java -jar smali_tools/apktool.jar d <input.apk> --output <output_dir>
```

옵션:

- `force` -> `--force`
- `jobs` -> `--jobs <n>`
- `include_resources=false` -> `--no-res`
- `include_assets=false` -> `--no-assets`
- `include_debug_info=false` -> `--no-debug-info`

### apkeditor full

```text
java -jar smali_tools/apkeditor_148.jar d -i <input.apk> -o <output_dir>
```

옵션:

- `force` -> `-f`
- `include_debug_info=false` -> `-no-dex-debug`

`apkeditor`는 resource 제외와 asset 제외가 `apktool`처럼 직접 대응되지 않는다. full mode 대체 도구로 우선 제공하고, resource-only/custom decode는 이후 실제 샘플 APK로 검증하며 확장한다.

### baksmali fast_smali

APK 내부의 `classes.dex`, `classes2.dex` 등을 찾아 각각 disassemble한다.

```text
java -jar smali_tools/baksmali.jar disassemble <apk>/classes.dex -o <output_dir>/smali
java -jar smali_tools/baksmali.jar disassemble <apk>/classes2.dex -o <output_dir>/smali_classes2
```

옵션:

- `jobs` -> `--jobs <n>`
- `include_debug_info=false` -> `--debug-info=false`

## 결과 모델

```text
DecompileResult
  success
  mode
  tool
  output_dir
  commands
  logs
  duration_ms
  failure_hint
```

각 command는 program, args, stdout, stderr, exit_code, duration_ms를 보관한다.

## Progress Event Model 초안

```text
DecompileEvent
  started
  command_started
  command_finished
  finished
  failed
  cancelled
```

현재 구현은 synchronous 실행 후 collected log를 반환한다. GUI에서 long-running task와 cancel button을 붙일 때 이 event model을 stream으로 확장한다.

## 실패 힌트 정책

- Java 실행 실패: Java runtime 확인
- tool jar 없음: `smali_tools/` 경로와 파일 확인
- input APK 없음: 입력 경로 확인
- output directory 충돌: `force` 사용 또는 다른 output 선택
- stderr에 `OutOfMemoryError`: Java heap 또는 `apkeditor -load-dex` 조정 검토
- stderr에 resource decode 오류: `apktool --no-res` 또는 smali-only mode 권장

