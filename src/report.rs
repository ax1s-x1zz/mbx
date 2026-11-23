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
}

impl Format {
    pub fn parse(s: &str) -> anyhow::Result<Self> {
        match s {
            "human" | "text" | "table" => Ok(Format::Human),
            "md" | "markdown" => Ok(Format::Markdown),
            "json" => Ok(Format::Json),
            other => anyhow::bail!("unknown format `{other}` (expected human|md|json)"),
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
        }
    }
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
        for f in [Format::Human, Format::Markdown, Format::Json] {
            assert!(r.render(f).contains("Read-only analysis"));
        }
    }

    #[test]
    fn format_parse_rejects_unknown() {
        assert!(Format::parse("xml").is_err());
        assert_eq!(Format::parse("md").unwrap(), Format::Markdown);
    }
}
