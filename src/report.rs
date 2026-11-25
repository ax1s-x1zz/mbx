//! Report assembly and rendering.
//!
//! A [`Report`] is an ordered list of titled tables plus the provenance of the
//! snapshot it was computed from. Rendering to human / Markdown / JSON all go
//! through here so the disclaimer and provenance are never lost.

use crate::table::Table;

pub const DISCLAIMER: &str = "Read-only analysis of the public MathBench dataset. \
It does not judge benchmark internals and is not a criticism of the benchmark; \
`measure_excluded` and `context_exhausted` are harness/infrastructure signals, \
not model capability. Numbers are a point-in-time snapshot and the site changes.";

#[derive(Debug, Clone)]
pub struct Section {
    pub title: String,
    pub table: Table,
    /// Optional one-line note rendered under the table.
    pub note: Option<String>,
}

impl Section {
    pub fn new(title: impl Into<String>, table: Table) -> Self {
        Self {
            title: title.into(),
            table,
            note: None,
        }
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }
}

#[derive(Debug, Clone)]
pub struct Report {
    pub title: String,
    pub provenance: String,
    pub sections: Vec<Section>,
}

impl Report {
    pub fn new(title: impl Into<String>, provenance: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            provenance: provenance.into(),
            sections: Vec::new(),
        }
    }

    pub fn push(&mut self, section: Section) {
        self.sections.push(section);
    }

    pub fn human(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("# {}\n", self.title));
        out.push_str(&format!("{}\n", self.provenance));
        for s in &self.sections {
            out.push_str(&format!("\n## {}\n", s.title));
            out.push_str(&s.table.human());
            if let Some(note) = &s.note {
                out.push_str(&format!("{note}\n"));
            }
        }
        out.push_str(&format!("\n> {DISCLAIMER}\n"));
        out
    }

    pub fn markdown(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("# {}\n\n", self.title));
        out.push_str(&format!("`{}`\n\n", self.provenance));
        for s in &self.sections {
            out.push_str(&format!("## {}\n\n", s.title));
            out.push_str(&s.table.markdown());
            out.push('\n');
            if let Some(note) = &s.note {
                out.push_str(&format!("{note}\n\n"));
            }
        }
        out.push_str(&format!("> {DISCLAIMER}\n"));
        out
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "title": self.title,
            "provenance": self.provenance,
            "disclaimer": DISCLAIMER,
            "sections": self.sections.iter().map(|s| {
                serde_json::json!({
                    "title": s.title,
                    "note": s.note,
                    "rows": s.table.to_json(),
                })
            }).collect::<Vec<_>>(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Human,
    Markdown,
    Json,
    Html,
}

impl Format {
    pub fn parse(s: &str) -> anyhow::Result<Self> {
        match s {
            "human" | "text" | "table" => Ok(Format::Human),
            "md" | "markdown" => Ok(Format::Markdown),
            "json" => Ok(Format::Json),
            "html" => Ok(Format::Html),
            other => anyhow::bail!("unknown format `{other}` (expected human|md|json|html)"),
        }
    }
}

impl Report {
    pub fn render(&self, format: Format) -> String {
        match format {
            Format::Human => self.human(),
            Format::Markdown => self.markdown(),
            Format::Json => {
                let mut s = serde_json::to_string_pretty(&self.to_json())
                    .unwrap_or_else(|_| "{}".to_string());
                s.push('\n');
                s
            }
            Format::Html => self.html(),
        }
    }

    /// A standalone HTML document. Every cell is escaped; nothing is injected.
    pub fn html(&self) -> String {
        let mut out = String::new();
        out.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n");
        out.push_str("<meta charset=\"utf-8\">\n");
        out.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
        out.push_str(&format!("<title>{}</title>\n", escape(&self.title)));
        out.push_str(
            "<style>\n\
             body{font-family:system-ui,-apple-system,Segoe UI,sans-serif;margin:2rem;line-height:1.45;color:#111}\n\
             h1{font-size:1.4rem} h2{font-size:1.1rem;margin-top:2rem}\n\
             .prov{color:#555;font-size:.85rem;word-break:break-all}\n\
             table{border-collapse:collapse;margin:.5rem 0 1rem;font-size:.9rem}\n\
             th,td{border:1px solid #ddd;padding:.25rem .5rem;text-align:left;vertical-align:top}\n\
             th{background:#f4f4f4}\n\
             tr:nth-child(even) td{background:#fafafa}\n\
             .note{color:#555;font-size:.85rem} .disclaimer{color:#555;font-size:.85rem;margin-top:2rem;border-top:1px solid #ddd;padding-top:.75rem}\n\
             </style>\n</head>\n<body>\n",
        );
        out.push_str(&format!("<h1>{}</h1>\n", escape(&self.title)));
        out.push_str(&format!(
            "<p class=\"prov\">{}</p>\n",
            escape(&self.provenance)
        ));

        for section in &self.sections {
            out.push_str(&format!("<h2>{}</h2>\n", escape(&section.title)));
            out.push_str("<table>\n<thead><tr>");
            for h in &section.table.headers {
                out.push_str(&format!("<th>{}</th>", escape(h)));
            }
            out.push_str("</tr></thead>\n<tbody>\n");
            for row in &section.table.rows {
                out.push_str("<tr>");
                for cell in row {
                    out.push_str(&format!("<td>{}</td>", escape(cell)));
                }
                out.push_str("</tr>\n");
            }
            out.push_str("</tbody>\n</table>\n");
            if let Some(note) = &section.note {
                out.push_str(&format!("<p class=\"note\">{}</p>\n", escape(note)));
            }
        }

        out.push_str(&format!(
            "<p class=\"disclaimer\">{}</p>\n</body>\n</html>\n",
            escape(DISCLAIMER)
        ));
        out
    }
}

/// Minimal HTML escaping for text and attribute values.
fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Report {
        let mut t = Table::new(vec!["a".into()]);
        t.push(vec!["1".into()]);
        let mut r = Report::new("T", "prov");
        r.push(Section::new("S", t));
        r
    }

    #[test]
    fn all_formats_carry_disclaimer() {
        let r = sample();
        for f in [Format::Human, Format::Markdown, Format::Json, Format::Html] {
            assert!(r.render(f).contains("Read-only analysis"));
        }
    }

    #[test]
    fn html_is_a_document_with_a_table() {
        let html = sample().render(Format::Html);
        assert!(html.starts_with("<!doctype html>"));
        assert!(html.trim_end().ends_with("</html>"));
        assert!(html.contains("<table>"));
    }

    #[test]
    fn escape_neutralises_markup() {
        assert_eq!(escape("<b>&\"'"), "&lt;b&gt;&amp;&quot;&#39;");
        assert_eq!(escape("plain"), "plain");
    }

    #[test]
    fn format_parse_rejects_unknown() {
        assert!(Format::parse("xml").is_err());
        assert_eq!(Format::parse("md").unwrap(), Format::Markdown);
        assert_eq!(Format::parse("html").unwrap(), Format::Html);
    }
}
