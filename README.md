# mbx

A **read-only** analysis CLI for the public MathBench dataset (`cells.json`).
It reads the published JSON and answers questions the leaderboard does not:
how outcomes split into *capability* vs *infrastructure*, which items nobody
solved, and how much score each dollar bought.

**It does not redistribute the dataset, does not infer benchmark internals, and
is not a criticism of the benchmark.**

## Why this exists

The public site (`mathbench.ai`) shows a **ranking table and a heatmap**. That is
enough to see *who* scored what, but not *why* a cell is zero or what it cost.
The dataset already contains the answer — it just has no reading tool:

- `measure_excluded` and `context_exhausted` cells are **not** model failures;
  they are measurement/harness outcomes. Folded into "not correct" they
  understate capability and overstate harness robustness.
- The published per-cell `cost` varies by orders of magnitude, so **score per
  dollar** is a real signal that a ranking table hides.
- Some items are unsolved by **every** arm; that is question-set information.

`mbx` surfaces these from the published fields only.

## Scope and honesty rules

1. **Read-only.** No request is ever made to the benchmark; it reads a local
   `cells.json` you obtained yourself.
2. **No redistribution.** The dataset is a point-in-time snapshot whose license
   we could not confirm, so it is **git-ignored** and never committed. Only
   aggregate results are published.
3. **No inference about internals.** Only published fields are used. Unknown
   fields are ignored, never guessed.
4. **Not a verdict.** `measure_excluded` / `context_exhausted` are labelled as
   harness/infrastructure signals, not model capability, and reports say so.
5. **Snapshot-bound.** Every report embeds the source path, byte size and
   SHA-256, because the site changes and numbers are not stable.

## Commands

```sh
# download a snapshot with curl and record its SHA-256 (the only networked command)
mbx fetch

# dataset shape + status/class/track distributions
mbx summary

# capability vs infrastructure split, per track, plus failed tool calls
mbx failures
mbx failures --track T4

# score per dollar, cost per cell
mbx cost
mbx cost --sort cost-per-cell

# items no arm solved
mbx items --unsolved --limit 100

# restrict items to a track and a difficulty floor
mbx items --track T4 --min-difficulty 9

# short-answer (T1) vs Lean (T4) per arm
mbx track-compare

# one combined document
mbx report --format md --out report.md
mbx report --format json --out report.json
mbx report --format html --out report.html

# write a compact aggregate snapshot, then compare readings over time
mbx snapshot --dest snapshots/2026-11-23.json
mbx trend --snapshot-dir snapshots
```

Global flags: `--data <path>` (default `cells.json`), `--format human|md|json|html`,
`--out <path>`.

## Getting the dataset

```sh
curl -sSL -o cells.json https://mathbench.ai/ko/cells.json
```

`mbx fetch` does the same thing and prints the resulting SHA-256. It delegates the
transfer to `curl` on purpose, so the binary carries no TLS stack; nothing else in
`mbx` touches the network.

## Status

`v0.1.2` — `fetch`, `summary`, `failures`, `cost`, `items`, `track-compare`,
`report`, `snapshot`, `trend`; output as `human`, `md`, `json` or `html`.
Aggregation runs on Polars `LazyFrame`s. The snapshot/trend pair compares readings
over time without ever storing the dataset: a snapshot holds only aggregates, so it
is safe to keep and diff.

## Layout

```
src/
├── main.rs            # clap CLI
├── data.rs            # cells.json -> Polars DataFrame (+ sha256 provenance)
├── stats.rs           # group-by helpers, formatting
├── snap.rs            # compact aggregate snapshot (no dataset) + timeline
├── table.rs           # human / Markdown / JSON rendering
├── report.rs          # report assembly + disclaimer
└── commands/          # one module per subcommand
tests/fixtures/        # a small *synthetic* fixture (no real dataset)
```

## Tests

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

The fixture in `tests/fixtures/cells_tiny.json` is **synthetic** (invented arms
and items), so it can be committed without touching the real dataset's license.

## License

Apache-2.0. The dataset itself is not distributed here and its license is not
claimed by this project.
