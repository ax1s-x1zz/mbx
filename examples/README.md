# examples

Derived, aggregate output only. **No raw dataset is included** — `cells.json`
is a point-in-time snapshot whose license we could not confirm, so it is never
committed (see `README.md` and `AGENTS.md`).

`mathbench-report.md` was produced with:

```sh
mbx --data cells.json --format md report --out examples/mathbench-report.md
```

The report embeds the source path, byte size and SHA-256 of the snapshot it was
computed from. The site updates, so treat the numbers as snapshot-bound and do
not quote them as fixed values.

`trend-example.md` compares two real readings and shows that the dataset changed
between them: 99 → 108 arms, 59,400 → 64,800 cells, and 167 → 153 unsolved items.
The two inputs under `trend/` are aggregate snapshots (`mbx snapshot`), not the
dataset — they hold no per-cell data and are safe to keep.
