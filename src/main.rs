//! `mbx` — a read-only analysis CLI for the public MathBench dataset
//! (`cells.json`). See `README.md` for scope and honesty rules.

mod commands;
mod data;
mod report;
mod snap;
mod stats;
mod table;

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use crate::data::Snapshot;
use crate::report::{Format, Report};

#[derive(Parser)]
#[command(
    name = "mbx",
    version,
    about = "Read-only analysis of the public MathBench dataset (cells.json)",
    long_about = None,
)]
struct Cli {
    /// Path to the MathBench `cells.json` snapshot.
    #[arg(long, global = true, default_value = "cells.json")]
    data: PathBuf,

    /// Output format: human | md | json.
    #[arg(long, global = true, default_value = "human")]
    format: String,

    /// Write output to a file instead of stdout.
    #[arg(long, global = true)]
    out: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Download a `cells.json` snapshot with curl and record its SHA-256.
    Fetch {
        /// URL to download.
        #[arg(long, default_value = "https://mathbench.ai/ko/cells.json")]
        url: String,
        /// Where to write the dataset.
        #[arg(long, default_value = "cells.json")]
        dest: PathBuf,
    },

    /// Dataset shape and the distribution of outcomes.
    Summary,

    /// Decompose outcomes into capability vs infrastructure.
    Failures {
        /// Restrict to one track (T1 = short answer, T4 = Lean).
        #[arg(long)]
        track: Option<String>,
    },

    /// Per-arm cost efficiency.
    Cost {
        /// Sort key: score-per-usd | cost | score | cost-per-cell.
        #[arg(long, default_value = "score-per-usd")]
        sort: String,
    },

    /// Per-item aggregation; optionally only items no arm solved.
    Items {
        /// Show only items where no arm scored.
        #[arg(long)]
        unsolved: bool,
        /// Maximum number of rows to print.
        #[arg(long, default_value_t = 50)]
        limit: usize,
        /// Restrict to one track (T1 = short answer, T4 = Lean).
        #[arg(long)]
        track: Option<String>,
        /// Only items with `difficulty >= N`.
        #[arg(long)]
        min_difficulty: Option<f64>,
    },

    /// Compare short-answer (T1) and Lean (T4) mean scores per arm.
    TrackCompare,

    /// One combined document (summary + failures + cost + track-compare).
    Report,

    /// Write a compact aggregate snapshot for `trend`.
    Snapshot {
        /// Where to write the snapshot JSON.
        #[arg(long, default_value = "snapshots/snapshot.json")]
        dest: PathBuf,
    },

    /// Compare the snapshots in a directory over time.
    Trend {
        /// Directory holding `mbx snapshot` JSON files.
        #[arg(long, default_value = "snapshots")]
        snapshot_dir: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let format = Format::parse(&cli.format)?;

    // `fetch` and `trend` do not read the dataset; the rest do.
    let report: Report = match cli.command {
        Command::Fetch { url, dest } => commands::fetch::run(&url, &dest)?,
        Command::Trend { snapshot_dir } => commands::trend::run(&snapshot_dir)?,
        Command::Snapshot { dest } => commands::snapshot::run(&load(&cli.data)?, &dest)?,
        Command::Summary => commands::summary::run(&load(&cli.data)?)?,
        Command::Failures { track } => {
            commands::failures::run(&load(&cli.data)?, track.as_deref())?
        }
        Command::Cost { sort } => {
            commands::cost::run(&load(&cli.data)?, commands::cost::SortKey::parse(&sort)?)?
        }
        Command::Items {
            unsolved,
            limit,
            track,
            min_difficulty,
        } => commands::items::run(
            &load(&cli.data)?,
            unsolved,
            limit,
            track.as_deref(),
            min_difficulty,
        )?,
        Command::TrackCompare => commands::track_compare::run(&load(&cli.data)?)?,
        Command::Report => commands::report::run(&load(&cli.data)?)?,
    };

    let rendered = report.render(format);
    match &cli.out {
        Some(path) => {
            std::fs::write(path, &rendered)
                .with_context(|| format!("writing {}", path.display()))?;
            eprintln!("wrote {}", path.display());
        }
        None => print!("{rendered}"),
    }
    Ok(())
}

fn load(path: &std::path::Path) -> Result<Snapshot> {
    data::load(path).with_context(|| format!("loading dataset from {}", path.display()))
}
