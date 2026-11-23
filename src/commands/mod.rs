//! One module per subcommand. Each returns a [`crate::report::Report`]; only
//! `main` decides how it is rendered or written.

pub mod cost;
pub mod failures;
pub mod fetch;
pub mod items;
pub mod report;
pub mod snapshot;
pub mod summary;
pub mod track_compare;
pub mod trend;

use anyhow::Result;
use polars::prelude::*;

/// Return `df` restricted to one track (`T1` / `T4`), or unchanged when no
/// track filter is requested.
pub fn filter_track(df: &DataFrame, track: Option<&str>) -> Result<DataFrame> {
    match track {
        None => Ok(df.clone()),
        Some(t) => {
            let out = df
                .clone()
                .lazy()
                .filter(col("track").eq(lit(t.to_string())))
                .collect()?;
            Ok(out)
        }
    }
}
