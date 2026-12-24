//! open-csv — Zed extension.
//!
//! Zed's extension API has no file-write or command-palette surface, so the
//! extension parses CSV/TSV in-process and returns results as slash-command
//! text — the assistant (or the user) can write them where needed.
//!
//! Commands (CSV/TSV — parsed in-process):
//!   /open-csv-inspect <file.csv>   shape: delimiter, rows, columns, header
//!   /open-csv-head <file.csv> [n]  first n rows as CSV text
//!   /open-csv-stats <file.csv>     per-column fill/numeric/min/max/distinct
//!   /open-csv-delete-rows <file.csv> <rows> [write]       transformed CSV/in-place write
//!   /open-csv-delete-columns <file.csv> <columns> [write] transformed CSV/in-place write
//!   /open-csv-move-row <file.csv> <from> <to> [write]     transformed CSV/in-place write
//!   /open-csv-move-column <file.csv> <from> <to> [write]   transformed CSV/in-place write
//!   /open-csv-split <file.csv> <rows> [output-dir]          split via the CLI
//!   /open-csv-xml-to-csv <file.xml> [output.csv]            convert XML via the CLI
//!
//! The optional `write` token delegates to the `open-csv` CLI and rewrites the
//! file in place; without it the transformed CSV is returned as text.
//!
//! SQLite commands (delegated to the `open-csv` CLI on PATH):
//!   /open-csv-sqlite-tables <file.db>
//!   /open-csv-sqlite-rows <file.db> <table> [limit]
//!   /open-csv-sqlite-dbml <file.db>
//!   /open-csv-sqlite-update <file.db> <table> <rowid> <col> <value>
//!   /open-csv-sqlite-insert <file.db> <table> [col=value ...]
//!   /open-csv-sqlite-delete <file.db> <table> <rowid>

use csv::StringRecord;
use zed_extension_api::{self as zed};

struct OpenCsvExtension;

impl zed::Extension for OpenCsvExtension {
    fn new() -> Self {
        Self
    }

    fn run_slash_command(
        &self,
        command: zed::SlashCommand,
        args: Vec<String>,
        worktree: Option<&zed::Worktree>,
    ) -> zed::Result<zed::SlashCommandOutput> {
        let worktree = worktree.ok_or("no worktree available")?;
        if command.name.starts_with("open-csv-sqlite-") {
            return sqlite_command(&command.name, &args, worktree);
        }
        let rel = args
            .first()
            .ok_or("usage: /open-csv-<cmd> <file.csv>")?
            .to_string();
        let root = worktree.root_path();
        let abs = format!("{}/{}", root.trim_end_matches('/'), rel);
        if command.name == "open-csv-xml-to-csv" {
            if !rel.to_lowercase().ends_with(".xml") {
                return Err("expected a .xml path".into());
            }
            let mut cli_args = vec!["csv", "from-xml", &abs];
            let output_path;
            if let Some(output) = args.get(1) {
                output_path = if output.starts_with('/') {
                    output.clone()
                } else {
                    abs_path(worktree, output)
                };
                cli_args.extend(["-o", &output_path]);
            }
            let stdout = run_cli(&cli_args)?;
            if stdout.is_empty() {
                return Ok(text_output(format!("converted {rel} to CSV")));
            }
            return Ok(text_output(stdout));
        }
        if !is_table_file(&rel) {
            return Err("expected a .csv or .tsv path".into());
        }
        if command.name == "open-csv-split" {
            let rows = args.get(1).ok_or("missing rows-per-file count")?;
            let mut cli_args = vec!["csv", "split", &abs, "--rows", rows];
            let output_dir;
            if let Some(dir) = args.get(2) {
                output_dir = if dir.starts_with('/') {
                    dir.clone()
                } else {
                    abs_path(worktree, dir)
                };
                cli_args.extend(["-o", &output_dir]);
            }
            let stdout = run_cli(&cli_args)?;
            return Ok(text_output(stdout));
        }
        let text = worktree
            .read_text_file(&abs)
            .map_err(|e| format!("cannot read {rel}: {e}"))?;
        let delim = sniff_delimiter(&text);
        let records = parse(&text, delim);

        match command.name.as_str() {
            "open-csv-inspect" => inspect(&rel, &records, delim),
            "open-csv-head" => head(&records, args.get(1).and_then(|s| s.parse().ok())),
            "open-csv-stats" => stats(&records),
            "open-csv-delete-rows" => {
                let ranges = args.get(1).ok_or("missing rows (for example: 2,4-6)")?;
                if args.get(2).is_some_and(|arg| arg == "write") {
                    return write_csv_in_place(
                        &rel,
                        &["csv", "delete-rows", &abs, "--rows", ranges, "-o", &abs],
                    );
                }
                let rows = parse_ranges(ranges)?;
                write_output(&delete_rows(&records, &rows)?, delim)
            }
            "open-csv-delete-columns" => {
                let ranges = args.get(1).ok_or("missing columns (for example: 2,4-6)")?;
                if args.get(2).is_some_and(|arg| arg == "write") {
                    return write_csv_in_place(
                        &rel,
                        &[
                            "csv",
                            "delete-columns",
                            &abs,
                            "--columns",
                            ranges,
                            "-o",
                            &abs,
                        ],
                    );
                }
                let columns = parse_ranges(ranges)?;
                write_output(&delete_columns(&records, &columns)?, delim)
            }
            "open-csv-move-row" => {
                let from_arg = args.get(1).ok_or("missing source row")?;
                let to_arg = args.get(2).ok_or("missing destination row")?;
                if args.get(3).is_some_and(|arg| arg == "write") {
                    return write_csv_in_place(
                        &rel,
                        &[
                            "csv", "move-row", &abs, "--from", from_arg, "--to", to_arg, "-o", &abs,
                        ],
                    );
                }
                let from = position(args.get(1), "missing source row")?;
                let to = position(args.get(2), "missing destination row")?;
                let rows = move_row(&records, from, to)?;
                write_output(&rows, delim)
            }
            "open-csv-move-column" => {
                let from_arg = args.get(1).ok_or("missing source column")?;
                let to_arg = args.get(2).ok_or("missing destination column")?;
                if args.get(3).is_some_and(|arg| arg == "write") {
                    return write_csv_in_place(
                        &rel,
                        &[
                            "csv",
                            "move-column",
                            &abs,
                            "--from",
                            from_arg,
                            "--to",
                            to_arg,
                            "-o",
                            &abs,
                        ],
                    );
                }
                let from = position(args.get(1), "missing source column")?;
                let to = position(args.get(2), "missing destination column")?;
                let rows = move_column(&records, from, to)?;
                write_output(&rows, delim)
            }
            other => Err(format!("unknown command: {other}")),
        }
    }
}

