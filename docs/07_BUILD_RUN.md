# 빌드와 실행

마지막 갱신: 2026-06-30

## 필요 도구

- Rust toolchain
- Node.js와 npm
- Java runtime

## 의존성 설치

```powershell
cd app
npm ci
```

## Core/CLI 확인

```powershell
cargo test
cargo run -p apkdiff-cli -- env
```

`apkdiff-cli env`는 workspace, `smali_tools/` 경로, 주요 도구 감지 상태를 JSON으로 출력한다.

## 디컴파일 CLI

명령 실행 계획만 확인:

```powershell
cargo run -p apkdiff-cli -- decompile --input path\left.apk --output .apkdiff\left --mode full --tool apktool --force --dry-run
```

실제 실행:

```powershell
cargo run -p apkdiff-cli -- decompile --input path\left.apk --output .apkdiff\left --mode full --tool apktool --force
```

빠른 smali-only 모드:

```powershell
cargo run -p apkdiff-cli -- decompile --input path\left.apk --output .apkdiff\left-smali --mode fast-smali --force --no-debug-info
```

## 폴더 비교 CLI

summary만 확인:

```powershell
cargo run -p apkdiff-cli -- compare --left path\left --right path\right --summary-only --use-cache
```

hash를 모든 파일에 계산하고 unchanged도 결과에 포함:

```powershell
cargo run -p apkdiff-cli -- compare --left path\left --right path\right --hash-mode all --include-unchanged
```

## Smali-aware Diff CLI

```powershell
cargo run -p apkdiff-cli -- smali-diff --left path\left.smali --right path\right.smali
```

debug info line을 제외:

```powershell
cargo run -p apkdiff-cli -- smali-diff --left path\left.smali --right path\right.smali --ignore-debug-info
```

## GUI 개발 실행

```powershell
cd app
npm run tauri:dev
```

GUI는 APK/폴더 입력 선택, decompile mode/tool 선택, 비교 실행, 결과 filtering, smali method diff, lazy line diff, cache 진단 패널을 제공한다.

## Frontend 단독 빌드

```powershell
cd app
npm run build
```

## Tauri 빌드 확인

```powershell
cd app
npm run tauri:build -- --debug
```

현재 `bundle.active`는 `false`이므로 installer packaging이 아니라 실행 파일 빌드 확인에 초점을 둔다.

Windows 실행 파일:

```text
target/release/apkdiff-app.exe
```
