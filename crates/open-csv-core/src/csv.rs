//! CSV reading, dialect sniffing and per-column statistics.

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CsvError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("csv: {0}")]
    Csv(#[from] csv::Error),
}

/// Delimiter candidates tried in order when sniffing a file.
pub const DELIMITER_CANDIDATES: &[u8] = b",\t;|";

/// Sniff the most likely field delimiter for a CSV/TSV file by scoring each
/// candidate on the first few non-empty lines: the winner maximises the number
/// of consistent columns per line.
pub fn sniff_delimiter(path: &Path) -> Result<u8, CsvError> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut sample = String::new();
    let mut line = String::new();
    while sample.lines().count() < 20 {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        sample.push_str(&line);
        if sample.len() > 64 * 1024 {
            break;
        }
    }
    if sample.is_empty() {
        return Ok(b',');
    }

    let mut best = (b',', 0usize);
    for &candidate in DELIMITER_CANDIDATES {
        let mut counts = Vec::new();
        for l in sample.lines().take(20) {
            if l.trim().is_empty() {
                continue;
            }
            counts.push(l.bytes().filter(|&b| b == candidate).count() + 1);
        }
        if counts.len() < 2 {
            continue;
        }
        // Score: prefer delimiters that produce the most columns, then the most
        // consistent column count across lines.
        let mode = mode(&counts);
        let score = mode * 100 + counts.iter().filter(|&&c| c == mode).count();
        if score > best.1 {
            best = (candidate, score);
        }
    }
    Ok(best.0)
}

fn mode(values: &[usize]) -> usize {
    let mut best = (0usize, 0usize);
    for &v in values {
        let n = values.iter().filter(|&&x| x == v).count();
        if n > best.1 {
            best = (v, n);
        }
    }
    best.0
}

/// Open a CSV reader with flexible record lengths and a sniffed (or given)
/// delimiter. Headers are not consumed here — callers decide via
/// [`inspect`]'s heuristic.
pub fn reader_for(path: &Path, delimiter: Option<u8>) -> Result<csv::Reader<File>, CsvError> {
    if !path.exists() {
        return Err(CsvError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("{}: no such file", path.display()),
        )));
    }
    let delim = delimiter.unwrap_or_else(|| sniff_delimiter(path).unwrap_or(b','));
    Ok(csv::ReaderBuilder::new()
        .delimiter(delim)
        .flexible(true)
        .has_headers(false)
        .from_path(path)?)
}

/// Read all records including the header row as the first record.
pub fn read_records(
    path: &Path,
    delimiter: Option<u8>,
) -> Result<Vec<csv::StringRecord>, CsvError> {
    let mut rdr = reader_for(path, delimiter)?;
    let mut records = Vec::new();
    for result in rdr.records() {
        records.push(result?);
    }
    Ok(records)
}

/// The sniffed delimiter for `path` — convenience for callers that already
/// validated the file exists.
pub fn delimiter_of(path: &Path) -> u8 {
    sniff_delimiter(path).unwrap_or(b',')
}

#[derive(Debug, Clone, Serialize)]
pub struct CsvInfo {
    pub path: String,
    pub delimiter: char,
    pub rows: usize,
    pub columns: usize,
    pub has_header: bool,
    pub headers: Vec<String>,
}

/// First record is treated as a header when every non-empty cell fails to
/// parse as a number (covers `name,age` and rejects numeric-only rows).
pub fn looks_like_header(record: &csv::StringRecord) -> bool {
    !record.is_empty()
        && record
            .iter()
            .all(|c| c.trim().parse::<f64>().is_err() && !c.trim().is_empty())
}

/// Inspect a CSV: row/column counts, sniffed delimiter, and header row.
pub fn inspect(path: &Path, delimiter: Option<u8>) -> Result<CsvInfo, CsvError> {
    let delim = delimiter.unwrap_or_else(|| delimiter_of(path));
    let records = read_records(path, Some(delim))?;
    if records.is_empty() {
        return Ok(CsvInfo {
            path: path.display().to_string(),
            delimiter: delim as char,
            rows: 0,
            columns: 0,
            has_header: false,
            headers: Vec::new(),
        });
    }
    let width = records.iter().map(|r| r.len()).max().unwrap_or(0);
    let has_header = looks_like_header(&records[0]);
    let headers = if has_header {
        (0..width)
            .map(|i| records[0].get(i).unwrap_or("").to_string())
            .collect()
    } else {
        (0..width).map(|i| format!("col{}", i + 1)).collect()
    };
    Ok(CsvInfo {
        path: path.display().to_string(),
        delimiter: delim as char,
        rows: records.len().saturating_sub(usize::from(has_header)),
        columns: width,
        has_header,
        headers,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct ColumnStats {
    pub name: String,
    pub index: usize,
    pub non_empty: usize,
    pub numeric: usize,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub distinct: usize,
}

/// Per-column statistics over data rows (first row skipped when it looks like
/// a header, matching [`inspect`]'s heuristic).
pub fn stats(path: &Path, delimiter: Option<u8>) -> Result<Vec<ColumnStats>, CsvError> {
    let info = inspect(path, delimiter)?;
    let records = read_records(path, Some(delimiter.unwrap_or_else(|| delimiter_of(path))))?;
    let data: &[csv::StringRecord] = if info.has_header {
        &records[1..]
    } else {
        &records[..]
    };

    let mut out = Vec::new();
    for col in 0..info.columns {
        let mut non_empty = 0usize;
        let mut numeric = 0usize;
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        let mut values = std::collections::HashSet::new();
        for rec in data {
            let cell = rec.get(col).unwrap_or("").trim();
            if cell.is_empty() {
                continue;
            }
            non_empty += 1;
            values.insert(cell.to_string());
            if let Ok(n) = cell.parse::<f64>() {
                numeric += 1;
                min = min.min(n);
                max = max.max(n);
            }
        }
        out.push(ColumnStats {
            name: info.headers.get(col).cloned().unwrap_or_default(),
            index: col,
            non_empty,
            numeric,
            min: if numeric > 0 { Some(min) } else { None },
            max: if numeric > 0 { Some(max) } else { None },
            distinct: values.len(),
        });
    }
    Ok(out)
}
