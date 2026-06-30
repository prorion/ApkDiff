# 로드맵

마지막 갱신: 2026-06-30

## Milestone 0: 설계 기준선

목적: 코드 scaffold 전에 프로젝트 방향을 문서로 고정한다.

작업:

- [x] 프로젝트 목적과 목표 정의
- [x] 초기 아키텍처 정의
- [x] 디컴파일 모드 정의
- [x] 비교 알고리즘 방향 정의
- [x] 문서화 및 agent 작업 규칙 정의

완료 기준:

- 안전하게 scaffold를 시작할 수 있을 만큼 문서화된 방향이 있다.

## Milestone 1: 프로젝트 Scaffold

목적: Tauri/Rust 기반을 만든다.

작업:

- [x] Rust workspace 생성
- [x] core crate 생성
- [x] CLI crate 생성
- [x] Tauri GUI app 생성
- [x] GUI command와 Rust backend 기본 연결
- [x] build/run 문서 추가
- [x] `.gitignore`, formatter, type-check 기본 설정 추가
- [x] cross-platform path/tool location 규칙을 코드 상수로 정리

완료 기준:

- GUI가 실행된다.
- backend가 tool/environment 정보를 반환할 수 있다.
- CLI가 기본 command를 실행할 수 있다.
- Windows 개발 환경에서 기본 build/test가 통과한다.

## Milestone 2: 디컴파일 오케스트레이션

목적: 로컬 디컴파일 도구를 일관되게 호출한다.

작업:

- [x] `smali_tools/` 도구 감지
- [x] `apktool` 전체 디컴파일 wrapper 구현
- [x] `apkeditor` 전체 디컴파일 wrapper 구현
- [x] `baksmali` 기반 빠른 smali-only 모드 구현
- [x] 디컴파일 output 정규화
- [x] GUI 표시용 log/error 수집
- [x] long-running decompile 작업 취소를 위한 command/result 경계 정의
- [x] decompile progress event model 정의
- [x] tool별 실패 원인과 복구 힌트 정리

완료 기준:

- 두 APK를 통제된 output directory로 디컴파일할 수 있다.
- 사용자가 full mode와 smali-only fast mode를 선택할 수 있다.
- 사용자가 가능한 경우 `apktool`과 `apkeditor`를 선택할 수 있다.
- 실패 시 사용자가 확인 가능한 log와 exit status가 남는다.

비고:

- 실제 GUI 취소 버튼과 background task 관리는 Milestone 5에서 구현한다.
- 성공 디컴파일 end-to-end 검증은 샘플 APK fixture 확보 후 Milestone 7 smoke test에 포함한다.

## Milestone 3: 빠른 폴더 비교

목적: 빠른 상위 수준 비교 결과를 만든다.

작업:

- [x] normalized path indexing 구현
- [x] sorted manifest comparison 구현
- [x] file metadata comparison 구현
- [x] content hashing 구현
- [x] directory Merkle fingerprint 구현
- [x] compare result summary 구현
- [x] added/deleted/changed/unchanged filter model 구현
- [x] rename/move candidate 탐지 전략 초안 구현 또는 명시적 제외 결정
- [x] symlink, hidden file, binary file 처리 정책 확정

완료 기준:

- 대형 디컴파일 폴더를 모든 line diff 없이 added/deleted/changed/unchanged로 분류할 수 있다.
- compare result가 GUI와 CLI에서 같은 구조로 소비된다.

비고:

- persistent manifest/fingerprint cache는 Milestone 6에서 구현한다.
- rename/move는 확정 판정이 아니라 후보 목록으로 제공한다.

## Milestone 4: Smali-aware Diff

목적: smali 변경을 더 빠르고 의미 있게 보여준다.

작업:

- [x] smali 파일을 class/header/field/method block으로 parsing
- [x] method signature 기준 body fingerprint 생성
- [x] added/deleted/changed method 분류
- [x] changed method 또는 selected file에 대해 lazy line diff 계산 범위 제공
- [x] smali summary를 GUI에 노출할 backend command 추가
- [x] debug info 포함/제외가 diff noise에 미치는 영향 처리
- [x] malformed smali 파일에 대한 graceful fallback 구현

