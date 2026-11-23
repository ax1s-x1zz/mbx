//! A compact, typed snapshot of one dataset reading, plus its timeline.
//!
//! `cells.json` is a point-in-time snapshot and must not be redistributed, so we
//! never store the dataset. A [`MetricSnapshot`] keeps only the aggregate
//! numbers that `trend` compares across readings.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use polars::prelude::*;
use serde::{Deserialize, Serialize};

use crate::data::Snapshot;
use crate::stats::{counts, get_i64, get_opt_f64, get_str, sum_f64, sum_i64};

pub const SCHEMA: &str = "mbx/snapshot/v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricSnapshot {
    pub schema: String,
    pub captured_at: String,
    pub source_sha256: String,
    pub source_bytes: u64,
    pub cells: usize,
    pub arms: usize,
    pub items: usize,
    pub total_cost: f64,
    pub total_out: i64,
    pub total_reasoning: i64,
    pub tool_calls: i64,
    pub tool_errors: i64,
    pub tool_timeouts: i64,
    pub unsolved_items: usize,
    pub status: BTreeMap<String, i64>,
    pub klass: BTreeMap<String, i64>,
    pub track: BTreeMap<String, i64>,
}

impl MetricSnapshot {
    /// Compute the snapshot from a loaded dataset.
    pub fn build(s: &Snapshot) -> Result<Self> {
        let unsolved = unsolved_items(s)?;
        Ok(Self {
            schema: SCHEMA.to_string(),
            captured_at: now_iso8601(),
            source_sha256: s.sha256.clone(),
            source_bytes: s.bytes,
            cells: s.cells,
            arms: s.arms,
            items: s.items,
            total_cost: sum_f64(&s.df, "cost"),
            total_out: sum_i64(&s.df, "out"),
            total_reasoning: sum_i64(&s.df, "reasoning"),
            tool_calls: sum_i64(&s.df, "tool_calls"),
            tool_errors: sum_i64(&s.df, "tool_errors"),
            tool_timeouts: sum_i64(&s.df, "tool_timeouts"),
            unsolved_items: unsolved,
            status: distribution(s, "status")?,
            klass: distribution(s, "klass")?,
            track: distribution(s, "track")?,
        })
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("creating {}", parent.display()))?;
        }
        let text = serde_json::to_string_pretty(self)?;
        std::fs::write(path, text).with_context(|| format!("writing {}", path.display()))?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let snap: MetricSnapshot = serde_json::from_str(&text)
            .with_context(|| format!("{} is not an mbx snapshot", path.display()))?;
        Ok(snap)
    }
}

/// Load every `*.json` snapshot in a directory, ordered by capture time.
pub fn load_dir(dir: &Path) -> Result<Vec<(PathBuf, MetricSnapshot)>> {
    let mut out = Vec::new();
    for entry in
        std::fs::read_dir(dir).with_context(|| format!("reading directory {}", dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        match MetricSnapshot::load(&path) {
            Ok(snap) => out.push((path, snap)),
            Err(_) => continue, // ignore unrelated JSON files
        }
    }
    out.sort_by(|a, b| a.1.captured_at.cmp(&b.1.captured_at));
    Ok(out)
}

fn distribution(s: &Snapshot, column: &str) -> Result<BTreeMap<String, i64>> {
    let c = counts(&s.df, &[column])?;
    let mut map = BTreeMap::new();
    for i in 0..c.height() {
        let raw = get_str(&c, column, i);
        let key = if raw.is_empty() {
            "(null)".to_string()
        } else {
            raw
        };
        map.insert(key, get_i64(&c, "cells", i));
    }
    Ok(map)
}

fn unsolved_items(s: &Snapshot) -> Result<usize> {
    let g =
        s.df.clone()
            .lazy()
            .group_by([col("item_id")])
            .agg([col("score").max().alias("score_max")])
            .collect()?;
    let mut n = 0;
    for i in 0..g.height() {
        if get_opt_f64(&g, "score_max", i).unwrap_or(0.0) == 0.0 {
            n += 1;
        }
    }
    Ok(n)
}

/// Minimal UTC ISO-8601, avoiding a date dependency.
pub fn now_iso8601() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    iso8601_utc(secs)
}

pub fn iso8601_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (y, m, d) = civil_from_days(days);
    let (hh, mm, ss) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso8601_known_values() {
        assert_eq!(iso8601_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso8601_utc(1_763_382_896), "2025-11-17T12:34:56Z");
    }

    #[test]
    fn load_dir_ignores_unrelated_json() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("junk.json"), "{\"not\":\"a snapshot\"}").unwrap();
        let snap = MetricSnapshot {
            schema: SCHEMA.to_string(),
            captured_at: "2026-01-01T00:00:00Z".to_string(),
            source_sha256: "ab".to_string(),
            source_bytes: 1,
            cells: 1,
            arms: 1,
            items: 1,
            total_cost: 0.0,
            total_out: 0,
            total_reasoning: 0,
            tool_calls: 0,
            tool_errors: 0,
            tool_timeouts: 0,
            unsolved_items: 0,
            status: BTreeMap::new(),
            klass: BTreeMap::new(),
            track: BTreeMap::new(),
        };
        snap.save(&dir.path().join("a.json")).unwrap();
        let loaded = load_dir(dir.path()).unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].1.cells, 1);
    }
}
