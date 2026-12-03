//! Deterministic renderers for findings.

use std::fmt::Write;

use crate::analysis::Finding;

const NOTE: &str = "INP is not measured in the lab; TBT is used as the indicator.";

fn escape_json(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace(['\n', '\r'], " ")
}

/// Renders findings as a JSON document with `count`, `note` and `findings`.
#[must_use]
pub fn render_json(findings: &[Finding]) -> String {
    let mut out = String::from("{\n  \"count\": ");
    out.push_str(&findings.len().to_string());
    out.push_str(",\n  \"note\": \"");
    out.push_str(NOTE);
    out.push_str("\",\n  \"findings\": [");
    for (index, f) in findings.iter().enumerate() {
        out.push_str(if index == 0 { "\n" } else { ",\n" });
        let _ = write!(
            out,
            "    {{\"rule\": \"{}\", \"subject\": \"{}\", \"message\": \"{}\"}}",
            f.rule,
            escape_json(&f.subject),
            escape_json(&f.message)
        );
    }
    if !findings.is_empty() {
        out.push_str("\n  ");
    }
    out.push_str("]\n}\n");
    out
}

/// Renders findings as a Markdown report.
#[must_use]
pub fn render_md(findings: &[Finding]) -> String {
    let mut out = String::from("# Web performance budget review\n\n");
    if findings.is_empty() {
        out.push_str("No findings.\n");
    } else {
        let _ = write!(
            out,
            "Found {} finding(s).\n\n| Rule | Subject | Message |\n|---|---|---|\n",
            findings.len()
        );
        for f in findings {
            let _ = writeln!(
                out,
                "| {} | {} | {} |",
                f.rule,
                cell(&f.subject),
                cell(&f.message)
            );
        }
    }
    out.push('\n');
    out.push_str(NOTE);
    out.push('\n');
    out
}
