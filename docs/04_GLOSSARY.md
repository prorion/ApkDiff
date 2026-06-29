# 용어집

마지막 갱신: 2026-06-29

## APK

Android application package file.

## smali

Android DEX bytecode의 사람이 읽을 수 있는 assembly-like 표현.

## 전체 디컴파일 모드

smali와 resources를 포함해 APK 내용을 넓게 디컴파일하는 모드.

## 빠른 smali-only 모드

`classes*.dex`만 추출해 smali로 disassemble하고, resources와 assets를 생략하는 모드.

## Manifest

이 프로젝트에서는 비교 root 아래에서 발견한 파일 목록과 metadata/hash를 정규화한 자료구조를 뜻한다. Android의 `AndroidManifest.xml`과는 다르다.

## Fingerprint

파일, 디렉터리, 클래스, 메서드, resource의 내용 또는 구조를 대표하는 hash.

## Merkle Directory Fingerprint

child name과 child fingerprint로 계산한 directory hash. 두 directory fingerprint가 같으면 해당 subtree는 변경 없음으로 처리할 수 있다.

## Lazy Diff

사용자가 파일 diff를 열거나 요청했을 때만 상세 line-level 차이를 계산하는 방식.

