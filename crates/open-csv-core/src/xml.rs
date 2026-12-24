//! CSV records ↔ XML conversion. CSV → XML emits one element per cell, named
//! by the header row (or generated `fieldN` names). XML → CSV understands that
//! shape plus generic repeated-row XML and the browser editor's `<row><cell>`
//! export shape.

use std::collections::HashSet;
use std::fmt::Write as _;

use crate::csv::{CsvError, invalid, write_records};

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

#[derive(Debug)]
struct XmlNode {
    name: String,
    text: String,
    children: Vec<XmlNode>,
}

impl XmlNode {
    fn new(name: String) -> Self {
        Self {
            name,
            text: String::new(),
            children: Vec::new(),
        }
    }
}

fn xml_error(error: impl std::fmt::Display) -> CsvError {
    invalid(format!("xml: {error}"))
}

fn append_reference(reference: &str, output: &mut String) -> Result<(), CsvError> {
    let decoded = match reference {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        _ => {
            let value = if let Some(hex) = reference.strip_prefix("#x") {
                u32::from_str_radix(hex, 16).ok()
            } else if let Some(decimal) = reference.strip_prefix('#') {
                decimal.parse::<u32>().ok()
            } else {
                None
            };
            let Some(value) = value.and_then(char::from_u32) else {
                return Err(invalid(format!(
                    "xml: unsupported entity reference &{reference};"
                )));
            };
            value
        }
    };
    output.push(decoded);
    Ok(())
}

fn parse_xml(xml: &str) -> Result<XmlNode, CsvError> {
    use quick_xml::events::Event;

    let mut reader = quick_xml::Reader::from_str(xml);
    let mut stack: Vec<XmlNode> = Vec::new();
    let mut roots = Vec::new();

    loop {
        match reader.read_event().map_err(xml_error)? {
            Event::Start(event) => {
                stack.push(XmlNode::new(event.name().as_ref().to_string()));
            }
            Event::Empty(event) => {
                let node = XmlNode::new(event.name().as_ref().to_string());
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else {
                    roots.push(node);
                }
            }
            Event::End(event) => {
                let name = event.name().as_ref().to_string();
                let Some(node) = stack.pop() else {
                    return Err(invalid(format!("xml: unexpected closing element {name}")));
                };
                if node.name != name {
                    return Err(invalid(format!(
                        "xml: mismatched closing element {name} for {}",
                        node.name
                    )));
                }
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(node);
                } else {
                    roots.push(node);
                }
            }
            Event::Text(event) => {
                if let Some(node) = stack.last_mut() {
                    node.text.push_str(&event.xml10_content());
                }
            }
            Event::CData(event) => {
                if let Some(node) = stack.last_mut() {
                    node.text.push_str(&event.xml10_content());
                }
            }
            Event::GeneralRef(event) => {
                if let Some(node) = stack.last_mut() {
                    append_reference(&event.xml10_content(), &mut node.text)?;
                }
            }
            Event::Comment(_) | Event::Decl(_) | Event::PI(_) | Event::DocType(_) => {}
            Event::Eof => break,
        }
    }

    if !stack.is_empty() {
        return Err(invalid("xml: unclosed element"));
    }
    if roots.len() != 1 {
        return Err(invalid("xml: expected exactly one root element"));
    }
    roots
        .pop()
        .ok_or_else(|| invalid("xml: missing root element"))
}

fn element_children(node: &XmlNode) -> Vec<&XmlNode> {
    node.children.iter().collect()
}

fn repeated_rows<'a>(children: &[&'a XmlNode]) -> Vec<&'a XmlNode> {
    if children.is_empty() {
        return Vec::new();
    }
    let mut counts = std::collections::HashMap::<&str, usize>::new();
    for child in children {
        *counts.entry(child.name.as_str()).or_default() += 1;
    }
    let Some((&name, &count)) = counts.iter().max_by_key(|(_, count)| *count) else {
        return Vec::new();
    };
    if count == children.len() || count > 1 {
        children
            .iter()
            .copied()
            .filter(|child| child.name == name)
            .collect()
    } else {
        Vec::new()
    }
}

fn table_rows(root: &XmlNode) -> Vec<&XmlNode> {
    let direct = element_children(root);
    if direct.len() == 1 {
        let nested = element_children(direct[0]);
        let rows = repeated_rows(&nested);
        if !rows.is_empty() {
            return rows;
        }
    }
    let rows = repeated_rows(&direct);
    if !rows.is_empty() {
        return rows;
    }
    if !direct.is_empty() {
        vec![root]
    } else {
        Vec::new()
    }
}

fn text_content(node: &XmlNode) -> String {
    let mut text = node.text.clone();
    for child in &node.children {
        text.push_str(&text_content(child));
    }
    text
}

fn row_fields(row: &XmlNode) -> Vec<(String, String)> {
    if row.children.is_empty() {
        return vec![("value".to_string(), text_content(row))];
    }
    row.children
        .iter()
        .map(|child| (child.name.clone(), text_content(child)))
        .collect()
}

/// Convert a repeated-row XML document into CSV records. Object-shaped rows
/// (`<row><name>…</name></row>`) produce a header from their element names.
/// Positional rows such as `<row><cell>…</cell></row>` are emitted without a
/// synthetic header so they round-trip as data rows.
pub fn xml_to_records(xml: &str) -> Result<Vec<csv::StringRecord>, CsvError> {
    let root = parse_xml(xml)?;
    let rows = table_rows(&root);
    if rows.is_empty() {
        return Err(invalid("xml: no repeated row elements found"));
    }
    let fields = rows.iter().map(|row| row_fields(row)).collect::<Vec<_>>();
    if fields.iter().any(|row| row.is_empty()) {
        return Err(invalid("xml: row elements have no cells"));
    }

    let unique_per_row = fields.iter().all(|row| {
        let mut names = std::collections::HashSet::new();
        row.iter().all(|(name, _)| names.insert(name))
    });
    let mut field_names = fields
        .iter()
        .flat_map(|row| row.iter().map(|(name, _)| name.as_str()));
    let first_name = field_names.next();
    let uniform_cell_name = first_name == Some("cell") && field_names.all(|name| name == "cell");
    let object_shaped = unique_per_row && !uniform_cell_name;

    let mut records = Vec::new();
    if object_shaped {
        let mut columns = Vec::<String>::new();
        for row in &fields {
            for (name, _) in row {
                if !columns.contains(name) {
                    columns.push(name.clone());
                }
            }
        }
        records.push(csv::StringRecord::from(columns.clone()));
        for row in &fields {
            let values = columns
                .iter()
                .map(|column| {
                    row.iter()
                        .find(|(name, _)| name == column)
                        .map(|(_, value)| value.clone())
                        .unwrap_or_default()
                })
                .collect::<Vec<_>>();
            records.push(csv::StringRecord::from(values));
        }
    } else {
        for row in &fields {
            records.push(csv::StringRecord::from(
                row.iter()
                    .map(|(_, value)| value.clone())
                    .collect::<Vec<_>>(),
            ));
        }
    }
    Ok(records)
}

/// Convert XML text directly to CSV text using `delimiter`.
pub fn xml_to_csv(xml: &str, delimiter: u8) -> Result<String, CsvError> {
    let records = xml_to_records(xml)?;
    let mut output = Vec::new();
    write_records(&mut output, &records, delimiter)?;
    String::from_utf8(output).map_err(|error| invalid(format!("csv utf-8: {error}")))
}
