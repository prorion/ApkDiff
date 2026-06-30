# Known Limitations

마지막 갱신: 2026-06-30

## 1차 버전 제한

- 현재 Tauri 설정은 installer bundle을 만들지 않는다. 1차 산출물은 실행 파일 빌드 확인에 초점을 둔다.
- Linux packaging은 Windows 로컬 환경에서 직접 검증하지 않았다. GitHub Actions의 Ubuntu runner에서 확인한다.
- APK 디컴파일 품질은 `apktool`, `apkeditor`, `baksmali` 등 외부 도구의 동작에 의존한다.
- 일부 APK는 리소스 decode 오류 때문에 `apktool` full mode가 실패할 수 있다. 이 경우 `apkeditor` 또는 `fast-smali` 모드를 사용한다.
- manifest/fingerprint cache invalidation은 파일 path/kind/size/modified timestamp와 manifest signature를 기준으로 한다. 동일 size와 timestamp를 강제로 유지한 내용 변경은 cache hit로 처리될 수 있다.
- 결과 목록은 대형 입력을 고려해 설계했지만, 수십만 건 이상의 결과에서는 추가 pagination 또는 더 강한 virtualization 튜닝이 필요할 수 있다.
- 자동 crash telemetry는 없다. 사용자가 로그와 환경 정보를 수집해 전달하는 방식이다.
- bundled tool 재배포 정책은 릴리스 전 최종 license 검토가 필요하다.

## 권장 우회

- 리소스 diff가 필요 없으면 `fast-smali` 모드를 우선 사용한다.
- 결과가 이상하면 cache cleanup 후 다시 비교한다.
- full decompile 실패 시 tool을 `apkeditor`로 바꿔 재시도한다.
- 매우 큰 APK는 CLI `bench-compare`로 cache on/off 성능을 먼저 측정한다.
