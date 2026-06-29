# Milestone 3 완료 검토

검토일: 2026-06-29

## 완료 범위

- directory scan과 normalized relative path 생성
- sorted manifest와 two-pointer path comparison
- file metadata 기반 changed/unchanged 판정
- BLAKE3 content hash
- hash mode: `never`, `changed_candidates`, `all`
- directory fingerprint 생성
- added/deleted/changed/unchanged summary
- unchanged result filtering
- rename/move candidate 초안
- CLI `compare` 명령
- Tauri backend `compare_folders` command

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

- 작은 폴더 fixture로 added/deleted/changed/unchanged summary 확인
- `--hash-mode all`
- `--include-unchanged`
- `--summary-only`

## 남은 리스크

- Windows hidden attribute는 아직 별도 처리하지 않고 dotfile 기준만 적용한다.
- persistent manifest/fingerprint cache는 아직 없다.
- rename/move는 후보 목록이며 확정 상태로 결과에 섞지 않는다.
- 대형 실제 APK decompile output 기준 성능 측정은 아직 수행하지 않았다.

## 다음 마일스톤 진입 조건

Milestone 4로 넘어가도 된다. 다음 작업은 changed smali 파일을 method block 단위로 parsing/fingerprint하여 전체 line diff 전에 method-level 변경을 보여주는 것이다.
