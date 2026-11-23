//! `mbx fetch` — download a `cells.json` snapshot and record its SHA-256.
//!
//! This is the only command that touches the network, and it does so only when
//! you ask. To avoid embedding a TLS stack, it delegates the transfer to `curl`
//! and then hashes what landed on disk. Analysis never downloads anything.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::data::sha256_hex;
use crate::report::{Report, Section};
use crate::stats::fmt_i64;
use crate::table::Table;

pub fn run(url: &str, out: &Path) -> Result<Report> {
    let status = Command::new("curl")
        .args(["-sSL", "--fail", "-o"])
        .arg(out)
        .arg(url)
        .status()
        .context("running curl (is it installed?)")?;
    if !status.success() {
        bail!("curl failed with {status} for {url}");
    }

    let bytes = std::fs::read(out).with_context(|| format!("reading {}", out.display()))?;
    let sha = sha256_hex(&bytes);

    let mut t = Table::new(vec!["field".into(), "value".into()]);
    t.push(vec!["url".into(), url.to_string()]);
    t.push(vec!["path".into(), out.display().to_string()]);
    t.push(vec!["bytes".into(), fmt_i64(bytes.len() as i64)]);
    t.push(vec!["sha256".into(), sha.clone()]);

    let mut report = Report::new("MathBench fetch", format!("downloaded {url}"));
    report.push(Section::new("Downloaded snapshot", t).with_note(format!(
        "Recorded sha256 `{}`. Re-running an analysis against the same snapshot should reproduce the same reports; a different sha256 means the dataset changed.",
        &sha[..16.min(sha.len())]
    )));
    Ok(report)
}
