//! CSV/TSV file I/O on top of `open-csv-core` — dialect sniffing on open,
//! flexible-length records on save.

use std::fs;
use std::path::{Path, PathBuf};

use csv::StringRecord;
use open_csv_core::csv::{self as core, CsvError};

/// Load a CSV/TSV file: sniffs the delimiter, returns `(cells, delimiter)`.
/// Rows are padded with empty strings to a uniform width.
pub fn load(path: &Path) -> Result<(Vec<Vec<String>>, u8), CsvError> {
    let records = core::read_records(path, None)?;
    let width = records.iter().map(StringRecord::len).max().unwrap_or(0);
    let rows = records
        .iter()
        .map(|r| {
            let mut row: Vec<String> = r.iter().map(str::to_string).collect();
            row.resize(width, String::new());
            row
        })
        .collect();
    Ok((rows, core::delimiter_of(path)))
}

fn to_records(rows: &[Vec<String>]) -> Vec<StringRecord> {
    rows.iter()
        .map(|row| StringRecord::from(row.clone()))
        .collect()
}

/// Serialize cells and write them with `delimiter` (`b','`, `b'\t'`, …).
pub fn save(path: &Path, rows: &[Vec<String>], delimiter: u8) -> Result<(), CsvError> {
    let records = to_records(rows);
    let mut buf = Vec::new();
    core::write_records(&mut buf, &records, delimiter)?;
    fs::write(path, buf)?;
    Ok(())
}

/// Serialize cells to an in-memory CSV string (used by tests).
pub fn to_string(rows: &[Vec<String>], delimiter: u8) -> Result<String, CsvError> {
    let records = to_records(rows);
    let mut buf = Vec::new();
    core::write_records(&mut buf, &records, delimiter)?;
    String::from_utf8(buf).map_err(|e| CsvError::InvalidInput(e.to_string()))
}

/// Default file name for "Save As" dialogs.
pub fn default_name(path: Option<&PathBuf>) -> String {
    path.and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "untitled.csv".to_string())
}
