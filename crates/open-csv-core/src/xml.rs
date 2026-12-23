//! CSV records → XML conversion: one element per cell, named by the header
//! row (or generated `fieldN` names), escaped and sanitized to valid XML
//! names. Pure string building — no I/O.

use std::collections::HashSet;
use std::fmt::Write as _;

/// Coerce `raw` into a valid XML element name. Invalid characters become
/// `_`, a leading digit/`-`/`.` gets a `_` prefix, names starting with the
/// reserved `xml` prefix get one too, and empty results fall back to
/// `fallback` (itself sanitized).
pub fn element_name(raw: &str, fallback: &str) -> String {
    let mut name = String::with_capacity(raw.len() + 1);
    for c in raw.trim().chars() {
        let ok = c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.');
        name.push(if ok { c } else { '_' });
    }
    // First character must be a letter or '_'.
    if name
        .chars()
        .next()
        .is_some_and(|c| !(c.is_ascii_alphabetic() || c == '_'))
    {
        name.insert(0, '_');
    }
    if name.is_empty() {
        name = fallback.to_string();
    }
    if name.len() >= 3 && name[..3].eq_ignore_ascii_case("xml") {
        name.insert(0, '_');
    }
    name
}

/// Escape text-node content (`&`, `<`, `>` are the characters that can
/// appear literally in a CSV cell).
fn escape_text(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(c),
        }
    }
}

/// Column element names for `headers`: sanitized, deduplicated with `_2`,
/// `_3`… suffixes, `field{n}` fallback for blanks. `width` may exceed
/// `headers.len()` — extra columns continue the `field{n}` sequence.
fn column_names(headers: &[String], width: usize) -> Vec<String> {
    let mut used = HashSet::new();
    (0..width)
        .map(|i| {
            let fallback = format!("field{}", i + 1);
            let base = headers
                .get(i)
                .map(|h| element_name(h, &fallback))
                .unwrap_or(fallback);
            let mut name = base.clone();
            let mut n = 2;
            while !used.insert(name.clone()) {
                name = format!("{base}_{n}");
                n += 1;
            }
            name
        })
        .collect()
}

/// Render `records` (all data rows — the caller skips the header) as an XML
/// document. `headers` supplies element names; rows shorter than `width`
/// emit empty elements, longer rows are truncated to `width`.
pub fn to_xml(
    records: &[csv::StringRecord],
    root: &str,
    row_name: &str,
    headers: &[String],
    width: usize,
) -> String {
    let root = element_name(root, "data");
    let row_name = element_name(row_name, "row");
    let names = column_names(headers, width);

    let mut out = String::with_capacity(records.len() * width * 24 + 256);
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    let _ = writeln!(out, "<{root}>");
    for record in records {
        let _ = writeln!(out, "  <{row_name}>");
        for (i, name) in names.iter().enumerate() {
            let cell = record.get(i).unwrap_or("");
            if cell.is_empty() {
                let _ = writeln!(out, "    <{name}/>");
            } else {
                out.push_str("    <");
                out.push_str(name);
                out.push('>');
                escape_text(cell, &mut out);
                let _ = writeln!(out, "</{name}>");
            }
        }
        let _ = writeln!(out, "  </{row_name}>");
    }
    let _ = writeln!(out, "</{root}>");
    out
}
