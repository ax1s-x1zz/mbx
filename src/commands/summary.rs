//! `mbx summary` — dataset shape and the distribution of outcomes.

use anyhow::Result;

use crate::data::Snapshot;
use crate::report::{Report, Section};
use crate::stats::{counts, fmt_i64, get_i64, get_str, pct, sum_f64, sum_i64};
use crate::table::Table;

pub fn run(s: &Snapshot) -> Result<Report> {
    let mut report = Report::new("MathBench summary", s.provenance_line());

    let mut overview = Table::new(vec!["metric".into(), "value".into()]);
    overview.push(vec!["cells".into(), fmt_i64(s.cells as i64)]);
    overview.push(vec!["arms (models)".into(), fmt_i64(s.arms as i64)]);
    overview.push(vec!["items (questions)".into(), fmt_i64(s.items as i64)]);
    overview.push(vec!["tracks".into(), distinct_joined(s, "track")?]);
    overview.push(vec![
        "total cost (USD)".into(),
        format!("{:.2}", sum_f64(&s.df, "cost")),
    ]);
    overview.push(vec![
        "total output tokens".into(),
        fmt_i64(sum_i64(&s.df, "out")),
    ]);
    overview.push(vec![
        "total reasoning tokens".into(),
        fmt_i64(sum_i64(&s.df, "reasoning")),
    ]);
    overview.push(vec![
        "tool calls".into(),
        fmt_i64(sum_i64(&s.df, "tool_calls")),
    ]);
    overview.push(vec![
        "tool errors".into(),
        fmt_i64(sum_i64(&s.df, "tool_errors")),
    ]);
    overview.push(vec![
        "tool timeouts".into(),
        fmt_i64(sum_i64(&s.df, "tool_timeouts")),
    ]);
    report.push(Section::new("Overview", overview));

    report.push(distribution(s, "Status distribution", "status")?);
    report.push(distribution(s, "Class distribution", "klass")?);
    report.push(track_breakdown(s)?);

    Ok(report)
}

fn distinct_joined(s: &Snapshot, column: &str) -> Result<String> {
    let mut seen: Vec<String> = Vec::new();
    for i in 0..s.df.height() {
        let v = get_str(&s.df, column, i);
        if !seen.contains(&v) {
            seen.push(v);
        }
    }
    seen.sort();
    Ok(seen.join(", "))
}

fn distribution(s: &Snapshot, title: &str, column: &str) -> Result<Section> {
    let c = counts(&s.df, &[column])?;
    let total = s.cells as i64;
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

fn track_breakdown(s: &Snapshot) -> Result<Section> {
    let c = counts(&s.df, &["track", "track_label"])?;
    let total = s.cells as i64;
    let mut rows: Vec<(String, String, i64)> = (0..c.height())
        .map(|i| {
            (
                get_str(&c, "track", i),
                get_str(&c, "track_label", i),
                get_i64(&c, "cells", i),
            )
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));

    let mut t = Table::new(vec![
        "track".into(),
        "label".into(),
        "cells".into(),
        "pct".into(),
    ]);
    for (track, label, v) in rows {
        t.push(vec![track, label, fmt_i64(v), pct(v, total)]);
    }
    Ok(Section::new("Track distribution", t))
}
