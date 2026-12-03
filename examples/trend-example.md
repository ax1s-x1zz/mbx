# MathBench trend

`4 snapshot(s) from examples/trend`

## Snapshot timeline

| captured_at | sha256 | cells | arms | items | cost_usd | unsolved | d_cells | d_cost | d_unsolved |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2026-11-23T07:23:21Z | 30e20b8e59f8228b | 59,400 | 99 | 600 | 120076.03 | 167 | - | - | - |
| 2026-11-23T07:24:10Z | 48ca9f4ede3762ac | 64,800 | 108 | 600 | 126275.61 | 153 | 5,400 | 6199.58 | -14 |
| 2026-11-25T05:56:55Z | 45c2dc82cf803d8d | 65,400 | 109 | 600 | 126291.65 | 153 | 600 | 16.04 | 0 |
| 2026-12-03T04:43:52Z | afb6992a1135f033 | 81,200 | 116 | 700 | 161689.49 | 198 | 15,800 | 35397.85 | 45 |

Deltas are against the previous snapshot. A different `sha256` means a different dataset reading.

## Distribution shift (first → last)

| dimension | category | first | last | delta |
| --- | --- | --- | --- | --- |
| status | (null) | 529 | 331 | -198 |
| status | context_exhausted | 3,844 | 4,461 | 617 |
| status | done | 46,315 | 57,253 | 10,938 |
| status | harness_invalid | 21 | 2 | -19 |
| status | measure_excluded | 8,261 | 18,679 | 10,418 |
| status | model_context_limit | 371 | 376 | 5 |
| status | refused | 59 | 98 | 39 |
| klass | excluded | 8,261 | 18,679 | 10,418 |
| klass | full | 16,348 | 19,217 | 2,869 |
| klass | na | 529 | 331 | -198 |
| klass | refused | 59 | 98 | 39 |
| klass | void | 21 | 2 | -19 |
| klass | wrong | 34,182 | 42,873 | 8,691 |
| track | T1 | 37,125 | 52,200 | 15,075 |
| track | T4 | 22,275 | 29,000 | 6,725 |

Counts are cells. The site updates, so compare readings that came from different `sha256` values only as a signal, not as a fixed quantity.

> Read-only analysis of the public MathBench dataset. It does not judge benchmark internals and is not a criticism of the benchmark; `measure_excluded` and `context_exhausted` are harness/infrastructure signals, not model capability. Numbers are a point-in-time snapshot and the site changes.
