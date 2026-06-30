# 1차 릴리스 안정화 검토

검토일: 2026-06-30

## 범위

Milestone 7은 사용자가 README만 보고 GUI 또는 CLI로 APK 비교 흐름을 실행할 수 있게 만드는 마감 단계다.

이번 단계에서 정리한 항목:

- Windows 실행 파일 빌드 확인
- Linux 빌드 검증용 CI workflow 추가
- smoke test checklist 작성
- fixture 기반 end-to-end test 추가
- README 설치/실행/비교 방법 정리
- known limitations 문서화
- crash/error report 수집 방식 결정
- bundled tool 고지 문서화

## Packaging 상태

현재 `app/src-tauri/tauri.conf.json`의 `bundle.active`는 `false`다. 따라서 1차 산출물은 installer가 아니라 실행 파일이다.

- Windows: `npm run tauri:build -- --debug`로 `target/release/apkdiff-app.exe` 생성을 확인한다.
- Linux: 로컬 Windows 환경에서는 직접 실행하지 않는다. `.github/workflows/ci.yml`의 `tauri-linux` job에서 Ubuntu runner 기준으로 검증한다.

Installer가 필요해지는 시점에는 `bundle.active=true`로 전환하고 Windows installer, Linux AppImage/deb/rpm target을 별도 마일스톤으로 검증한다.

## 자체 코드 검수

- 설계 경계: 릴리스 안정화 단계에서는 core 알고리즘을 변경하지 않고, fixture test와 문서/CI를 보강했다.
- 오류 처리: README와 known limitations에 실패 시 확인할 로그, cache cleanup, 디컴파일 도구 선택 기준을 명시했다.
- 성능: cache/benchmark 사용법을 smoke checklist에 포함했다.
- 테스트: core integration test로 folder compare와 smali detail diff 흐름을 고정했다.
- Cross-platform: 로컬 Windows 빌드와 Linux CI build 경로를 분리해 기록했다.

## 검증

이 단계의 검증 기준:

- `cargo fmt --all -- --check`
- `cargo test`
- `cargo clippy --all-targets -- -D warnings`
- `npm run build`
- `npm run tauri:build -- --debug`
- CLI smoke: `cache-status`
- CLI smoke: `bench-compare --use-cache`
