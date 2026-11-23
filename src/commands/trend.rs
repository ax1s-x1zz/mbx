//! `mbx trend` — compare snapshot files over time.
//!
//! Snapshots are the compact summaries written by `mbx snapshot`. Nothing here
//! reads the dataset, so a trend can be produced from small JSON files.

use std::path::Path;

use anyhow::{Result, bail};

use crate::report::{Report, Section};
use crate::snap::{MetricSnapshot, load_dir};
use crate::stats::{fmt_f64, fmt_i64};
use crate::table::Table;

pub fn run(dir: &Path) -> Result<Report> {
    let snaps = load_dir(dir)?;
    if snaps.is_empty() {
        bail!(
            "no mbx snapshots found in {} (write some with `mbx snapshot --out {}/<date>.json`)",
            dir.display(),
            dir.display()
        );
    }

    let mut report = Report::new(
        "MathBench trend",
        format!("{} snapshot(s) from {}", snaps.len(), dir.display()),
    );

    if snaps.len() == 1 {
        report.push(timeline(&snaps));
        report.push(Section::new("Delta", {
            let mut t = Table::new(vec!["metric".into(), "value".into()]);
            t.push(vec![
                "note".into(),
                "only one snapshot: nothing to compare yet".into(),
            ]);
            t
        }));
        return Ok(report);
    }

    report.push(timeline(&snaps));
    report.push(distribution_shift(&snaps));
    Ok(report)
}

/// One row per snapshot, with deltas against the previous snapshot.
fn timeline(snaps: &[(std::path::PathBuf, MetricSnapshot)]) -> Section {
    let mut t = Table::new(vec![
        "captured_at".into(),
        "sha256".into(),
        "cells".into(),
        "arms".into(),
        "items".into(),
        "cost_usd".into(),
        "unsolved".into(),
        "d_cells".into(),
        "d_cost".into(),
        "d_unsolved".into(),
    ]);

    let mut prev: Option<&MetricSnapshot> = None;
    for (_, s) in snaps {
        let short = &s.source_sha256[..16.min(s.source_sha256.len())];
        let (dc, dcost, du) = match prev {
            Some(p) => (
                fmt_i64(s.cells as i64 - p.cells as i64),
                fmt_f64(Some(s.total_cost - p.total_cost), 2),
                fmt_i64(s.unsolved_items as i64 - p.unsolved_items as i64),
            ),
            None => ("-".into(), "-".into(), "-".into()),
        };
        t.push(vec![
            s.captured_at.clone(),
            short.to_string(),
            fmt_i64(s.cells as i64),
            fmt_i64(s.arms as i64),
            fmt_i64(s.items as i64),
            fmt_f64(Some(s.total_cost), 2),
            fmt_i64(s.unsolved_items as i64),
            dc,
            dcost,
            du,
        ]);
        prev = Some(s);
    }

    Section::new("Snapshot timeline", t).with_note(
        "Deltas are against the previous snapshot. A different `sha256` means a different dataset reading."
            .to_string(),
    )
}

/// First vs last, per distribution (status / klass / track).
fn distribution_shift(snaps: &[(std::path::PathBuf, MetricSnapshot)]) -> Section {
    let first = &snaps.first().unwrap().1;
    let last = &snaps.last().unwrap().1;

    let mut t = Table::new(vec![
        "dimension".into(),
        "category".into(),
        "first".into(),
        "last".into(),
        "delta".into(),
    ]);

    for (dim, a, b) in [
        ("status", &first.status, &last.status),
        ("klass", &first.klass, &last.klass),
        ("track", &first.track, &last.track),
    ] {
        let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
        keys.sort();
        keys.dedup();
        for k in keys {
            let av = a.get(k).copied().unwrap_or(0);
            let bv = b.get(k).copied().unwrap_or(0);
            t.push(vec![
                dim.to_string(),
                k.clone(),
                fmt_i64(av),
                fmt_i64(bv),
                fmt_i64(bv - av),
            ]);
        }
    }

    Section::new("Distribution shift (first → last)", t).with_note(
        "Counts are cells. The site updates, so compare readings that came from different `sha256` values only as a signal, not as a fixed quantity."
            .to_string(),
    )
}
