# 프로젝트 개요

마지막 갱신: 2026-06-29

## 목적

ApkDiff는 두 APK 또는 두 APK 디컴파일 결과물을 비교하고, 대형 앱처럼 수만 개의 파일이 생성되는 경우에도 의미 있는 차이를 빠르게 보여주는 도구다.

주요 벤치마크는 Beyond Compare 5의 folder compare 경험이다. 사용자는 먼저 빠른 상위 수준 비교 결과를 보고, 필요한 파일이나 메서드만 선택해서 상세 diff를 확인할 수 있어야 한다.

## 주요 사용자

- Android reverse engineer
- APK patch 작업자
- 보안 분석가
- vendor/release/modified APK 빌드를 비교하는 개발자

## 핵심 목표

1. Windows와 Linux에서 동작하는 데스크톱 GUI 제공
2. APK를 디컴파일한 뒤 비교
3. smali 폴더를 빠르게 비교
4. 필요 시 resource 레벨 diff 제공
5. 상황에 따라 여러 디컴파일 도구 선택 가능
6. 대형 디컴파일 결과물에서도 빠르게 동작
7. smali 변경 내용을 구조적으로 이해할 수 있게 표시

## 초기 버전의 비목표

- APK 디컴파일러 직접 구현
- APK 편집/리빌드용 전체 IDE 제공
- 클라우드 서비스화
- 초기 화면 표시 전에 모든 상세 line diff 계산

## 디컴파일 요구사항

프로젝트에는 `smali_tools/` 아래 로컬 도구들이 있다.

기본 디컴파일 도구:

- `apktool`

선택 가능한 디컴파일 도구:

- `apkeditor`

빠른 smali-only 모드:

- APK에서 `classes*.dex`만 추출
- `baksmali`로 disassemble
- resources와 assets는 건너뜀

전체 모드:

- 기본적으로 `apktool` 사용
- GUI에서 `apkeditor`로 전환 가능
- 사용자가 제외하지 않는 한 resource 포함

## 비교 요구사항

초기 비교는 속도를 우선한다.

1. 대상 폴더 순회
2. 정렬된 file manifest 생성
3. 정규화된 상대 경로 기준 매칭
4. metadata와 cached hash로 unchanged 파일 분류
5. directory fingerprint로 변경 없는 subtree 생략
6. smali method fingerprint로 line diff 전에 method 단위 변경 파악
7. 사용자가 선택한 파일만 lazy 방식으로 상세 line diff 계산

