# Smoke Test Checklist

마지막 갱신: 2026-06-30

## 공통 준비

- Rust toolchain 설치
- Node.js와 npm 설치
- Java runtime 설치
- `smali_tools/` 아래 `apktool.jar`, `apkeditor_148.jar`, `baksmali.jar` 등 도구 존재 확인
- 의존성 설치:

```powershell
cd app
npm ci
```

## Core와 CLI

```powershell
cargo fmt --all -- --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo run -p apkdiff-cli -- env
```

## GUI 빌드

```powershell
cd app
npm run build
npm run tauri:build -- --debug
```

Windows 산출물:

```text
target/release/apkdiff-app.exe
```

## CLI 비교 Smoke

디컴파일 없이 이미 풀린 폴더를 비교한다.

```powershell
cargo run -p apkdiff-cli -- compare --left path\left --right path\right --summary-only --use-cache
```

성능 측정:

```powershell
cargo run -p apkdiff-cli -- bench-compare --left path\left --right path\right --iterations 3 --hash-mode changed-candidates --use-cache
```

cache 상태:

```powershell
cargo run -p apkdiff-cli -- cache-status
```

## GUI APK 비교 Smoke

1. `cd app`
2. `npm run tauri:dev`
3. Left와 Right에 APK 파일을 선택한다.
4. Decompile mode를 선택한다.
   - 리소스 포함 전체 비교: `full`
   - smali 빠른 비교: `fast-smali`
5. Tool을 선택한다.
   - 기본: `apktool`
   - apktool 실패 케이스: `apkeditor`
6. 비교를 실행한다.
7. 결과 목록에서 changed smali 파일을 선택한다.
8. method diff와 lazy line diff가 필요한 시점에만 계산되는지 확인한다.
9. 진단 패널에서 cache 상태를 확인하고 cache cleanup을 한 번 실행한다.

## 실패 시 수집할 정보

- OS와 버전
- Java version
- `cargo run -p apkdiff-cli -- env` 출력
- GUI 로그 패널 내용
- 실패한 APK의 파일명과 크기
- 선택한 decompile mode와 tool
- `.apkdiff/cache` 정리 후 재시도 여부
