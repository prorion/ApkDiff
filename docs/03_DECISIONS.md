# 의사결정 기록

마지막 갱신: 2026-06-29

아키텍처와 구현 방향에 영향을 주는 결정을 이 문서에 기록한다. 각 항목은 맥락과 결과를 짧게 남긴다.

## 2026-06-29: Rust Core와 Tauri GUI 사용

결정:

- 비교 엔진은 Rust로 만든다.
- GUI는 Tauri와 web frontend로 만든다.
- 같은 core engine을 사용하는 CLI도 둔다.

이유:

- Rust는 빠른 filesystem traversal, hashing, parallelism, process orchestration에 적합하다.
- Tauri는 cross-platform desktop GUI를 제공하면서 Rust backend와 잘 맞는다.
- CLI가 있으면 benchmark와 자동화가 쉬워진다.

결과:

- core logic은 GUI에 의존하면 안 된다.
- GUI/backend 경계에는 명시적인 command model이 필요하다.

## 2026-06-29: 기존 디컴파일 도구 사용

결정:

- APK 디컴파일을 직접 구현하지 않고 `smali_tools/`의 도구를 사용한다.
- 기본 도구는 `apktool`이다.
- GUI에서 `apkeditor`를 대체 도구로 제공한다.
- `baksmali` 기반 smali-only fast mode를 제공한다.

이유:

- APK 디컴파일은 복잡하고 이미 성숙한 도구들이 있다.
- APK에 따라 특정 도구가 더 잘 동작할 수 있다.
- 많은 비교 작업은 smali만 필요하므로 full resource decode는 선택 사항이어야 한다.

결과:

- 외부 process handling이 견고해야 한다.
- tool output normalization이 필요하다.
- decompile 실패 시 tool log를 GUI에서 볼 수 있어야 한다.

## 2026-06-29: 상세 Diff는 Lazy 계산

결정:

- 초기 비교는 path/file classification을 빠르게 수행한다.
- 상세 line diff는 사용자가 요청할 때만 계산한다.

이유:

- 수만 개 파일에 대한 eager line diff는 비용이 크다.
- 사용자는 먼저 변경 파일 목록이 필요하다.

결과:

- compare result에는 이후 상세 diff 계산에 필요한 stable ID와 metadata가 있어야 한다.
- GUI에는 on-demand diff loading state가 필요하다.

## 2026-06-29: Smali Method Fingerprint 추가

결정:

- 변경된 smali 파일은 line diff 전에 method block을 파싱하고 method fingerprint를 비교한다.

이유:

- 큰 smali 파일에서도 실제 변경은 일부 method에만 있는 경우가 많다.
- method-level summary는 빠르고 리뷰하기 쉽다.

결과:

- core에 smali block parser가 필요하다.
- 실제 smali output을 대상으로 parser behavior를 테스트해야 한다.

## 2026-06-29: Cache를 계층별로 분리

결정:

- decompile cache, manifest cache, fingerprint cache를 분리한다.
- smali-only fast mode에서는 `classes*.dex` CRC/size와 decompile option을 cache key의 핵심 요소로 둔다.

이유:

- APK 파일 경로나 이름이 달라도 dex 내용이 같으면 재사용 가능한 경우가 있다.
- decompile 결과, 파일 목록, content fingerprint는 invalidation 조건과 비용이 다르다.

결과:

- cache key 설계가 별도 구현 항목이 된다.
- GUI는 cache hit/miss 상태를 progress/log에 표시할 수 있어야 한다.

## 2026-06-29: 1차 완성 범위에 안정화와 배포를 포함

결정:

- 기존 기능 중심 6개 마일스톤 뒤에 `Milestone 7: 1차 릴리스 안정화`를 추가한다.
- packaging, smoke test, fixture 기반 end-to-end test, README 사용법, known limitations, bundled tool 고지를 1차 완성 범위에 포함한다.

이유:

- GUI 도구는 기능 구현만으로는 사용 가능한 1차 버전이라고 보기 어렵다.
- APK 디컴파일 도구를 bundle하므로 라이선스와 tool 고지 확인이 필요하다.

결과:

- 기반 기능이 끝난 뒤 별도 안정화 마일스톤을 수행한다.
- 릴리스 전에 Windows/Linux 실행 확인과 최소 end-to-end 검증을 요구한다.
