# 작업 히스토리

## 2026-06-29

- repository가 초기화되어 있고 clean 상태임을 확인했다.
- local tool directory에 APK/smali 관련 도구가 있음을 확인했다.
- 설계 우선 문서 구조를 만들었다.
- 프로젝트 개요, 아키텍처, 로드맵, 의사결정 기록, 용어집, 개발 규칙, agent 작업 규칙을 작성했다.
- 사용자가 한글 문서를 선호함을 반영해 모든 프로젝트 문서를 한글 기준으로 전환했다.
- 대화에서 정한 cache, smali method fingerprint, lazy diff 전략이 문서에 반영되어 있는지 점검하고 부족한 세부 사항을 보강했다.
- 작업 단위 완료 시 commit하고, commit message는 한글로 간단명료하게 작성하며 trailer를 붙이지 않는 규칙을 추가했다.
- 1차 완성 기준으로 로드맵을 재검토하고, 취소/진행률/설정 저장/fixture/packaging/라이선스 고지 등 누락된 품질 항목을 보강했다.
- Rust workspace, core crate, CLI crate, Tauri GUI app 기반 scaffold를 추가했다.
- core의 환경/도구 감지 API를 CLI와 GUI에서 함께 호출하는 구조를 만들었다.
- `cargo test`, `cargo run -p apkdiff-cli -- env`, `cargo fmt --all -- --check`, `npm run build`로 기반 scaffold를 검증했다.
- `cargo clippy --all-targets -- -D warnings`, `npm run typecheck`, `npm run tauri:build -- --debug` 검증을 추가로 수행했다.
- Milestone 2 구현 전에 디컴파일 오케스트레이션의 옵션, command mapping, 결과, progress event, 실패 힌트 모델을 문서화했다.
- `apktool`, `apkeditor`, `baksmali` command plan과 실행 wrapper를 core에 구현했다.
- CLI `decompile` 명령을 추가하고 dry-run/실행 JSON 출력을 지원했다.
- Tauri backend에 `decompile_plan`, `run_decompile` command를 추가했다.
- invalid APK 실행으로 실패 로그, exit code, failure hint 수집 경로를 검증했다.
- 더미 APK zip으로 fast smali-only dry-run에서 `classes.dex`, `classes2.dex` command 생성 경로를 검증했다.
- Milestone 2 완료 검토 문서를 작성했다.
- Milestone 3 구현 전에 빠른 폴더 비교의 manifest, hash policy, directory fingerprint, rename/move 후보, symlink/hidden/binary 정책을 문서화했다.
- folder compare core 모듈을 추가해 manifest scan, sorted two-pointer compare, metadata/hash 판정, directory fingerprint, summary를 구현했다.
- CLI `compare` 명령과 Tauri backend `compare_folders` command를 추가했다.
- 작은 폴더 fixture로 added/deleted/changed/unchanged summary를 검증했다.
- Milestone 4 구현 전에 smali block model, parsing rule, debug info normalization, fallback 정책을 문서화했다.
- smali-aware diff core 모듈을 추가해 header/field/method parsing, method fingerprint, method-level added/deleted/changed/unchanged 분류를 구현했다.
- debug info line 제외 옵션과 malformed smali fallback 결과를 구현했다.
- CLI `smali-diff` 명령과 Tauri backend `compare_smali_files` command를 추가했다.
- 작은 smali fixture로 method-level summary와 line range를 검증했다.
- Milestone 5 구현 전에 GUI 비교 워크플로우를 폴더 비교, APK/decompile, 상세 diff 단계로 나누어 문서화했다.
- Tauri dialog plugin을 연결하고 left/right folder 선택 UI를 추가했다.
- GUI에서 hash policy, unchanged 포함 여부를 설정해 `compare_folders` backend command를 호출하도록 연결했다.
- compare summary, 상태 filter, 결과 목록, 선택 항목 metadata, log/error panel을 추가했다.
- 일반 브라우저 preview에서는 Tauri command를 호출하지 않도록 fallback을 추가해 GUI 레이아웃 검증이 가능하게 했다.
- Milestone 5의 현재 완료 범위를 folder compare workflow로 한정해 로드맵과 검토 문서에 기록했다.