fn is_sqlite_file(rel: &str) -> bool {
    let lower = rel.to_lowercase();
    lower.ends_with(".db")
        || lower.ends_with(".sqlite")
        || lower.ends_with(".sqlite3")
        || lower.ends_with(".db3")
        || lower.ends_with(".sdb")
}

/// Resolve a worktree-relative path to absolute.
fn abs_path(worktree: &zed::Worktree, rel: &str) -> String {
    format!(
        "{}/{}",
        worktree.root_path().trim_end_matches('/'),
        rel.trim_start_matches('/')
    )
}

/// Run `open-csv <args>` and return stdout on success.
fn run_cli(args: &[&str]) -> zed::Result<String> {
    let mut cmd = zed::process::Command::new("open-csv").args(args.iter().copied());
    let out = cmd
        .output()
        .map_err(|e| format!("cannot run `open-csv` (is it on PATH?): {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status != Some(0) {
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        return Err(format!(
            "open-csv {} failed: {}",
            args.join(" "),
            stderr.trim()
        ));
    }
    Ok(stdout)
}

/// `/open-csv-sqlite-*` commands — thin wrappers over the CLI.
fn sqlite_command(
    name: &str,
    args: &[String],
    worktree: &zed::Worktree,
) -> zed::Result<zed::SlashCommandOutput> {
    let rel = args
        .first()
        .ok_or("usage: /open-csv-sqlite-<cmd> <file.db> [args]")?
        .to_string();
    if !is_sqlite_file(&rel) {
        return Err("expected a .db/.sqlite/.sqlite3/.db3/.sdb path".into());
    }
    let db = abs_path(worktree, &rel);

    let cli_args: Vec<String> = match name {
        "open-csv-sqlite-tables" => vec!["sqlite".into(), "tables".into(), db],
        "open-csv-sqlite-rows" => {
            let table = args.get(1).ok_or("missing table name")?;
            let mut v = vec!["sqlite".into(), "rows".into(), db, table.clone()];
            if let Some(n) = args.get(2).and_then(|s| s.parse::<usize>().ok()) {
                v.push("--limit".into());
                v.push(n.to_string());
            }
            v
        }
        "open-csv-sqlite-dbml" => vec!["sqlite".into(), "dbml".into(), db],
        "open-csv-sqlite-update" => {
            let (table, rowid, col, value) = (
                args.get(1).ok_or("missing table")?,
                args.get(2).ok_or("missing rowid")?,
                args.get(3).ok_or("missing column")?,
                args.get(4).ok_or("missing value")?,
            );
            vec![
                "sqlite".into(),
                "update".into(),
                db,
                table.clone(),
                "--rowid".into(),
                rowid.clone(),
                "--set".into(),
                format!("{col}={value}"),
            ]
        }
        "open-csv-sqlite-insert" => {
            let table = args.get(1).ok_or("missing table")?;
            let mut v = vec!["sqlite".into(), "insert".into(), db, table.clone()];
            for pair in args.iter().skip(2) {
                v.push("--set".into());
                v.push(pair.clone());
            }
            v
        }
        "open-csv-sqlite-delete" => {
            let (table, rowid) = (
                args.get(1).ok_or("missing table")?,
                args.get(2).ok_or("missing rowid")?,
            );
            vec![
                "sqlite".into(),
                "delete".into(),
                db,
                table.clone(),
                "--rowid".into(),
                rowid.clone(),
            ]
        }
        other => return Err(format!("unknown command: {other}")),
    };

    let refs: Vec<&str> = cli_args.iter().map(String::as_str).collect();
    run_cli(&refs).map(text_output)
}

fn is_table_file(rel: &str) -> bool {
    let lower = rel.to_lowercase();
    lower.ends_with(".csv") || lower.ends_with(".tsv")
}

/// Same scoring approach as open-csv-core: candidate producing the most
/// consistent field count across sample lines wins.
fn sniff_delimiter(text: &str) -> u8 {
    let sample: Vec<&str> = text.lines().take(20).collect();
    let mut best = (b',', 0usize);
    for &d in b",\t;|" {
        let counts: Vec<usize> = sample
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.bytes().filter(|&b| b == d).count() + 1)
            .collect();
        if counts.len() < 2 {
            continue;
        }
        let mode = *counts
            .iter()
            .max_by_key(|&&c| counts.iter().filter(|&&x| x == c).count())
            .unwrap_or(&1);
        let score = mode * 100 + counts.iter().filter(|&&c| c == mode).count();
        if score > best.1 {
            best = (d, score);
        }
    }
    best.0
}

