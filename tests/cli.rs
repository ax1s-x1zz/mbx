//! End-to-end tests driving the real binary against the synthetic fixture.

use std::process::Command;

use serde_json::Value;

fn fixture() -> String {
    format!(
        "{}/tests/fixtures/cells_tiny.json",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn run(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_mbx"))
        .arg("--data")
        .arg(fixture())
        .args(args)
        .output()
        .expect("failed to run mbx");
    assert!(
        out.status.success(),
        "mbx exited with {}\nstderr: {}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("stdout is not utf-8")
}

fn json(args: &[&str]) -> Value {
    let mut full = vec!["--format", "json"];
    full.extend_from_slice(args);
    serde_json::from_str(&run(&full)).expect("output is not json")
}

fn overview_cells(doc: &Value) -> Option<String> {
    let sections = doc["sections"].as_array()?;
    let overview = sections.iter().find(|s| s["title"] == "Overview")?;
    let rows = overview["rows"].as_array()?;
    rows.iter()
        .find(|r| r["metric"] == "cells")
        .map(|r| r["value"].as_str().unwrap_or_default().to_string())
}

#[test]
fn summary_reports_fixture_shape() {
    let doc = json(&["summary"]);
    assert_eq!(overview_cells(&doc).as_deref(), Some("9"));
    assert!(doc["provenance"].as_str().unwrap().contains("9 cells"));
}

#[test]
fn every_report_carries_the_disclaimer() {
    for cmd in ["summary", "failures", "cost", "track-compare", "report"] {
        let text = run(&["--format", "md", cmd]);
        assert!(
            text.contains("Read-only analysis"),
            "`{cmd}` output is missing the disclaimer"
        );
    }
}

#[test]
fn html_report_is_a_document() {
    let text = run(&["--format", "html", "report"]);
    assert!(text.starts_with("<!doctype html>"), "not an html document");
    assert!(text.trim_end().ends_with("</html>"));
    assert!(text.contains("<table>"));
    assert!(text.contains("Read-only analysis"));
}

#[test]
fn failures_include_failed_tool_calls() {
    let doc = json(&["failures"]);
    let sections = doc["sections"].as_array().unwrap();
    let section = sections
        .iter()
        .find(|s| s["title"] == "Failed tool calls")
        .expect("missing failed-calls section");
    let rows = section["rows"].as_array().unwrap();
    // the fixture sets failed_calls on exactly one cell (A|I2, n = 2)
    assert_eq!(rows[0]["value"], "1", "one cell has failed calls");
    assert_eq!(rows[2]["value"], "2", "two failed calls in total");
}

#[test]
fn unsolved_items_are_counted() {
    let text = run(&["items", "--unsolved"]);
    assert!(
        text.contains("1 of 3 items"),
        "expected 1 unsolved item, got:\n{text}"
    );
    assert!(text.contains("I3"));
}

#[test]
fn cost_is_sorted_by_score_per_usd() {
    let doc = json(&["cost", "--sort", "score-per-usd"]);
    let section = &doc["sections"][0];
    let rows = section["rows"].as_array().unwrap();
    assert_eq!(
        rows[0]["arm"], "A",
        "A has the best score/usd in the fixture"
    );
    assert_eq!(rows[2]["arm"], "C", "C scores nothing");
}

#[test]
fn failures_separate_infrastructure() {
    let doc = json(&["failures"]);
    let sections = doc["sections"].as_array().unwrap();
    let cap = sections
        .iter()
        .find(|s| s["title"] == "Capability vs infrastructure")
        .expect("missing capability/infrastructure section");
    let rows = cap["rows"].as_array().unwrap();
    // one measure_excluded cell + one context_exhausted cell in the fixture
    assert_eq!(rows[0]["cells"], "2");
    assert_eq!(rows[1]["cells"], "7");
}

#[test]
fn items_track_filter_limits_scope() {
    let doc = json(&["items", "--track", "T4", "--limit", "100"]);
    let section = &doc["sections"][0];
    let rows = section["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "the fixture has one T4 item");
    assert_eq!(rows[0]["track"], "T4");
    assert!(
        section["note"].as_str().unwrap().contains("in scope"),
        "the note should state the filtered scope"
    );
}

#[test]
fn snapshot_writes_a_trendable_file() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("snap.json");
    let text = run(&["snapshot", "--dest", dest.to_str().unwrap()]);
    assert!(text.contains("Written snapshot"));
    assert!(dest.exists(), "snapshot file was not written");

    // With one snapshot, trend says there is nothing to compare.
    let text = run(&["trend", "--snapshot-dir", dir.path().to_str().unwrap()]);
    assert!(text.contains("only one snapshot"), "unexpected:\n{text}");
}

#[test]
fn trend_reports_deltas_between_snapshots() {
    let dir = tempfile::tempdir().unwrap();
    let snap = |at: &str, cells: i64, cost: f64, unsolved: i64| {
        serde_json::json!({
            "schema": "mbx/snapshot/v1",
            "captured_at": at,
            "source_sha256": "0".repeat(64),
            "source_bytes": 1,
            "cells": cells,
            "arms": 3,
            "items": 3,
            "total_cost": cost,
            "total_out": 0,
            "total_reasoning": 0,
            "tool_calls": 0,
            "tool_errors": 0,
            "tool_timeouts": 0,
            "unsolved_items": unsolved,
            "status": {"done": cells},
            "klass": {"wrong": cells},
            "track": {"T1": cells}
        })
    };
    std::fs::write(
        dir.path().join("a.json"),
        serde_json::to_string(&snap("2026-01-01T00:00:00Z", 100, 10.0, 5)).unwrap(),
    )
    .unwrap();
    std::fs::write(
        dir.path().join("b.json"),
        serde_json::to_string(&snap("2026-02-01T00:00:00Z", 130, 12.5, 3)).unwrap(),
    )
    .unwrap();

    let text = run(&["trend", "--snapshot-dir", dir.path().to_str().unwrap()]);
    assert!(text.contains("Snapshot timeline"));
    assert!(text.contains("30"), "expected a +30 cell delta:\n{text}");
    assert!(
        text.contains("-2"),
        "expected an unsolved delta of -2:\n{text}"
    );
}
