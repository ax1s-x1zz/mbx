//! `mbx report` — one document combining summary, failures, cost and track
//! comparison, so a single artifact can be shared.

use anyhow::Result;

use crate::commands::{cost, failures, summary, track_compare};
use crate::data::Snapshot;
use crate::report::Report;

pub fn run(s: &Snapshot) -> Result<Report> {
    let mut out = Report::new("MathBench report", s.provenance_line());
    for section in summary::run(s)?.sections {
        out.push(section);
    }
    for section in failures::run(s, None)?.sections {
        out.push(section);
    }
    for section in cost::run(s, cost::SortKey::ScorePerUsd)?.sections {
        out.push(section);
    }
    for section in track_compare::run(s)?.sections {
        out.push(section);
    }
    Ok(out)
}
