# AGENTS.md

`mbx` 저장소에서 작업하는 모든 에이전트/사람이 따르는 규칙.

## 검증 명령 (필수)

변경 후 반드시 통과해야 한다.

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

실제 데이터 확인 (선택, 커밋 대상 아님):

```sh
curl -sSL -o cells.json https://mathbench.ai/ko/cells.json
./target/debug/mbx --data cells.json summary
```

## 커밋 정책

- 자율 커밋 허용. 메시지는 Conventional Commits.
  - `feat(summary): ...`, `fix(cost): ...`, `docs: ...`, `test: ...`, `chore: ...`
- 한 커밋 = 한 논리적 변경.
- 커밋 본문에 **무엇을 검증했는지**(실행한 명령과 결과)를 한 줄로 남긴다.

## 푸시 정책 (기록 보존이 최우선)

- 원격: `origin` = `https://github.com/ax1s-x1zz/mbx.git` (**비공개**).
  공개 전환 시점은 별도로 결정한다 — `cells.json` 라이선스가 확인되지 않았고,
  첫 접촉 전 공개는 대립적으로 읽힐 수 있다.
- **마일스톤이 검증을 통과하면 즉시 커밋하고 푸시한다.** 로컬에만 쌓아두지 않는다.
  순서: `fmt --all` → `clippy -D warnings` → `test` → `git add -A` → `commit` → `push`.
- 커밋 메시지 본문에는 항상 **검증 명령과 결과 요약**, 그리고 **실제로 발견한 사실**을 적는다.
- `NEXT.md` / `NEXT-archive.md` / `cells.json` / `snapshots/` / `out/`는 커밋하지 않는다(`.gitignore`).
- 되돌리기 어려운 조작(히스토리 재작성, force push)은 **원격에 푸시하기 전에만** 한다.

## 코드 관례

- edition 2024, `rust-version = 1.88`.
- 의존성 최소화. 현재: `anyhow`, `clap`, `polars`, `serde`, `serde_json`, `sha2` (dev: `tempfile`).
- **`fetch`는 `curl`에 위임한다.** 바이너리에 TLS 스택을 넣지 않기 위함이다. 네트워크를 쓰는
  유일한 커맨드이며, 나머지 분석은 로컬 파일만 읽는다.
- **Polars 기능 플래그 주의**: `default-features = false`로 쓰되 `new_streaming`을 **반드시 포함**한다.
  Polars 0.53에서 인메모리 엔진의 `group_by`는 새 스트리밍 실행기를 요구하며,
  플래그가 없으면 `get_streaming_executor_builder() failed`로 **런타임 패닉**한다
  (컴파일은 통과하므로 위험하다).
- `unsafe` 금지.
- 오류는 `anyhow::Result`, 사용자 입력 오류는 `anyhow::bail!`.
- 알 수 없는 JSON 필드는 **무시**한다(거부하지 않는다). 숫자 필드는 `Option`으로 받는다 —
  이 데이터셋은 `cost`·`out`·`wall_s` 등이 **null일 수 있다**.

## 정직성 규칙 (이 프로젝트의 존재 이유)

1. **읽기 전용.** 벤치마크에 요청을 보내지 않는다. 사용자가 직접 받은 로컬 `cells.json`만 읽는다.
2. **재배포 금지.** 라이선스 미확인이므로 `cells.json`은 gitignore. 결과(집계)만 공개한다.
3. **내부 추측 금지.** 공개된 필드만 쓴다. 없는 필드의 의미를 추측하지 않는다.
4. **판정이 아니다.** `measure_excluded` / `context_exhausted`는 하네스/인프라 신호이지
   모델 능력이 아니다. 모든 리포트에 disclaimer를 포함한다.
5. **스냅샷 명시.** 모든 리포트는 출처 경로·바이트 수·SHA-256을 포함한다. 사이트는 바뀐다.
6. 벤치마크를 **비판하지 않는다.** 실패 유형 분해는 하네스 개선 신호로 제시한다.

## 테스트 관례

- 순수 로직(포매팅·파싱)은 `#[cfg(test)] mod tests`로 단위 테스트.
- CLI는 `tests/cli.rs`에서 **실제 바이너리**(`CARGO_BIN_EXE_mbx`)를 실행해 검증한다.
- 픽스처 `tests/fixtures/cells_tiny.json`은 **합성 데이터**다(가상 arm·item).
  실제 데이터셋을 커밋하지 않기 위한 장치이며, 실제 `cells.json`에서 유도하지 않는다.
