//! `mbx snapshot` — write a compact, typed summary of one reading.

use std::path::Path;

use anyhow::Result;

use crate::data::Snapshot;
use crate::report::{Report, Section};
use crate::snap::MetricSnapshot;
use crate::stats::fmt_i64;
use crate::table::Table;

pub fn run(s: &Snapshot, out: &Path) -> Result<Report> {
    let snap = MetricSnapshot::build(s)?;
    snap.save(out)?;

    let short_sha = &snap.source_sha256[..16.min(snap.source_sha256.len())];
    let mut t = Table::new(vec!["metric".into(), "value".into()]);
    t.push(vec!["captured_at".into(), snap.captured_at.clone()]);
    t.push(vec!["source sha256".into(), short_sha.to_string()]);
    t.push(vec!["cells".into(), fmt_i64(snap.cells as i64)]);
    t.push(vec!["arms".into(), fmt_i64(snap.arms as i64)]);
    t.push(vec!["items".into(), fmt_i64(snap.items as i64)]);
    t.push(vec![
        "unsolved items".into(),
        fmt_i64(snap.unsolved_items as i64),
    ]);
    t.push(vec![
        "total cost (USD)".into(),
        format!("{:.2}", snap.total_cost),
    ]);

    let mut report = Report::new(
        "MathBench snapshot",
        format!("written to {}", out.display()),
    );
    report.push(
        Section::new("Written snapshot", t).with_note(
            "This file holds aggregates only; the dataset itself is never stored or redistributed."
                .to_string(),
        ),
    );
    Ok(report)
}
