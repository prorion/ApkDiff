# 로드맵

마지막 갱신: 2026-06-29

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

- [ ] Rust workspace 생성
- [ ] core crate 생성
- [ ] CLI crate 생성
- [ ] Tauri GUI app 생성
- [ ] GUI command와 Rust backend 기본 연결
- [ ] build/run 문서 추가

완료 기준:

- GUI가 실행된다.
- backend가 tool/environment 정보를 반환할 수 있다.
- CLI가 기본 command를 실행할 수 있다.

## Milestone 2: 디컴파일 오케스트레이션

목적: 로컬 디컴파일 도구를 일관되게 호출한다.

작업:

- [ ] `smali_tools/` 도구 감지
- [ ] `apktool` 전체 디컴파일 wrapper 구현
- [ ] `apkeditor` 전체 디컴파일 wrapper 구현
- [ ] `baksmali` 기반 빠른 smali-only 모드 구현
- [ ] 디컴파일 output 정규화
- [ ] GUI 표시용 log/error 수집

완료 기준:

- 두 APK를 통제된 output directory로 디컴파일할 수 있다.
- 사용자가 full mode와 smali-only fast mode를 선택할 수 있다.
- 사용자가 가능한 경우 `apktool`과 `apkeditor`를 선택할 수 있다.

## Milestone 3: 빠른 폴더 비교

목적: 빠른 상위 수준 비교 결과를 만든다.

작업:

- [ ] normalized path indexing 구현
- [ ] sorted manifest comparison 구현
- [ ] file metadata comparison 구현
- [ ] content hashing 구현
- [ ] directory Merkle fingerprint 구현
- [ ] compare result summary 구현

완료 기준:

- 대형 디컴파일 폴더를 모든 line diff 없이 added/deleted/changed/unchanged로 분류할 수 있다.

## Milestone 4: Smali-aware Diff

목적: smali 변경을 더 빠르고 의미 있게 보여준다.

작업:

- [ ] smali 파일을 class/header/field/method block으로 parsing
- [ ] method signature 기준 body fingerprint 생성
- [ ] added/deleted/changed method 분류
- [ ] changed method 또는 selected file에 대해 lazy line diff 계산
- [ ] smali summary를 GUI에 노출

완료 기준:

- 변경된 smali 파일에서 전체 line diff 전에 method-level 변경을 볼 수 있다.

## Milestone 5: GUI 비교 워크플로우

목적: 실제로 사용할 수 있는 데스크톱 워크플로우를 만든다.

작업:

- [ ] left/right APK 또는 folder input 선택
- [ ] decompile option control 추가
- [ ] compare progress 표시
- [ ] filter 가능한 folder/file result list 추가
- [ ] lazy diff viewer 추가
- [ ] error/log panel 추가

완료 기준:

- 사용자가 GUI에서 두 APK를 비교하고 변경 파일을 확인할 수 있다.

## Milestone 6: Cache와 Scale

목적: 반복 비교를 빠르게 만든다.

작업:

- [ ] APK/dex decompile cache 구현
- [ ] `classes*.dex` CRC/size 기반 cache key 구현
- [ ] manifest cache 구현
- [ ] fingerprint cache 구현
- [ ] cache invalidation rule 추가
- [ ] performance benchmark 추가

완료 기준:

- 변경 없는 입력에 대해 재비교 시 불필요한 decompile/hash 작업을 피한다.
