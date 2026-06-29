# 에이전트 작업 규칙

이 파일은 ApkDiff에서 AI/code agent가 작업할 때 따라야 할 운영 규칙이다. 코드를 변경하기 전에 이 문서를 우선 확인한다.

## 기준 문서

1. 아키텍처나 기능을 바꾸기 전에는 `docs/00_PROJECT_BRIEF.md`와 `docs/01_ARCHITECTURE.md`를 읽는다.
2. 이미 결정된 기술 선택을 다시 검토하기 전에는 `docs/03_DECISIONS.md`를 확인한다.
3. 의미 있는 작업을 완료하면 `docs/06_WORKLOG.md`를 갱신한다.
4. 구현 방향이 바뀌면 관련 설계 문서도 같은 작업 안에서 갱신한다.

## 문서 언어

- 프로젝트 문서는 기본적으로 한글로 작성한다.
- 라이브러리명, 명령어, API 이름, 코드 식별자는 원문을 유지한다.
- 외부 문서나 에러 메시지를 인용할 때만 영어 원문을 그대로 둔다.

## 제품 방향

ApkDiff는 다음을 우선한다.

- 디컴파일된 APK 결과물의 빠른 비교
- Windows/Linux 데스크톱 환경
- GUI 중심 워크플로우
- Beyond Compare 스타일의 폴더 비교 경험
- 전체 상세 diff를 미리 계산하지 않는 lazy 방식

## 엔지니어링 규칙

- 비교, 인덱싱, 해싱, 캐싱, 디컴파일 오케스트레이션은 Rust를 우선한다.
- 데스크톱 GUI는 Tauri를 우선한다.
- 핵심 diff 엔진은 GUI와 CLI에서 모두 재사용 가능해야 한다.
- `smali_tools/` 아래 도구는 외부 도구로 다루며, APK 디컴파일러를 직접 재구현하지 않는다.
- 초기 스캔 중 모든 변경 파일의 line diff를 계산하지 않는다.
- 가능한 곳에는 manifest cache와 fingerprint를 사용한다.
- resource diff와 smali-only fast diff는 사용자가 선택할 수 있는 별도 모드로 둔다.

## 문서화 규칙

- 주요 결정은 `docs/03_DECISIONS.md`에 기록한다.
- 마일스톤 진행 상황은 `docs/02_ROADMAP.md`에 기록한다.
- 완료된 작업은 `docs/06_WORKLOG.md`에 기록한다.
- 복잡한 시스템을 구현하기 전에는 짧은 설계 메모를 먼저 남긴다.
- 문서는 “무엇을 했는가”뿐 아니라 “왜 그렇게 했는가”를 설명해야 한다.

## Git 규칙

- 변경 범위를 작게 유지한다.
- 관련 없는 파일을 수정하지 않는다.
- 큰 변경 전에는 `git status --short`를 확인한다.
- 한 단위의 작업이 완료되면 commit한다.
- commit message는 한글로 간단명료하게 작성한다.
- commit trailer는 붙이지 않는다.
