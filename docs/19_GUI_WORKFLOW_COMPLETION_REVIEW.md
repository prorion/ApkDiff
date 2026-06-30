# GUI 잔여 워크플로우 검토

검토일: 2026-06-30

## 범위

Milestone 5의 남은 GUI 항목을 마무리했다.

포함한 기능:

- 실행 중 취소 버튼
- workflow request id 기반 stale result 무시
- 마지막 입력 경로와 옵션 local storage 저장
- 앱 시작 시 마지막 설정 복원
- 진단 패널에 workspace/cache/output/tool 상태 표시

## 구현 점검

- 취소 버튼은 현재 request id를 증가시켜 진행 중인 `run_decompile`, `compare_folders` 결과가 뒤늦게 도착해도 화면에 반영하지 않는다.
- 현재 구현은 외부 process를 강제 종료하지 않는다. 프로세스 종료까지 필요하면 backend job runner와 child process registry가 필요하다.
- 설정 저장 실패는 workflow를 막지 않는다.
- 저장된 설정은 허용된 입력 종류, decompile mode/tool, hash mode만 복원한다.
- 진단 패널은 별도 화면을 만들지 않고 상세 영역 하단에서 확인하게 했다.

## 자체 코드 검수

- 설계 경계: GUI 상태 제어만 추가했고 core 비교 알고리즘에는 영향이 없다.
- 오류 처리: local storage 예외는 무시하고, backend 오류는 기존 log/error panel로 유지한다.
- 저장값 검증: local storage가 손상되거나 사용자가 직접 수정한 경우 잘못된 enum 값은 복원하지 않는다.
- 성능 범위: 설정 저장은 작은 JSON만 저장하므로 비교 성능에 영향이 없다.
- 상태 일관성: 취소 후 늦게 도착한 결과가 `compareResult`, `logs`, `isRunning`을 덮지 않도록 request id를 확인한다.
- UX 검토: 취소 후 즉시 재실행 가능하며, 마지막 옵션 복원으로 반복 비교 작업이 단축된다.

## 남은 리스크

- 외부 decompile process 강제 종료는 아직 없다.
- 저장된 경로가 삭제된 경우 선택 UI에는 남아 있으나 실행 시 backend 오류로 표시된다.
- cache 진단은 현재 경로와 tool 상태 중심이며, cache entry 통계는 Milestone 6 cache 구현 후 확장한다.

## 검증

이번 작업 단위의 검증 기준:

- TypeScript typecheck 통과
- Rust app compile 통과
- frontend production build 통과
- Tauri debug build 통과
- 브라우저 preview에서 취소 버튼과 진단 패널 표시 확인
