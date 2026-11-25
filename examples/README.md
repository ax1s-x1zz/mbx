# examples

Derived, aggregate output only. **No raw dataset is included** — `cells.json`
is a point-in-time snapshot whose license we could not confirm, so it is never
committed (see `README.md` and `AGENTS.md`).

`mathbench-report.md` and `mathbench-report.html` are the same document in two
formats, produced with:

```sh
mbx --data cells.json --format md   report --out examples/mathbench-report.md
mbx --data cells.json --format html report --out examples/mathbench-report.html
```

The report embeds the source path, byte size and SHA-256 of the snapshot it was
computed from. The site updates, so treat the numbers as snapshot-bound and do
not quote them as fixed values.

`trend-example.md` compares **three** real readings (2026-11-17, 11-23, 11-25) and
shows the dataset moving: 99 → 108 → 109 arms, 59,400 → 64,800 → 65,400 cells, and
167 → 153 → 153 unsolved items. The inputs under `trend/` are aggregate snapshots
(`mbx snapshot`), not the dataset — they hold no per-cell data and are safe to keep.
