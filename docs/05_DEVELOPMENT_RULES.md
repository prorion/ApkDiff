# 개발 규칙

마지막 갱신: 2026-06-30

## 문서 우선

- 의미 있는 구현 변경 전이나 같은 작업 안에서 설계 문서를 갱신한다.
- tradeoff가 있는 결정을 확정하면 `docs/03_DECISIONS.md`에 기록한다.
- 완료된 작업은 `docs/06_WORKLOG.md`에 기록한다.
- 프로젝트 문서는 한글로 작성한다. 단, 라이브러리명, API, 명령어, 코드 식별자는 원문을 유지한다.

## 작업 단위와 Commit

- 한 단위의 작업이 완료되면 commit한다.
- commit 전에 `git status --short`로 변경 범위를 확인한다.
- commit 전에 작업된 코드 diff를 직접 검수하고, 설계 경계/오류 처리/성능/테스트 관점에서 문제가 없는지 확인한다.
- 자체 코드 검수 결과는 해당 작업의 검토 문서 또는 작업 히스토리에 기록한다.
- commit message는 한글로 간단명료하게 작성한다.
- commit trailer는 붙이지 않는다.

## 아키텍처 경계

- 핵심 비교 로직은 Rust core code에 둔다.
- GUI code에서 비교 알고리즘을 직접 구현하지 않는다.
- CLI와 GUI는 같은 core API를 사용해야 한다.
- 디컴파일 도구는 `smali_tools/` 아래 external dependency로 다룬다.

## 성능 규칙

- 초기 비교 중 모든 line diff를 계산하지 않는다.
- folder matching에는 sorted manifest와 two-pointer comparison을 우선 사용한다.
- 파일 내용을 읽기 전에 metadata와 cache를 먼저 활용한다.
- 변경 없는 subtree는 directory fingerprint로 건너뛴다.
- smali 상세 line diff 전에 method fingerprint를 비교한다.
- smali-only fast mode에서는 `classes*.dex` 단위 cache 재사용을 우선 검토한다.
- traversal과 hashing은 유용한 범위에서 병렬화한다.

## GUI 규칙

- 첫 화면은 비교 작업 공간이어야 한다.
- decompile mode와 tool choice를 UI에서 노출한다.
- decompile/compare 진행률과 log를 보여준다.
- 대형 결과 목록은 virtualized list를 사용한다.
- desktop comparison tool처럼 밀도 있고 실용적인 control을 사용한다.

## Cross-platform 규칙

- Windows와 Linux path를 지원한다.
- 가능한 한 shell-specific command assumption을 피한다.
- Java 도구는 process API로 직접 호출한다.
- 내부 path separator는 정규화한다.

## 테스트 규칙

- path normalization, manifest comparison, fingerprinting, smali parsing에는 unit test를 추가한다.
- scaffold 이후 tool detection과 compare workflow에는 integration test를 추가한다.
- 성능 개선을 주장하기 전 benchmark fixture를 추가한다.
