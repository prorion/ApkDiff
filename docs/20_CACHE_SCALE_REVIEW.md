# Cache와 Scale 검토

검토일: 2026-06-30

## 범위

Milestone 6의 cache와 scale 기반 기능을 구현했다.

포함한 기능:

- cache root: `.apkdiff/cache`
- cache 상태 조회
- cache cleanup
- manifest cache
- fingerprint cache
- `classes*.dex` content hash/size 기반 decompile cache key
- decompile output marker 기반 cache hit
- CLI benchmark: `bench-compare`
- GUI 진단 패널 cache 상태 표시와 cleanup

## 구현 점검

- `CompareOptions.cache.enabled=true`이면 manifest scan 결과를 cache에 저장하고 재사용한다.
- fingerprint 결과는 pair별 cache bucket에 저장하고 동일 root/scan/stamp 조건에서 재사용한다.
- decompile cache는 output directory의 `.apkdiff-decompile-cache.json` marker가 현재 APK dex key와 옵션에 일치하고 `force=false`일 때 hit 처리한다.
- GUI folder compare는 기본적으로 cache를 활성화한다.
- CLI는 `compare --use-cache`, `cache-status`, `cache-clean`, `decompile-cache-key`, `bench-compare`를 제공한다.

## 자체 코드 검수

- 설계 경계: cache key, manifest cache, cleanup은 core에 있고 CLI/Tauri/GUI는 호출만 담당한다.
- 오류 처리: cache 읽기 실패나 parse 실패는 miss로 처리하고, cache 쓰기 실패는 error로 반환한다.
- 성능 범위: manifest cache는 재실행 시 파일별 metadata scan으로 stale 여부를 확인하고, hash 재계산과 directory fingerprint 재계산을 줄인다.
- invalidation: decompile cache는 dex content hash/size와 옵션 marker로 검증한다. manifest cache는 파일별 path/kind/size/modified timestamp manifest로 검증하고, fingerprint cache는 manifest signature로 검증한다.
- 테스트: manifest cache round trip, manifest cache invalidation, fingerprint cache round trip unit test를 추가했다.
- UX 검토: GUI 진단 패널에서 cache 총량과 bucket별 파일 수/용량을 확인하고 cache cleanup을 실행할 수 있다.

## 남은 리스크

- manifest cache invalidation은 파일 내용만 바뀌고 root directory timestamp가 유지되는 특수 상황을 완벽히 잡지 못한다.
- manifest/fingerprint cache invalidation은 파일 timestamp 정밀도에 영향을 받을 수 있다. 동일 size와 timestamp를 강제로 유지한 내용 변경은 cache hit로 처리될 수 있다.
- decompile cache output directory naming은 GUI output root 정책과 함께 더 다듬을 수 있다.
- benchmark fixture는 사용자가 지정한 폴더 기준이며, repo 내 대형 fixture는 포함하지 않는다.

## Benchmark 기준

기본 측정:

```powershell
cargo run -p apkdiff-cli -- bench-compare --left <left-dir> --right <right-dir> --iterations 3 --hash-mode changed-candidates --use-cache
```

비교 기준:

- cache off 1회
- cache on 첫 실행
- cache on 두 번째 실행
- `average_ms`와 `last_total_results`를 함께 기록한다.

## 검증

이번 작업 단위의 검증 기준:

- Rust 전체 test 통과
- Rust clippy warning 없음
- TypeScript typecheck 통과
- frontend production build 통과
- Tauri debug build 통과
- CLI cache-status smoke test
- CLI bench-compare smoke test
