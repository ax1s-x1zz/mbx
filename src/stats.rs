//! Aggregation helpers on top of Polars.
//!
//! Group-bys are expressed as `LazyFrame`s and collected back into Rust, where
//! percentages, ratios and ordering are computed. Doing the arithmetic in Rust
//! keeps the reporting rules (rounding, `-` for missing) in one place.

use anyhow::Result;
use polars::prelude::*;

/// Read a string cell, rendering nulls as the empty string.
///
/// Polars returns `StringOwned` rather than `String` for values that are not
/// borrowed from the original chunk (for example after a filter), so both
/// variants must be handled: falling through to `Display` would print the value
/// with surrounding quotes.
pub fn get_str(df: &DataFrame, column: &str, i: usize) -> String {
    match df.column(column).ok().and_then(|c| c.get(i).ok()) {
        Some(AnyValue::String(s)) => s.to_string(),
        Some(AnyValue::StringOwned(s)) => s.to_string(),
        Some(AnyValue::Null) | None => String::new(),
        Some(v) => format!("{v}"),
    }
}

/// Read an integer cell, treating nulls as `0`.
pub fn get_i64(df: &DataFrame, column: &str, i: usize) -> i64 {
    match df.column(column).ok().and_then(|c| c.get(i).ok()) {
        Some(AnyValue::Int64(v)) => v,
        Some(AnyValue::Int32(v)) => v as i64,
        Some(AnyValue::UInt32(v)) => v as i64,
        Some(AnyValue::UInt64(v)) => v as i64,
        _ => 0,
    }
}

/// Read a float cell, treating nulls as `None`.
pub fn get_opt_f64(df: &DataFrame, column: &str, i: usize) -> Option<f64> {
    match df.column(column).ok().and_then(|c| c.get(i).ok()) {
        Some(AnyValue::Float64(v)) => Some(v),
        Some(AnyValue::Float32(v)) => Some(v as f64),
        Some(AnyValue::Int64(v)) => Some(v as f64),
        _ => None,
    }
}

/// `group_by(by)` counting rows into a `cells` column.
pub fn counts(df: &DataFrame, by: &[&str]) -> Result<DataFrame> {
    let keys: Vec<Expr> = by.iter().map(|c| col(*c)).collect();
    let out = df
        .clone()
        .lazy()
        .group_by(keys)
        .agg([len().alias("cells")])
        .collect()?;
    Ok(out)
}

/// Format a float with a fixed number of decimals, `-` for `None`.
pub fn fmt_f64(v: Option<f64>, decimals: usize) -> String {
    match v {
        Some(x) if x.is_finite() => format!("{x:.decimals$}"),
        _ => "-".to_string(),
    }
}

/// Format an integer with thousands separators.
pub fn fmt_i64(v: i64) -> String {
    let neg = v < 0;
    let digits = v.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if neg { format!("-{out}") } else { out }
}

/// Percentage of `part` in `total`, one decimal.
pub fn pct(part: i64, total: i64) -> String {
    if total == 0 {
        return "-".to_string();
    }
    format!("{:.1}", part as f64 * 100.0 / total as f64)
}

/// Convenience: sum of an integer column.
pub fn sum_i64(df: &DataFrame, column: &str) -> i64 {
    df.column(column)
        .ok()
        .and_then(|c| c.i64().ok())
        .map(|ca| ca.into_iter().flatten().sum())
        .unwrap_or(0)
}

/// Convenience: sum of a float column.
pub fn sum_f64(df: &DataFrame, column: &str) -> f64 {
    df.column(column)
        .ok()
        .and_then(|c| c.f64().ok())
        .map(|ca| ca.into_iter().flatten().sum())
        .unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_separator() {
        assert_eq!(fmt_i64(0), "0");
        assert_eq!(fmt_i64(1234), "1,234");
        assert_eq!(fmt_i64(59400), "59,400");
        assert_eq!(fmt_i64(-1234567), "-1,234,567");
    }

    #[test]
    fn pct_handles_zero_total() {
        assert_eq!(pct(0, 0), "-");
        assert_eq!(pct(1, 4), "25.0");
    }

    #[test]
    fn float_formatting() {
        assert_eq!(fmt_f64(Some(1.2345), 2), "1.23");
        assert_eq!(fmt_f64(None, 2), "-");
    }
}
