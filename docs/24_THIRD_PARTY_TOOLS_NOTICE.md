# Bundled Tool Notice

마지막 갱신: 2026-06-30

`smali_tools/` 아래 도구는 ApkDiff 자체 코드가 아니라 외부 도구다. ApkDiff 1차 버전은 이 도구들을 호출해 APK 디컴파일, smali assemble/disassemble, signing, zip alignment 등을 수행한다.

## 포함된 주요 도구

- `apktool.jar`, `apktool.bat`
- `apkeditor_148.jar`, `apkeditor.bat`, `apkeditor_merge.bat`
- `baksmali.jar`
- `smali.jar`
- `apksigner.jar`, `apksigner.bat`
- `bundletool.jar`
- `aapt.exe`
- `zipalign`, `zipalign.exe`
- `keytool.exe`
- `dex-tools-v2.4/`

## 릴리스 전 확인

- 각 도구의 원본 프로젝트, version, license를 release note에 기록한다.
- `dex-tools-v2.4/LICENSE.txt`, `dex-tools-v2.4/NOTICE.txt`, `dex-tools-v2.4/lib/open-source-license.txt`는 배포물에 포함해야 한다.
- Android SDK에서 온 binary는 해당 SDK license와 배포 조건을 별도로 확인한다.
- 재배포 조건이 불명확한 도구는 사용자 로컬 경로를 지정하는 방식으로 전환한다.

## 현재 정책

- ApkDiff core/GUI 코드는 workspace license인 MIT를 따른다.
- 외부 도구 license는 ApkDiff license와 별도로 취급한다.
- 1차 내부 검증 단계에서는 bundled tool을 사용하되, 공개 배포 전 license inventory를 완료해야 한다.
