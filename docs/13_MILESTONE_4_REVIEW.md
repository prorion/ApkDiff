# Milestone 4 완료 검토

검토일: 2026-06-30

## 완료 범위

- smali file parsing
- header/field/method block 분리
- method signature 기준 fingerprint
- added/deleted/changed/unchanged method 분류
- method line range 제공
- debug info line 제외 옵션
- malformed smali fallback result
- CLI `smali-diff` 명령
- Tauri backend `compare_smali_files` command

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

- 작은 smali fixture로 added/deleted/changed method summary 확인
- `--ignore-debug-info`
- malformed method fallback

## 남은 리스크

- `.field` annotation block은 아직 field line 중심 fingerprint로 처리한다.
- method signature가 동일하게 중복되는 비정상 smali에 대한 별도 충돌 표현은 없다.
- 실제 line diff 계산과 viewer는 아직 없다.
- 실제 대형 smali output 기준 성능 측정은 아직 수행하지 않았다.

## 다음 마일스톤 진입 조건

Milestone 5로 넘어가도 된다. 다음 작업은 GUI에서 left/right 입력 선택, 옵션 제어, decompile/compare 실행, 결과 목록, smali summary 표시를 실제 워크플로우로 연결하는 것이다.
