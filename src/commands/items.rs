//! `mbx items` — per-item aggregation, and the list of items no arm solved.

use anyhow::Result;
use polars::prelude::*;

use crate::data::Snapshot;
use crate::report::{Report, Section};
use crate::stats::{fmt_f64, fmt_i64, get_i64, get_opt_f64, get_str};
use crate::table::Table;

struct ItemRow {
    id: String,
    title: String,
    track: String,
    difficulty: Option<f64>,
    score_sum: i64,
    score_max: i64,
    mean_score: Option<f64>,
    cells: i64,
}

pub fn run(
    s: &Snapshot,
    unsolved_only: bool,
    limit: usize,
    track: Option<&str>,
    min_difficulty: Option<f64>,
) -> Result<Report> {
    let mut lf = s.df.clone().lazy();
    if let Some(t) = track {
        lf = lf.filter(col("track").eq(lit(t.to_string())));
    }
    if let Some(d) = min_difficulty {
        lf = lf.filter(col("difficulty").gt_eq(lit(d)));
    }
    let g = lf
        .group_by([
            col("item_id"),
            col("item_title"),
            col("track"),
            col("difficulty"),
        ])
        .agg([
            col("score").sum().alias("score_sum"),
            col("score").max().alias("score_max"),
            col("score").mean().alias("mean_score"),
            len().alias("cells"),
        ])
        .collect()?;

    let mut rows: Vec<ItemRow> = (0..g.height())
        .map(|i| ItemRow {
            id: get_str(&g, "item_id", i),
            title: get_str(&g, "item_title", i),
            track: get_str(&g, "track", i),
            difficulty: get_opt_f64(&g, "difficulty", i),
            score_sum: get_i64(&g, "score_sum", i),
            score_max: get_i64(&g, "score_max", i),
            mean_score: get_opt_f64(&g, "mean_score", i),
            cells: get_i64(&g, "cells", i),
        })
        .collect();

    let unsolved_count = rows.iter().filter(|r| r.score_max == 0).count();
    let in_scope = rows.len();
    if unsolved_only {
        rows.retain(|r| r.score_max == 0);
    }
    // Hardest first: lowest max score, then by item id.
    rows.sort_by(|a, b| a.score_max.cmp(&b.score_max).then_with(|| a.id.cmp(&b.id)));

    let shown = rows.len().min(limit);
    let mut t = Table::new(vec![
        "item_id".into(),
        "track".into(),
        "difficulty".into(),
        "score_sum".into(),
        "score_max".into(),
        "mean".into(),
        "cells".into(),
        "title".into(),
    ]);
    for r in rows.iter().take(shown) {
        t.push(vec![
            r.id.clone(),
            r.track.clone(),
            fmt_f64(r.difficulty, 1),
            fmt_i64(r.score_sum),
            fmt_i64(r.score_max),
            fmt_f64(r.mean_score, 3),
            fmt_i64(r.cells),
            r.title.clone(),
        ]);
    }

    let scope = if in_scope == s.items {
        format!("{} items", fmt_i64(s.items as i64))
    } else {
        format!(
            "{} items in scope (of {} total)",
            fmt_i64(in_scope as i64),
            fmt_i64(s.items as i64)
        )
    };
    let note = format!(
        "{} of {} have `score_max = 0` (no arm scored). Showing {} row(s).",
        fmt_i64(unsolved_count as i64),
        scope,
        shown
    );
    let title = if unsolved_only {
        "Items unsolved by every arm"
    } else {
        "Items (lowest max score first)"
    };
    let mut report = Report::new("MathBench items", s.provenance_line());
    report.push(Section::new(title, t).with_note(note));
    Ok(report)
}