fn parse(text: &str, delim: u8) -> Vec<StringRecord> {
    csv::ReaderBuilder::new()
        .delimiter(delim)
        .flexible(true)
        .has_headers(false)
        .from_reader(text.as_bytes())
        .records()
        .filter_map(|r| r.ok())
        .collect()
}

fn looks_like_header(rec: &StringRecord) -> bool {
    !rec.is_empty()
        && rec
            .iter()
            .all(|c| c.trim().parse::<f64>().is_err() && !c.trim().is_empty())
}

fn write_csv_in_place(rel: &str, args: &[&str]) -> zed::Result<zed::SlashCommandOutput> {
    run_cli(args)?;
    Ok(text_output(format!(
        "updated {rel} in place with `open-csv {}`",
        args[..2].join(" ")
    )))
}

fn parse_ranges(input: &str) -> zed::Result<std::collections::BTreeSet<usize>> {
    let mut indexes = std::collections::BTreeSet::new();
    for part in input.split(',') {
        let part = part.trim();
        if part.is_empty() {
            return Err("empty row/column position".into());
        }
        let (start, end) = if let Some((start, end)) = part.split_once('-') {
            (start.trim(), end.trim())
        } else {
            (part, part)
        };
        let start = start
            .parse::<usize>()
            .map_err(|_| format!("invalid position range: {part}"))?;
        let end = end
            .parse::<usize>()
            .map_err(|_| format!("invalid position range: {part}"))?;
        if start == 0 || end == 0 {
            return Err("positions are 1-based; use 1 or greater".into());
        }
        if start > end {
            return Err(format!("invalid descending position range: {part}"));
        }
        indexes.extend((start - 1)..end);
    }
    Ok(indexes)
}

fn position(value: Option<&String>, missing: &str) -> zed::Result<usize> {
    value
        .ok_or_else(|| missing.to_string())?
        .parse::<usize>()
        .ok()
        .and_then(|n| n.checked_sub(1))
        .ok_or_else(|| "positions are 1-based; use 1 or greater".into())
}

fn delete_rows(
    records: &[StringRecord],
    rows: &std::collections::BTreeSet<usize>,
) -> zed::Result<Vec<StringRecord>> {
    if rows.iter().any(|&row| row >= records.len()) {
        return Err(format!("row position out of range 1..={}", records.len()));
    }
    Ok(records
        .iter()
        .enumerate()
        .filter(|(index, _)| !rows.contains(index))
        .map(|(_, record)| record.clone())
        .collect())
}

fn delete_columns(
    records: &[StringRecord],
    columns: &std::collections::BTreeSet<usize>,
) -> zed::Result<Vec<StringRecord>> {
    let width = records.iter().map(StringRecord::len).max().unwrap_or(0);
    if columns.iter().any(|&column| column >= width) {
        return Err(format!("column position out of range 1..={width}"));
    }
    Ok(records
        .iter()
        .map(|record| {
            StringRecord::from(
                record
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| !columns.contains(index))
                    .map(|(_, value)| value.to_string())
                    .collect::<Vec<_>>(),
            )
        })
        .collect())
}

