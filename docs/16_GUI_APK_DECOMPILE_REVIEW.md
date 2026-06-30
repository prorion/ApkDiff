# GUI APK 디컴파일 연결 검토

검토일: 2026-06-30

## 범위

Milestone 5 중 APK 입력과 디컴파일 연결 workflow를 구현했다.

포함한 기능:

- left/right 입력을 APK 또는 folder로 선택
- APK 파일 선택 dialog
- decompile output root 선택
- decompile mode 선택: full, fast smali
- full mode decompile tool 선택: apktool, apkeditor
- resource/assets/debug 포함 여부 선택
- jobs 입력
- output directory force overwrite 선택
- APK 입력이 포함된 경우 `run_decompile` 실행 후 output directory를 `compare_folders` 입력으로 자동 연결
- decompile log를 GUI log panel에 표시

## 구현 점검

- folder 입력은 그대로 `compare_folders`의 root로 사용한다.
- APK 입력은 side별 output directory를 만든 뒤 `run_decompile`을 호출한다.
- 기본 output root는 workspace 아래 `.apkdiff/decompiled`다.
- output directory 이름은 APK 파일명을 기준으로 만들고, 파일 시스템에 안전한 문자만 남긴다.
- fast smali mode에서는 resource/assets 옵션을 비활성화하고 backend에 `include_resources=false`, `include_assets=false`로 전달한다.
- 일반 브라우저 preview에서는 Tauri command를 호출하지 않고 layout과 fallback log만 확인한다.

## 남은 리스크

- 현재 decompile과 compare는 Tauri command를 순차 호출하는 synchronous workflow다. 큰 APK에서 UI 취소와 세부 progress가 필요하다.
- 실제 샘플 APK 기반 GUI end-to-end 검증은 아직 없다.
- output directory force overwrite가 기본값이다. 사용 편의성은 좋지만, 이후 안전한 cache/output 관리 정책과 함께 재검토해야 한다.
- 같은 이름의 APK를 여러 위치에서 비교하면 output directory 이름이 충돌할 수 있다. cache key 도입 전까지는 output root를 사용자가 분리해서 선택할 수 있게 했다.
- 결과 list virtualization은 아직 없어 대형 결과 목록에서 별도 성능 점검이 필요하다.

## 검증

이번 작업 단위의 검증 기준:

- TypeScript typecheck 통과
- Rust app compile 통과
- frontend production build 통과
- Tauri debug build 통과
- 브라우저 preview에서 APK/folder 입력, decompile 옵션, compare 옵션, fallback log 표시 확인
