//! `mbx failures` — decompose outcomes into capability vs infrastructure.
//!
//! The published `status`/`klass` fields mix three different things: real wrong
//! answers, cells the harness deliberately excluded from measurement, and
//! harness failures (context exhaustion, context limits). This command keeps
//! them apart instead of collapsing everything into "not correct".

use anyhow::Result;

use crate::commands::filter_track;
use crate::data::Snapshot;
use crate::report::{Report, Section};
use crate::stats::{counts, fmt_i64, get_i64, get_str, pct};
use crate::table::Table;

pub fn run(s: &Snapshot, track: Option<&str>) -> Result<Report> {
    let df = filter_track(&s.df, track)?;
    let total = df.height() as i64;
    let scope = match track {
        Some(t) => format!("track {t}"),
        None => "all tracks".to_string(),
    };
    let mut report = Report::new(format!("MathBench failures ({scope})"), s.provenance_line());

    report.push(distribution(&df, "By class (klass)", "klass", total)?);
    report.push(distribution(&df, "By status", "status", total)?);
    report.push(infra_summary(&df, total)?);
    report.push(failed_tool_calls(&df, total)?);

    Ok(report)
}

/// The published `failed_calls` object records tool calls that did not return,
/// with their own wall time and cost. It is a harness signal: those calls are not
/// answers, and their cost is spent without producing one.
fn failed_tool_calls(df: &polars::prelude::DataFrame, total: i64) -> Result<Section> {
    use crate::stats::{fmt_f64, sum_f64, sum_i64};
    use polars::prelude::*;

    let with = df
        .clone()
        .lazy()
        .filter(col("failed_calls_n").is_not_null())
        .collect()?;
    let cells_with = with.height() as i64;
    let calls = sum_i64(&with, "failed_calls_n");
    let wall_s = sum_f64(&with, "failed_calls_wall_s");
    let cost = sum_f64(&with, "failed_calls_cost");

    let mut t = Table::new(vec!["metric".into(), "value".into()]);
    t.push(vec!["cells with failed calls".into(), fmt_i64(cells_with)]);
    t.push(vec!["share of cells (pct)".into(), pct(cells_with, total)]);
    t.push(vec!["failed calls (total)".into(), fmt_i64(calls)]);
    t.push(vec![
        "failed-call wall time (h)".into(),
        fmt_f64(Some(wall_s / 3600.0), 1),
    ]);
    t.push(vec![
        "failed-call cost (USD)".into(),
        fmt_f64(Some(cost), 2),
    ]);

    let note = "`failed_calls` counts tool calls that did not return, as published. \
These are harness/tooling events, not model capability, and their cost produces no answer."
        .to_string();
    Ok(Section::new("Failed tool calls", t).with_note(note))
}

fn distribution(
    df: &polars::prelude::DataFrame,
    title: &str,
    column: &str,
    total: i64,
) -> Result<Section> {
    let c = counts(df, &[column])?;
    let mut rows: Vec<(String, i64)> = (0..c.height())
        .map(|i| {
            let raw = get_str(&c, column, i);
            let key = if raw.is_empty() {
                "(null)".to_string()
            } else {
                raw
            };
            (key, get_i64(&c, "cells", i))
        })
        .collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut t = Table::new(vec![column.into(), "cells".into(), "pct".into()]);
    for (key, v) in rows {
        t.push(vec![key, fmt_i64(v), pct(v, total)]);
    }
    Ok(Section::new(title, t))
}

/// Infrastructure statuses: measurement was not a model-capability signal.
const INFRA_STATUSES: [&str; 4] = [
    "measure_excluded",
    "context_exhausted",
    "model_context_limit",
    "harness_invalid",
];

fn infra_summary(df: &polars::prelude::DataFrame, total: i64) -> Result<Section> {
    let c = counts(df, &["status"])?;
    let mut infra = 0i64;
    let mut capability = 0i64;
    for i in 0..c.height() {
        let status = get_str(&c, "status", i);
        let n = get_i64(&c, "cells", i);
        if INFRA_STATUSES.contains(&status.as_str()) {
            infra += n;
        } else {
            capability += n;
        }
    }

    let mut t = Table::new(vec!["bucket".into(), "cells".into(), "pct".into()]);
    t.push(vec![
        "infrastructure (excluded / context / harness)".into(),
        fmt_i64(infra),
        pct(infra, total),
    ]);
    t.push(vec![
        "measured outcomes (done / refused / pending)".into(),
        fmt_i64(capability),
        pct(capability, total),
    ]);

    let note = "`infrastructure` cells did not measure model capability; \
counting them as wrong understates capability and overstates harness robustness."
        .to_string();
    Ok(Section::new("Capability vs infrastructure", t).with_note(note))
}