fn move_row(records: &[StringRecord], from: usize, to: usize) -> zed::Result<Vec<StringRecord>> {
    if from >= records.len() || to >= records.len() {
        return Err(format!("row position out of range 1..={}", records.len()));
    }
    let mut rows = records.to_vec();
    let row = rows.remove(from);
    rows.insert(to, row);
    Ok(rows)
}

fn move_column(records: &[StringRecord], from: usize, to: usize) -> zed::Result<Vec<StringRecord>> {
    let width = records.iter().map(StringRecord::len).max().unwrap_or(0);
    if from >= width || to >= width {
        return Err(format!("column position out of range 1..={width}"));
    }
    Ok(records
        .iter()
        .map(|record| {
            let mut fields = record.iter().map(str::to_string).collect::<Vec<_>>();
            fields.resize(width, String::new());
            let value = fields.remove(from);
            fields.insert(to, value);
            StringRecord::from(fields)
        })
        .collect())
}

fn write_output(records: &[StringRecord], delim: u8) -> zed::Result<zed::SlashCommandOutput> {
    let mut writer = csv::WriterBuilder::new()
        .delimiter(delim)
        .flexible(true)
        .from_writer(Vec::new());
    for record in records {
        writer.write_record(record).map_err(|e| e.to_string())?;
    }
    let bytes = writer.into_inner().map_err(|e| e.to_string())?;
    Ok(text_output(String::from_utf8_lossy(&bytes).into_owned()))
}

fn inspect(rel: &str, records: &[StringRecord], delim: u8) -> zed::Result<zed::SlashCommandOutput> {
    if records.is_empty() {
        return Ok(text_output(format!("{rel}: empty file")));
    }
    let width = records.iter().map(|r| r.len()).max().unwrap_or(0);
    let has_header = looks_like_header(&records[0]);
    let mut out = format!(
        "{rel}\n  delimiter: {}\n  rows: {}\n  columns: {}\n  header: {}\n",
        delim as char,
        records.len().saturating_sub(usize::from(has_header)),
        width,
        has_header
    );
    if has_header {
        out.push_str("  columns:\n");
        for (i, h) in records[0].iter().enumerate() {
            out.push_str(&format!("    [{i}] {h}\n"));
        }
    }
    Ok(text_output(out))
}

fn head(records: &[StringRecord], n: Option<usize>) -> zed::Result<zed::SlashCommandOutput> {
    let n = n.unwrap_or(10).min(1000);
    if records.is_empty() {
        return Ok(text_output("(empty file)".into()));
    }
    let has_header = looks_like_header(&records[0]);
    let mut wtr = csv::Writer::from_writer(Vec::new());
    let data = if has_header {
        let _ = wtr.write_record(&records[0]);
        &records[1..]
    } else {
        records
    };
    for rec in data.iter().take(n) {
        let _ = wtr.write_record(rec);
    }
    let _ = wtr.flush();
    let bytes = wtr.into_inner().map_err(|e| e.to_string())?;
    Ok(text_output(String::from_utf8_lossy(&bytes).into_owned()))
}

fn stats(records: &[StringRecord]) -> zed::Result<zed::SlashCommandOutput> {
    if records.is_empty() {
        return Ok(text_output("(empty file)".into()));
    }
    let has_header = looks_like_header(&records[0]);
    let width = records.iter().map(|r| r.len()).max().unwrap_or(0);
    let data = if has_header { &records[1..] } else { records };
    let mut out =
        String::from("column                nonempty  numeric    min      max    distinct\n");
    for col in 0..width {
        let name = if has_header {
            records[0].get(col).unwrap_or("").to_string()
        } else {
            format!("col{}", col + 1)
        };
        let mut non_empty = 0usize;
        let mut numeric = 0usize;
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        let mut distinct = std::collections::HashSet::new();
        for rec in data {
            let cell = rec.get(col).unwrap_or("").trim();
            if cell.is_empty() {
                continue;
            }
            non_empty += 1;
            distinct.insert(cell.to_string());
            if let Ok(v) = cell.parse::<f64>() {
                numeric += 1;
                min = min.min(v);
                max = max.max(v);
            }
        }
        out.push_str(&format!(
            "{:<20} {:>8} {:>8} {:>8} {:>8} {:>8}\n",
            name,
            non_empty,
            numeric,
            if numeric > 0 {
                format!("{min:.3}")
            } else {
                "-".into()
            },
            if numeric > 0 {
                format!("{max:.3}")
            } else {
                "-".into()
            },
            distinct.len()
        ));
    }
    Ok(text_output(out))
}

fn text_output(text: String) -> zed::SlashCommandOutput {
    zed::SlashCommandOutput {
        text,
        sections: vec![],
    }
}

zed::register_extension!(OpenCsvExtension);
