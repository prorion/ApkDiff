# ApkDiff

ApkDiff는 APK 디컴파일 결과를 빠르게 비교하기 위한 Windows/Linux 데스크톱 앱입니다. 특히 대형 Android 앱에서 생성되는 수만 개의 smali/resource 파일을 Beyond Compare 5의 folder compare처럼 빠르게 훑고, 필요한 파일만 깊게 diff하는 것을 목표로 합니다.

## 빠른 시작

필요 도구:

- Rust toolchain
- Node.js와 npm
- Java runtime

의존성 설치:

```powershell
cd app
npm ci
```

GUI 개발 실행:

```powershell
cd app
npm run tauri:dev
```

GUI 빌드:

```powershell
cd app
npm run tauri:build -- --debug
```

Windows 실행 파일은 `target/release/apkdiff-app.exe`에 생성됩니다. 현재 1차 버전은 installer bundle이 아니라 실행 파일 빌드 확인을 기준으로 합니다.

## GUI 비교 흐름

1. Left와 Right에 APK 파일 또는 이미 디컴파일된 폴더를 선택합니다.
2. APK를 선택한 경우 decompile mode를 선택합니다.
   - `full`: smali와 resource를 함께 비교
   - `fast-smali`: resource를 제외하고 smali 중심으로 빠르게 비교
3. Decompile tool을 선택합니다.
   - 기본은 `apktool`
   - apktool 실패 케이스는 `apkeditor` 재시도
4. 비교를 실행합니다.
5. 결과 목록에서 changed smali 파일을 선택해 method diff와 line diff를 확인합니다.
6. 진단 패널에서 cache 상태를 확인하거나 cleanup할 수 있습니다.

## CLI 예시

디컴파일 실행 계획 확인:

```powershell
cargo run -p apkdiff-cli -- decompile --input path\left.apk --output .apkdiff\left --mode full --tool apktool --force --dry-run
```

이미 풀린 폴더 비교:

```powershell
cargo run -p apkdiff-cli -- compare --left path\left --right path\right --summary-only --use-cache
```

성능 측정:

```powershell
cargo run -p apkdiff-cli -- bench-compare --left path\left --right path\right --iterations 3 --use-cache
```

cache 상태 확인:

```powershell
cargo run -p apkdiff-cli -- cache-status
```

## 문서

- [프로젝트 개요](docs/00_PROJECT_BRIEF.md)
- [아키텍처](docs/01_ARCHITECTURE.md)
- [로드맵](docs/02_ROADMAP.md)
- [개발 규칙](docs/05_DEVELOPMENT_RULES.md)
- [작업 히스토리](docs/06_WORKLOG.md)
- [빌드와 실행](docs/07_BUILD_RUN.md)
- [디컴파일 오케스트레이션 설계](docs/08_DECOMPILE_ORCHESTRATION.md)
- [Milestone 2 완료 검토](docs/09_MILESTONE_2_REVIEW.md)
- [빠른 폴더 비교 설계](docs/10_FOLDER_COMPARE_DESIGN.md)
- [Milestone 3 완료 검토](docs/11_MILESTONE_3_REVIEW.md)
- [Smali-aware Diff 설계](docs/12_SMALI_AWARE_DIFF_DESIGN.md)
- [Milestone 4 완료 검토](docs/13_MILESTONE_4_REVIEW.md)
- [GUI 비교 워크플로우 설계](docs/14_GUI_WORKFLOW_DESIGN.md)
- [GUI 폴더 비교 검토](docs/15_GUI_FOLDER_COMPARE_REVIEW.md)
- [GUI APK 디컴파일 연결 검토](docs/16_GUI_APK_DECOMPILE_REVIEW.md)
- [GUI Smali 상세 Diff 검토](docs/17_GUI_SMALI_DETAIL_REVIEW.md)
- [GUI Lazy Line Diff 검토](docs/18_GUI_LINE_DIFF_REVIEW.md)
- [GUI 잔여 워크플로우 검토](docs/19_GUI_WORKFLOW_COMPLETION_REVIEW.md)
- [Cache와 Scale 검토](docs/20_CACHE_SCALE_REVIEW.md)
- [1차 릴리스 안정화 검토](docs/21_RELEASE_STABILIZATION.md)
- [Smoke Test Checklist](docs/22_SMOKE_TEST_CHECKLIST.md)
- [Known Limitations](docs/23_KNOWN_LIMITATIONS.md)
- [Bundled Tool Notice](docs/24_THIRD_PARTY_TOOLS_NOTICE.md)
