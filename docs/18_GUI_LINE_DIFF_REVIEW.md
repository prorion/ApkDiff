# GUI Lazy Line Diff 검토

검토일: 2026-06-30

## 범위

Milestone 5 중 lazy line diff viewer를 구현했다.

포함한 기능:

- core `line_diff` 모듈 추가
- line range 기반 side-by-side diff row 생성
- CLI `line-diff` command 추가
- Tauri `compare_line_ranges` command 추가
- GUI smali method row 선택 시 해당 method range만 lazy line diff 계산
- line diff summary와 row table 표시

## 구현 점검

- GUI는 line diff 알고리즘을 직접 구현하지 않고 core API만 호출한다.
- line diff는 파일 전체가 아니라 선택 method의 left/right line range만 대상으로 한다.
- core line diff는 LCS 기반으로 equal/add/delete op를 만들고, 인접한 delete/add block은 changed row로 병합한다.
- LCS 계산은 최대 셀 수 guard를 두어 과도한 범위 입력을 거부한다.
- added/deleted method처럼 양쪽 range가 모두 없는 경우에는 line diff 호출을 막고 안내 메시지를 표시한다.
- CLI와 GUI가 같은 `compare_line_ranges` core API를 사용한다.

## 자체 코드 검수

- 설계 경계: 비교 알고리즘은 `apkdiff-core`에 있고, Tauri/GUI는 호출과 표시만 담당한다.
- 오류 처리: 파일 읽기 실패와 잘못된 range는 `Result` error로 전달되고, GUI는 log와 inline error로 표시한다.
- 성능 범위: LCS는 O(n*m)이므로 method range lazy diff 용도로 제한한다. 과도한 범위는 core guard로 거부한다.
- 비동기 상태: line diff 요청 중 다른 파일이나 method 선택으로 상태가 바뀌면 request id가 맞지 않는 응답은 무시한다.
- 테스트: 선택 range 비교, added line 판정 unit test를 추가했다.
- UI 검토: method row 선택, line diff 기본 상태, summary/table 표시 흐름이 기존 상세 패널 안에 들어가며 독립 패널 중첩을 만들지 않는다.

## 남은 리스크

- syntax highlighting은 아직 없다.
- 매우 큰 method range는 guard로 거부되며, 이후 더 큰 범위를 지원하려면 Myers diff나 patience diff 계열로 교체해야 한다.
- line diff row virtualization이 없다.
- added/deleted method의 단일 파일 보기 모드는 아직 없다.

## 검증

이번 작업 단위의 검증 기준:

- Rust 전체 test 통과
- Rust clippy warning 없음
- TypeScript typecheck 통과
- frontend production build 통과
- Tauri debug build 통과
- 브라우저 preview에서 Line Diff 기본 패널 표시 확인
