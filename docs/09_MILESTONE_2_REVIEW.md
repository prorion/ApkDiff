# Milestone 2 완료 검토

검토일: 2026-06-29

## 완료 범위

- `smali_tools/`의 주요 도구 감지
- `apktool` full decompile command plan/execute
- `apkeditor` full decompile command plan/execute
- `baksmali` fast smali-only command plan/execute
- `classes*.dex` zip entry 탐색
- output directory 정규화와 force 처리
- command stdout/stderr/exit status/duration 수집
- 실패 힌트 생성
- CLI `decompile` 명령
- Tauri backend `decompile_plan`, `run_decompile` command
- progress event model 문서화

## 검증 내용

실행한 검증:

```powershell
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
npm run typecheck
npm run build
```

추가 확인:

- `apktool` full mode dry-run
- `apkeditor` full mode dry-run
- `baksmali` fast smali-only dry-run
- invalid APK 입력 시 실패 로그와 exit code 수집

## 남은 리스크

- 실제 APK fixture가 아직 없어 성공 디컴파일 end-to-end 검증은 수행하지 못했다.
- `apkeditor`는 `apktool`처럼 resource/assets 제외 옵션이 직접 대응되지 않아 경고로 처리한다.
- GUI에서 background task 취소 버튼과 streaming progress 표시는 Milestone 5 범위로 남긴다.
- `baksmali` 입력 형식 `<apk>/classesN.dex`는 도구 help 기준으로 구현했으며, 실제 APK fixture로 재확인해야 한다.

## 다음 마일스톤 진입 조건

Milestone 3로 넘어가도 된다. 다음 작업은 디컴파일 output 또는 기존 폴더를 대상으로 manifest indexing과 sorted path comparison을 구현하는 것이다.

