# GUI Smali 상세 Diff 검토

검토일: 2026-06-30

## 범위

Milestone 5 중 smali method-level detail viewer를 구현했다.

포함한 기능:

- folder compare 결과 선택과 `compare_smali_files` backend command 연결
- 양쪽에 존재하는 `.smali` file만 method-level diff 대상으로 판정
- method summary 표시: added, deleted, changed, unchanged
- class status 표시
- method별 status와 left/right line range 표시
- parser fallback reason 표시
- smali 상세 diff 대상이 아닌 항목의 안내 메시지 표시

## 구현 점검

- 상세 diff는 결과 목록에서 파일을 선택한 시점에 lazy하게 계산한다.
- `.smali`가 아니거나 added/deleted처럼 한쪽 파일만 있는 항목은 backend를 호출하지 않는다.
- debug info 포함 여부는 GUI의 `debug 포함` 옵션을 그대로 사용한다.
- 현재는 method-level 구조 diff만 보여준다. 실제 line diff는 아직 계산하거나 표시하지 않는다.

## 남은 리스크

- method 목록이 매우 큰 파일에서 virtualization이 없다.
- line range를 클릭해 실제 line diff를 여는 viewer가 아직 없다.
- added/deleted smali 파일은 method-level 목록을 보여주지 않는다. 이후 단일 파일 parse view가 필요할 수 있다.
- browser preview에서는 Tauri command를 호출할 수 없어 실제 smali 상세 호출은 Tauri runtime에서만 동작한다.

## 검증

이번 작업 단위의 검증 기준:

- TypeScript typecheck 통과
- Rust app compile 통과
- Rust 전체 test 통과
- Rust clippy warning 없음
- frontend production build 통과
- Tauri debug build 통과
- 브라우저 preview에서 Smali Detail 기본 상태 표시 확인
