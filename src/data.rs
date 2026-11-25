//! Loading and normalising `cells.json` into a Polars `DataFrame`.
//!
//! `cells.json` is a JSON **object keyed by `"<arm>|<item_id>"`**, whose values
//! are the per-cell records. Polars' JSON reader expects records or NDJSON, so
//! we deserialise the object with `serde_json` and build the frame column by
//! column. This keeps the tool tolerant of the fields it does not model.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use polars::prelude::*;
use serde::Deserialize;

/// One cell record. Only the fields we aggregate over are modelled; unknown
/// fields are ignored rather than rejected, because the benchmark is a live
/// dataset and its schema can grow.
#[derive(Debug, Deserialize)]
struct RawCell {
    arm: String,
    arm_name: String,
    vendor: String,
    #[serde(rename = "ref")]
    is_ref: bool,
    item_id: String,
    item_title: String,
    track: String,
    track_label: String,
    score: Option<i64>,
    status: Option<String>,
    status_raw: Option<String>,
    status_label: String,
    klass: String,
    klass_label: String,
    corrected: bool,
    cost: Option<f64>,
    out: Option<i64>,
    reasoning: Option<i64>,
    tok_in: Option<i64>,
    cr: Option<i64>,
    turns: Option<i64>,
    tool_calls: Option<i64>,
    tool_errors: Option<i64>,
    tool_timeouts: Option<i64>,
    wall_s: Option<f64>,
    vendor_s: Option<f64>,
    tool_s: Option<f64>,
    effort: String,
    difficulty: Option<f64>,
    dtier: Option<i64>,
    has_data: bool,
    provenance: String,
    response_models: Option<Vec<String>>,
    failed_calls: Option<FailedCalls>,
    excluded: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct FailedCalls {
    n: i64,
    wall_s: Option<f64>,
    cost: Option<f64>,
}

/// A loaded snapshot: the frame plus the facts needed to state *which* file
/// the numbers came from.
pub struct Snapshot {
    pub df: DataFrame,
    pub path: PathBuf,
    pub bytes: u64,
    pub sha256: String,
    pub cells: usize,
    pub arms: usize,
    pub items: usize,
}

impl Snapshot {
    /// One-line provenance string embedded in every report.
    pub fn provenance_line(&self) -> String {
        format!(
            "source: {} · {} bytes · sha256 {} · {} cells · {} arms · {} items",
            self.path.display(),
            self.bytes,
            &self.sha256[..16.min(self.sha256.len())],
            self.cells,
            self.arms,
            self.items,
        )
    }
}

pub fn load(path: &Path) -> Result<Snapshot> {
    let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let sha256 = sha256_hex(&bytes);

    let map: BTreeMap<String, RawCell> = serde_json::from_slice(&bytes)
        .with_context(|| format!("parsing {} as cells.json", path.display()))?;

    let cells = map.len();
    let arms: std::collections::BTreeSet<&str> = map.values().map(|c| c.arm.as_str()).collect();
    let items: std::collections::BTreeSet<&str> =
        map.values().map(|c| c.item_id.as_str()).collect();

    let mut key = Vec::with_capacity(cells);
    let mut arm = Vec::with_capacity(cells);
    let mut arm_name = Vec::with_capacity(cells);
    let mut vendor = Vec::with_capacity(cells);
    let mut is_ref = Vec::with_capacity(cells);
    let mut item_id = Vec::with_capacity(cells);
    let mut item_title = Vec::with_capacity(cells);
    let mut track = Vec::with_capacity(cells);
    let mut track_label = Vec::with_capacity(cells);
    let mut score = Vec::with_capacity(cells);
    let mut status = Vec::with_capacity(cells);
    let mut status_raw = Vec::with_capacity(cells);
    let mut status_label = Vec::with_capacity(cells);
    let mut klass = Vec::with_capacity(cells);
    let mut klass_label = Vec::with_capacity(cells);
    let mut corrected = Vec::with_capacity(cells);
    let mut cost = Vec::with_capacity(cells);
    let mut out = Vec::with_capacity(cells);
    let mut reasoning = Vec::with_capacity(cells);
    let mut tok_in = Vec::with_capacity(cells);
    let mut cr = Vec::with_capacity(cells);
    let mut turns = Vec::with_capacity(cells);
    let mut tool_calls = Vec::with_capacity(cells);
    let mut tool_errors = Vec::with_capacity(cells);
    let mut tool_timeouts = Vec::with_capacity(cells);
    let mut wall_s = Vec::with_capacity(cells);
    let mut vendor_s = Vec::with_capacity(cells);
    let mut tool_s = Vec::with_capacity(cells);
    let mut effort = Vec::with_capacity(cells);
    let mut difficulty = Vec::with_capacity(cells);
    let mut dtier = Vec::with_capacity(cells);
    let mut has_data = Vec::with_capacity(cells);
    let mut provenance = Vec::with_capacity(cells);
    let mut response_models = Vec::with_capacity(cells);
    let mut failed_calls_n = Vec::with_capacity(cells);
    let mut failed_calls_wall_s = Vec::with_capacity(cells);
    let mut failed_calls_cost = Vec::with_capacity(cells);
    let mut excluded = Vec::with_capacity(cells);

    for (k, c) in &map {
        key.push(k.clone());
        arm.push(c.arm.clone());
        arm_name.push(c.arm_name.clone());
        vendor.push(c.vendor.clone());
        is_ref.push(c.is_ref);
        item_id.push(c.item_id.clone());
        item_title.push(c.item_title.clone());
        track.push(c.track.clone());
        track_label.push(c.track_label.clone());
        score.push(c.score);
        status.push(c.status.clone());
        status_raw.push(c.status_raw.clone());
        status_label.push(c.status_label.clone());
        klass.push(c.klass.clone());
        klass_label.push(c.klass_label.clone());
        corrected.push(c.corrected);
        cost.push(c.cost);
        out.push(c.out);
        reasoning.push(c.reasoning);
        tok_in.push(c.tok_in);
        cr.push(c.cr);
        turns.push(c.turns);
        tool_calls.push(c.tool_calls);
        tool_errors.push(c.tool_errors);
        tool_timeouts.push(c.tool_timeouts);
        wall_s.push(c.wall_s);
        vendor_s.push(c.vendor_s);
        tool_s.push(c.tool_s);
        effort.push(c.effort.clone());
        difficulty.push(c.difficulty);
        dtier.push(c.dtier);
        has_data.push(c.has_data);
        provenance.push(c.provenance.clone());
        response_models.push(c.response_models.as_ref().map(|v| v.join(";")));
        failed_calls_n.push(c.failed_calls.as_ref().map(|f| f.n));
        failed_calls_wall_s.push(c.failed_calls.as_ref().and_then(|f| f.wall_s));
        failed_calls_cost.push(c.failed_calls.as_ref().and_then(|f| f.cost));
        excluded.push(c.excluded);
    }

    let columns: Vec<Series> = vec![
        Series::new(PlSmallStr::from_static("key"), key),
        Series::new(PlSmallStr::from_static("arm"), arm),
        Series::new(PlSmallStr::from_static("arm_name"), arm_name),
        Series::new(PlSmallStr::from_static("vendor"), vendor),
        Series::new(PlSmallStr::from_static("ref"), is_ref),
        Series::new(PlSmallStr::from_static("item_id"), item_id),
        Series::new(PlSmallStr::from_static("item_title"), item_title),
        Series::new(PlSmallStr::from_static("track"), track),
        Series::new(PlSmallStr::from_static("track_label"), track_label),
        Series::new(PlSmallStr::from_static("score"), score),
        Series::new(PlSmallStr::from_static("status"), status),
        Series::new(PlSmallStr::from_static("status_raw"), status_raw),
        Series::new(PlSmallStr::from_static("status_label"), status_label),
        Series::new(PlSmallStr::from_static("klass"), klass),
        Series::new(PlSmallStr::from_static("klass_label"), klass_label),
        Series::new(PlSmallStr::from_static("corrected"), corrected),
        Series::new(PlSmallStr::from_static("cost"), cost),
        Series::new(PlSmallStr::from_static("out"), out),
        Series::new(PlSmallStr::from_static("reasoning"), reasoning),
        Series::new(PlSmallStr::from_static("tok_in"), tok_in),
        Series::new(PlSmallStr::from_static("cr"), cr),
        Series::new(PlSmallStr::from_static("turns"), turns),
        Series::new(PlSmallStr::from_static("tool_calls"), tool_calls),
        Series::new(PlSmallStr::from_static("tool_errors"), tool_errors),
        Series::new(PlSmallStr::from_static("tool_timeouts"), tool_timeouts),
        Series::new(PlSmallStr::from_static("wall_s"), wall_s),
        Series::new(PlSmallStr::from_static("vendor_s"), vendor_s),
        Series::new(PlSmallStr::from_static("tool_s"), tool_s),
        Series::new(PlSmallStr::from_static("effort"), effort),
        Series::new(PlSmallStr::from_static("difficulty"), difficulty),
        Series::new(PlSmallStr::from_static("dtier"), dtier),
        Series::new(PlSmallStr::from_static("has_data"), has_data),
        Series::new(PlSmallStr::from_static("provenance"), provenance),
        Series::new(PlSmallStr::from_static("response_models"), response_models),
        Series::new(PlSmallStr::from_static("failed_calls_n"), failed_calls_n),
        Series::new(
            PlSmallStr::from_static("failed_calls_wall_s"),
            failed_calls_wall_s,
        ),
        Series::new(
            PlSmallStr::from_static("failed_calls_cost"),
            failed_calls_cost,
        ),
        Series::new(PlSmallStr::from_static("excluded"), excluded),
    ];

    let df = DataFrame::new_infer_height(columns.into_iter().map(Into::into).collect())
        .context("building DataFrame")?;

    Ok(Snapshot {
        df,
        path: path.to_path_buf(),
        bytes: bytes.len() as u64,
        sha256,
        cells,
        arms: arms.len(),
        items: items.len(),
    })
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(bytes);
    let out = h.finalize();
    let mut s = String::with_capacity(64);
    for b in out {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cells_tiny.json")
    }

    #[test]
    fn loads_fixture_and_counts() {
        let s = load(&fixture()).unwrap();
        assert_eq!(s.cells, 9);
        assert_eq!(s.arms, 3);
        assert_eq!(s.items, 3);
        assert_eq!(s.df.height(), 9);
        assert_eq!(s.sha256.len(), 64);
    }

    #[test]
    fn nulls_are_preserved() {
        let s = load(&fixture()).unwrap();
        let score = s.df.column("score").unwrap();
        // the fixture has exactly one excluded (score = null) cell
        assert_eq!(score.null_count(), 1);
    }
}