완료 기준:

- 변경된 smali 파일에서 전체 line diff 전에 method-level 변경을 볼 수 있다.
- smali parser가 실패해도 파일 단위 diff로 fallback된다.

비고:

- 실제 line diff 계산과 viewer는 이후 GUI workflow에서 연결한다.
- 현재는 method line range를 제공해 lazy line diff 대상 범위를 줄인다.

## Milestone 5: GUI 비교 워크플로우

목적: 실제로 사용할 수 있는 데스크톱 워크플로우를 만든다.

작업:

- [x] left/right folder input 선택
- [x] left/right APK input 선택과 decompile output 자동 연결
- [x] decompile option control 추가
- [x] folder compare option control 추가
- [x] compare 실행 상태 표시
- [x] filter 가능한 folder/file result list 추가
- [x] smali method-level detail viewer 추가
- [x] lazy line diff viewer 추가
- [x] error/log panel 추가
- [x] compare/decompile 취소 버튼 추가
- [x] 마지막 사용 옵션과 경로 저장
- [x] tool 상태 표시 패널 추가
- [x] cache 상태를 확인할 수 있는 설정 또는 진단 화면 추가

완료 기준:

- 사용자가 GUI에서 두 APK를 비교하고 변경 파일을 확인할 수 있다.
- 실패/취소/재실행 흐름이 GUI에서 끊기지 않는다.

비고:

- 현재 완료된 범위는 decompile된 folder를 직접 선택해 비교하는 1단계 GUI workflow다.
- APK 선택, decompile option, 자동 decompile 후 비교 workflow를 추가했다.
- smali method-level detail viewer를 추가했다.
- lazy line diff viewer를 추가했다.
- 취소 버튼은 현재 실행 요청의 결과 반영을 막고 즉시 재실행 가능한 상태로 만든다. 외부 tool process 강제 종료는 이후 job runner 확장 과제로 남긴다.

## Milestone 6: Cache와 Scale

목적: 반복 비교를 빠르게 만든다.

작업:

- [x] APK/dex decompile cache 구현
- [x] `classes*.dex` content hash/size 기반 cache key 구현
- [x] manifest cache 구현
- [x] fingerprint cache 구현
- [x] cache invalidation rule 추가
- [x] performance benchmark 추가
- [x] benchmark fixture와 측정 기준 문서화
- [x] cache cleanup 정책 구현

완료 기준:

- 변경 없는 입력에 대해 재비교 시 불필요한 decompile/hash 작업을 피한다.
- 성능 개선 여부를 재현 가능한 benchmark로 확인할 수 있다.

비고:

- `classes*.dex` key는 CRC 대신 content hash와 size를 사용한다.
- decompile cache는 `force=false`이고 output marker가 일치할 때 외부 tool 실행을 건너뛴다.
- manifest cache invalidation은 파일별 path/kind/size/modified timestamp manifest 기준이다. 동일 size와 timestamp를 강제로 유지한 변경은 hash mode와 사용 환경에 따라 재검토가 필요하다.

## Milestone 7: 1차 릴리스 안정화

목적: 실제 사용 가능한 1차 버전으로 마감한다.

작업:

- [x] Windows packaging 확인
- [x] Linux packaging 확인 경로 마련
- [x] smoke test checklist 작성
- [x] 최소 샘플 APK 또는 fixture 기반 end-to-end test 추가
- [x] README에 설치/실행/비교 방법 정리
- [x] known limitations 문서화
- [x] crash/error report 수집 방식 결정
- [x] 라이선스와 bundled tool 고지 확인

완료 기준:

- 새 환경에서 설치 또는 실행 가능한 artifact를 만들 수 있다.
- 사용자가 README만 보고 두 APK 비교를 실행할 수 있다.
- 1차 버전의 제한 사항이 문서화되어 있다.

비고:

- 현재 1차 산출물은 installer가 아니라 Tauri 실행 파일이다.
- Windows 실행 파일 빌드는 로컬에서 확인한다.
- Linux 빌드는 GitHub Actions Ubuntu runner에서 검증한다.
