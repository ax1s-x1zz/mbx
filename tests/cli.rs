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
