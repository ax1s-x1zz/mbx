//! `mbx track-compare` — are short-answer and Lean-formalisation scores the same
//! capability? Shows each arm's mean score on each track and the gap.

use std::collections::BTreeMap;

use anyhow::Result;
use polars::prelude::*;

use crate::data::Snapshot;
use crate::report::{Report, Section};
use crate::stats::{fmt_f64, get_opt_f64, get_str};
use crate::table::Table;

pub fn run(s: &Snapshot) -> Result<Report> {
    let names = arm_names(s);
    let t1 = by_arm(s, "T1")?;
    let t4 = by_arm(s, "T4")?;

    let arms: Vec<String> = t1.keys().chain(t4.keys()).cloned().collect::<Vec<_>>();
    let mut arms: Vec<String> = arms
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    arms.sort();

    struct Row {
        arm: String,
        name: String,
        t1: Option<f64>,
        t4: Option<f64>,
        delta: Option<f64>,
    }
    let mut rows: Vec<Row> = arms
        .into_iter()
        .map(|arm| {
            let m1 = t1.get(&arm).copied().flatten();
            let m4 = t4.get(&arm).copied().flatten();
            Row {
                name: names.get(&arm).cloned().unwrap_or_default(),
                delta: match (m1, m4) {
                    (Some(x), Some(y)) => Some(y - x),
                    _ => None,
                },
                arm,
                t1: m1,
                t4: m4,
            }
        })
        .collect();

    // Largest Lean-minus-short-answer gap first. The input is already arm-sorted,
    // but the arm id is kept as an explicit final tiebreaker so ties on `delta`
    // never depend on that.
    rows.sort_by(|a, b| {
        b.delta
            .unwrap_or(f64::NEG_INFINITY)
            .total_cmp(&a.delta.unwrap_or(f64::NEG_INFINITY))
            .then_with(|| a.arm.cmp(&b.arm))
    });

    let mut t = Table::new(vec![
        "arm".into(),
        "name".into(),
        "T1_mean".into(),
        "T4_mean".into(),
        "T4-T1".into(),
    ]);
    for r in &rows {
        t.push(vec![
            r.arm.clone(),
            r.name.clone(),
            fmt_f64(r.t1, 3),
            fmt_f64(r.t4, 3),
            fmt_f64(r.delta, 3),
        ]);
    }

    let note = "Means are over cells that carry a score; `measure_excluded` cells are null \
and are ignored by the mean. A non-zero `T4-T1` means the two tracks are not the same capability."
        .to_string();
    let mut report = Report::new("MathBench track comparison (T1 vs T4)", s.provenance_line());
    report.push(Section::new("Per-arm mean score by track", t).with_note(note));
    Ok(report)
}

fn arm_names(s: &Snapshot) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for i in 0..s.df.height() {
        map.entry(get_str(&s.df, "arm", i))
            .or_insert_with(|| get_str(&s.df, "arm_name", i));
    }
    map
}

fn by_arm(s: &Snapshot, track: &str) -> Result<BTreeMap<String, Option<f64>>> {
    let g =
        s.df.clone()
            .lazy()
            .filter(col("track").eq(lit(track.to_string())))
            .group_by([col("arm")])
            .agg([col("score").mean().alias("mean")])
            .collect()?;
    let mut map = BTreeMap::new();
    for i in 0..g.height() {
        map.insert(get_str(&g, "arm", i), get_opt_f64(&g, "mean", i));
    }
    Ok(map)
}
