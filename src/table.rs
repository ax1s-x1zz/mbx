//! Terminal / Markdown / JSON rendering, independent of the data layer.
//!
//! Every command produces a [`Table`]. Keeping rendering separate from Polars
//! means the aggregation code never formats strings and the formatter never
//! knows about the dataset.

/// A rectangular, already-stringified result set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn new(headers: Vec<String>) -> Self {
        Self {
            headers,
            rows: Vec::new(),
        }
    }

    pub fn push(&mut self, row: Vec<String>) {
        self.rows.push(row);
    }

    /// GitHub-flavoured Markdown. Always emits the header row so an empty
    /// result still shows the schema.
    pub fn markdown(&self) -> String {
        let mut out = String::new();
        out.push('|');
        for h in &self.headers {
            out.push(' ');
            out.push_str(h);
            out.push(' ');
            out.push('|');
        }
        out.push('\n');
        out.push('|');
        for _ in &self.headers {
            out.push_str(" --- |");
        }
        out.push('\n');
        for row in &self.rows {
            out.push('|');
            for cell in row {
                out.push(' ');
                out.push_str(&cell.replace('|', "\\|"));
                out.push(' ');
                out.push('|');
            }
            out.push('\n');
        }
        out
    }

    /// Aligned plain-text table. Wide (CJK) glyphs count as two columns.
    pub fn human(&self) -> String {
        let widths = self.widths();
        let mut out = String::new();
        let sep = |w: &[usize]| {
            let mut s = String::from("+-");
            for (i, width) in w.iter().enumerate() {
                s.push_str(&"-".repeat(*width));
                s.push_str(if i + 1 == w.len() { "-+" } else { "-+-" });
            }
            s.push('\n');
            s
        };
        out.push_str(&sep(&widths));
        out.push_str(&render_row(&self.headers, &widths));
        out.push_str(&sep(&widths));
        for row in &self.rows {
            out.push_str(&render_row(row, &widths));
        }
        out.push_str(&sep(&widths));
        out
    }

    /// JSON array of objects, preserving column order.
    pub fn to_json(&self) -> serde_json::Value {
        let rows: Vec<serde_json::Value> = self
            .rows
            .iter()
            .map(|row| {
                let mut obj = serde_json::Map::new();
                for (h, cell) in self.headers.iter().zip(row) {
                    obj.insert(h.clone(), serde_json::Value::String(cell.clone()));
                }
                serde_json::Value::Object(obj)
            })
            .collect();
        serde_json::Value::Array(rows)
    }

    fn widths(&self) -> Vec<usize> {
        let mut widths: Vec<usize> = self.headers.iter().map(|h| display_width(h)).collect();
        for row in &self.rows {
            for (i, cell) in row.iter().enumerate() {
                if i < widths.len() {
                    widths[i] = widths[i].max(display_width(cell));
                }
            }
        }
        widths
    }
}

fn render_row(row: &[String], widths: &[usize]) -> String {
    let mut out = String::from("| ");
    for (i, width) in widths.iter().enumerate() {
        let cell = row.get(i).map(String::as_str).unwrap_or("");
        out.push_str(cell);
        let pad = width.saturating_sub(display_width(cell));
        out.push_str(&" ".repeat(pad));
        out.push_str(if i + 1 == widths.len() { " |" } else { " | " });
    }
    out.push('\n');
    out
}

/// Display width treating East-Asian wide glyphs as 2 columns.
fn display_width(s: &str) -> usize {
    s.chars().map(|c| if is_wide(c) { 2 } else { 1 }).sum()
}

fn is_wide(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x115F
        | 0x2E80..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE4F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1FAFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_escapes_pipes() {
        let mut t = Table::new(vec!["a".into(), "b".into()]);
        t.push(vec!["x|y".into(), "z".into()]);
        let md = t.markdown();
        assert!(md.contains("x\\|y"));
    }

    #[test]
    fn json_preserves_columns() {
        let mut t = Table::new(vec!["n".into(), "v".into()]);
        t.push(vec!["one".into(), "1".into()]);
        let j = t.to_json();
        assert_eq!(j[0]["n"], "one");
        assert_eq!(j[0]["v"], "1");
    }

    #[test]
    fn wide_glyphs_count_twice() {
        assert_eq!(display_width("한글"), 4);
        assert_eq!(display_width("ab"), 2);
    }
}
