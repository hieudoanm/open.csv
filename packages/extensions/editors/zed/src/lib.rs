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
        if !is_table_file(&rel) {
            return Err("expected a .csv or .tsv path".into());
        }
        let root = worktree.root_path();
        let abs = format!("{}/{}", root.trim_end_matches('/'), rel);
        let text = worktree
            .read_text_file(&abs)
            .map_err(|e| format!("cannot read {rel}: {e}"))?;
        let delim = sniff_delimiter(&text);
        let records = parse(&text, delim);

        match command.name.as_str() {
            "open-csv-inspect" => inspect(&rel, &records, delim),
            "open-csv-head" => head(&records, args.get(1).and_then(|s| s.parse().ok())),
            "open-csv-stats" => stats(&records),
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
                "sqlite".into(), "update".into(), db, table.clone(),
                "--rowid".into(), rowid.clone(), "--set".into(),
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
                "sqlite".into(), "delete".into(), db, table.clone(),
                "--rowid".into(), rowid.clone(),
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
