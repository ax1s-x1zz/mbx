# MathBench trend

`3 snapshot(s) from examples/trend`

## Snapshot timeline

| captured_at | sha256 | cells | arms | items | cost_usd | unsolved | d_cells | d_cost | d_unsolved |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2026-11-23T07:23:21Z | 30e20b8e59f8228b | 59,400 | 99 | 600 | 120076.03 | 167 | - | - | - |
| 2026-11-23T07:24:10Z | 48ca9f4ede3762ac | 64,800 | 108 | 600 | 126275.61 | 153 | 5,400 | 6199.58 | -14 |
| 2026-11-25T05:56:55Z | 45c2dc82cf803d8d | 65,400 | 109 | 600 | 126291.65 | 153 | 600 | 16.04 | 0 |

Deltas are against the previous snapshot. A different `sha256` means a different dataset reading.

## Distribution shift (first → last)

| dimension | category | first | last | delta |
| --- | --- | --- | --- | --- |
| status | (null) | 529 | 417 | -112 |
| status | context_exhausted | 3,844 | 4,294 | 450 |
| status | done | 46,315 | 50,365 | 4,050 |
| status | harness_invalid | 21 | 5 | -16 |
| status | measure_excluded | 8,261 | 9,860 | 1,599 |
| status | model_context_limit | 371 | 371 | 0 |
| status | refused | 59 | 88 | 29 |
| klass | excluded | 8,261 | 9,860 | 1,599 |
| klass | full | 16,348 | 18,169 | 1,821 |
| klass | na | 529 | 417 | -112 |
| klass | refused | 59 | 88 | 29 |
| klass | void | 21 | 5 | -16 |
| klass | wrong | 34,182 | 36,861 | 2,679 |
| track | T1 | 37,125 | 40,875 | 3,750 |
| track | T4 | 22,275 | 24,525 | 2,250 |

Counts are cells. The site updates, so compare readings that came from different `sha256` values only as a signal, not as a fixed quantity.

> Read-only analysis of the public MathBench dataset. It does not judge benchmark internals and is not a criticism of the benchmark; `measure_excluded` and `context_exhausted` are harness/infrastructure signals, not model capability. Numbers are a point-in-time snapshot and the site changes.
