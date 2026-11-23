//! `mbx cost` — per-arm cost efficiency (score per USD, cost per cell).

use anyhow::Result;
use polars::prelude::*;

use crate::data::Snapshot;
use crate::report::{Report, Section};
use crate::stats::{fmt_f64, fmt_i64, get_i64, get_opt_f64, get_str};
use crate::table::Table;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    ScorePerUsd,
    Cost,
    Score,
    CostPerCell,
}

impl SortKey {
    pub fn parse(s: &str) -> Result<Self> {
        match s {
            "score-per-usd" | "efficiency" => Ok(SortKey::ScorePerUsd),
            "cost" => Ok(SortKey::Cost),
            "score" => Ok(SortKey::Score),
            "cost-per-cell" => Ok(SortKey::CostPerCell),
            other => anyhow::bail!(
                "unknown sort `{other}` (expected score-per-usd|cost|score|cost-per-cell)"
            ),
        }
    }
}

struct Row {
    arm: String,
    name: String,
    vendor: String,
    cells: i64,
    score_sum: i64,
    cost_sum: f64,
    mean_score: Option<f64>,
    score_per_usd: Option<f64>,
    cost_per_cell: Option<f64>,
}

pub fn run(s: &Snapshot, sort: SortKey) -> Result<Report> {
    let g =
        s.df.clone()
            .lazy()
            .group_by([col("arm"), col("arm_name"), col("vendor")])
            .agg([
                col("score").sum().alias("score_sum"),
                col("cost").sum().alias("cost_sum"),
                col("score").mean().alias("mean_score"),
                len().alias("cells"),
            ])
            .collect()?;

    let mut rows: Vec<Row> = (0..g.height())
        .map(|i| {
            let cost_sum = get_opt_f64(&g, "cost_sum", i).unwrap_or(0.0);
            let score_sum = get_i64(&g, "score_sum", i);
            let cells = get_i64(&g, "cells", i);
            Row {
                arm: get_str(&g, "arm", i),
                name: get_str(&g, "arm_name", i),
                vendor: get_str(&g, "vendor", i),
                cells,
                score_sum,
                cost_sum,
                mean_score: get_opt_f64(&g, "mean_score", i),
                score_per_usd: if cost_sum > 0.0 {
                    Some(score_sum as f64 / cost_sum)
                } else {
                    None
                },
                cost_per_cell: if cells > 0 {
                    Some(cost_sum / cells as f64)
                } else {
                    None
                },
            }
        })
        .collect();

    match sort {
        SortKey::ScorePerUsd => rows.sort_by(|a, b| cmp_desc(a.score_per_usd, b.score_per_usd)),
        SortKey::Cost => rows.sort_by(|a, b| b.cost_sum.total_cmp(&a.cost_sum)),
        SortKey::Score => rows.sort_by_key(|r| std::cmp::Reverse(r.score_sum)),
        SortKey::CostPerCell => rows.sort_by(|a, b| cmp_desc(a.cost_per_cell, b.cost_per_cell)),
    }

    let mut t = Table::new(vec![
        "arm".into(),
        "name".into(),
        "vendor".into(),
        "cells".into(),
        "score".into(),
        "mean".into(),
        "cost_usd".into(),
        "score/usd".into(),
        "usd/cell".into(),
    ]);
    for r in &rows {
        t.push(vec![
            r.arm.clone(),
            r.name.clone(),
            r.vendor.clone(),
            fmt_i64(r.cells),
            fmt_i64(r.score_sum),
            fmt_f64(r.mean_score, 3),
            fmt_f64(Some(r.cost_sum), 2),
            fmt_f64(r.score_per_usd, 3),
            fmt_f64(r.cost_per_cell, 4),
        ]);
    }

    let note = "`score` is the sum of published per-cell scores; `score/usd` and `usd/cell` \
are derived from the published `cost` field. An arm with `score/usd = -` spent no recorded cost."
        .to_string();
    let mut report = Report::new(
        format!("MathBench cost efficiency (sorted by {:?})", sort),
        s.provenance_line(),
    );
    report.push(Section::new("Per-arm cost efficiency", t).with_note(note));
    Ok(report)
}

fn cmp_desc(a: Option<f64>, b: Option<f64>) -> std::cmp::Ordering {
    match (a, b) {
        (Some(x), Some(y)) => y.total_cmp(&x),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
}
