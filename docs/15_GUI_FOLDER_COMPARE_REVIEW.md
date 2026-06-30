# GUI 폴더 비교 검토

검토일: 2026-06-30

## 범위

Milestone 5 중 첫 번째 작업 단위인 folder compare workflow를 구현했다.

포함한 기능:

- left/right folder 선택
- hash policy 선택
- unchanged 포함 여부 선택
- `compare_folders` backend command 호출
- summary 표시
- added/deleted/changed/unchanged filter
- 결과 목록과 선택 항목 metadata 표시
- log/error panel
- 도구 상태 패널 유지

제외한 기능:

- APK 선택과 decompile 자동 실행
- decompile tool/mode option UI
- compare/decompile 취소 버튼
- smali method detail panel
- lazy line diff viewer
- 경로와 옵션 저장
- cache 상태 진단

## 구현 점검

- GUI는 core의 `CompareOptions` 구조에 맞춰 `left_root`, `right_root`, `scan.hash_mode`, `scan.include_hidden`, `scan.follow_symlinks`, `include_unchanged`를 전달한다.
- 결과 filter는 backend가 반환한 `PathDiff.status`를 기준으로 수행한다.
- 선택 상세는 line diff를 계산하지 않고 file metadata만 표시한다. 이는 대형 폴더에서 먼저 빠르게 changed candidate를 좁히는 기존 알고리즘 방향과 일치한다.
- 브라우저 preview 환경에서는 Tauri command를 호출하지 않고 안내 log를 표시한다. 실제 폴더 선택과 비교 실행은 Tauri runtime에서만 동작한다.

## 남은 리스크

- 진행률은 현재 실행 중 상태 표시 수준이다. 대형 폴더에서 단계별 progress event는 아직 연결되지 않았다.
- 비교 취소가 없다. 수만 개 파일 비교 중 사용자 제어를 위해 다음 GUI 작업에서 필요하다.
- 결과가 매우 많을 때 list virtualization이 없다. 대형 앱 기준 성능 점검 후 추가해야 한다.
- 실제 APK 입력부터 decompile, compare까지 이어지는 end-to-end GUI 흐름은 아직 구현되지 않았다.

## 검증

이번 작업 단위의 검증 기준:

- Rust 전체 test 통과
- Rust clippy warning 없음
- TypeScript typecheck 통과
- frontend production build 통과
- Tauri debug build 통과
- 브라우저 preview에서 기본 layout과 fallback log 표시 확인
