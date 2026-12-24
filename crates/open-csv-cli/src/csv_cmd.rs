//! `open-csv csv` subcommands.

use std::path::PathBuf;

use clap::Subcommand;
use open_csv_core::csv as core_csv;
use open_csv_core::sqlite::SqliteDb;

use crate::{DelimiterArg, must_exist};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Subcommand)]
pub enum CsvCommand {
    /// Show file shape: delimiter, rows, columns, header.
    Inspect {
        file: PathBuf,
        #[command(flatten)]
        delim: DelimiterArg,
        /// Emit JSON instead of a table.
        #[arg(long)]
        json: bool,
    },
    /// Print the first N rows (default 10).
    Head {
        file: PathBuf,
        #[arg(short = 'n', long, default_value_t = 10)]
        lines: usize,
        #[command(flatten)]
        delim: DelimiterArg,
    },
    /// Per-column statistics: fill, numeric ratio, min/max, distinct count.
    Stats {
        file: PathBuf,
        #[command(flatten)]
        delim: DelimiterArg,
        #[arg(long)]
        json: bool,
    },
    /// Delete one or more rows. Positions are 1-based line numbers and accept
    /// comma-separated values/ranges such as `2,4-6`.
    DeleteRows {
        file: PathBuf,
        /// Rows to delete (1-based, including any header row).
        #[arg(long)]
        rows: String,
        /// Write to a file instead of stdout.
        #[arg(short = 'o', long)]
        output: Option<PathBuf>,
        #[command(flatten)]
        delim: DelimiterArg,
    },
    /// Delete one or more columns. Positions are 1-based and accept
    /// comma-separated values/ranges such as `2,4-6`.
    DeleteColumns {
        file: PathBuf,
        /// Columns to delete (1-based).
        #[arg(long)]
        columns: String,
        /// Write to a file instead of stdout.
        #[arg(short = 'o', long)]
        output: Option<PathBuf>,
        #[command(flatten)]
        delim: DelimiterArg,
    },
    /// Move one row to another position. Positions are 1-based line numbers,
    /// including any header row.
    MoveRow {
        file: PathBuf,
        /// Row to move (1-based).
        #[arg(long)]
        from: usize,
        /// Destination row position (1-based).
        #[arg(long)]
        to: usize,
        /// Write to a file instead of stdout.
        #[arg(short = 'o', long)]
        output: Option<PathBuf>,
        #[command(flatten)]
        delim: DelimiterArg,
    },
    /// Split a CSV into row-limited chunk files. If present, the header row is
    /// repeated in each chunk and does not count toward the row limit.
    Split {
        file: PathBuf,
        /// Data rows per output file.
        #[arg(long)]
        rows: usize,
        /// Directory for chunks (default: `<file-stem>-parts` beside the input).
        #[arg(short = 'o', long)]
        output_dir: Option<PathBuf>,
        #[command(flatten)]
        delim: DelimiterArg,
    },
    /// Move one column to another position (1-based positions).
    MoveColumn {
        file: PathBuf,
        /// Column to move (1-based).
        #[arg(long)]
        from: usize,
        /// Destination column position (1-based).
        #[arg(long)]
        to: usize,
        /// Write to a file instead of stdout.
        #[arg(short = 'o', long)]
        output: Option<PathBuf>,
        #[command(flatten)]
        delim: DelimiterArg,
    },
    /// Run a SQL query over the CSV (loaded into an in-memory SQLite table
    /// named after the file stem).
    Query {
        file: PathBuf,
        #[arg(long)]
        sql: String,
        #[command(flatten)]
        delim: DelimiterArg,
        /// Table name to expose to SQL (default: file stem).
        #[arg(long)]
        table: Option<String>,
    },
    /// Import a CSV into a SQLite database (creates the table if needed).
    ToSqlite {
        file: PathBuf,
        db: PathBuf,
        /// Target table name (default: file stem).
        #[arg(long)]
        table: Option<String>,
        /// Append rows instead of failing on existing table.
        #[arg(long)]
        append: bool,
        #[command(flatten)]
        delim: DelimiterArg,
    },
    /// Convert the CSV to XML: one element per cell named by the header row
    /// (`field1`, `field2`… when there is none).
    ToXml {
        file: PathBuf,
        /// Write to a file instead of stdout.
        #[arg(short = 'o', long)]
        output: Option<PathBuf>,
        /// Root element name (default: file stem).
        #[arg(long)]
        root: Option<String>,
        /// Row element name (default: "row").
        #[arg(long)]
        row: Option<String>,
        /// Treat the first row as data even when it looks like a header.
        #[arg(long)]
        no_header: bool,
        #[command(flatten)]
        delim: DelimiterArg,
    },
    /// Convert repeated-row XML back to CSV. Object-shaped row children become
    /// the header; positional `<cell>` rows are emitted without one.
    #[command(alias = "xml-to-csv")]
    FromXml {
        file: PathBuf,
        /// Write to a file instead of stdout.
        #[arg(short = 'o', long)]
        output: Option<PathBuf>,
        #[command(flatten)]
        delim: DelimiterArg,
    },
    /// Convert the CSV to a paginated PDF table (A4, monospace columns).
    ToPdf {
        file: PathBuf,
        /// Write to a file instead of stdout.
        #[arg(short = 'o', long)]
        output: Option<PathBuf>,
        /// Document title and page heading (default: file stem).
        #[arg(long)]
        title: Option<String>,
        /// Treat the first row as data even when it looks like a header.
        #[arg(long)]
        no_header: bool,
        #[command(flatten)]
        delim: DelimiterArg,
    },
}

pub fn run(command: CsvCommand) -> Result<()> {
    match command {
        CsvCommand::Inspect { file, delim, json } => {
            let file = must_exist(&file, "csv")?;
            let info = core_csv::inspect(&file, delim.byte())?;
            if json {
                println!("{}", serde_json::to_string_pretty(&info)?);
            } else {
                println!("file:      {}", info.path);
                println!("delimiter: {:?}", info.delimiter);
                println!("rows:      {}", info.rows);
                println!("columns:   {}", info.columns);
                println!("header:    {}", info.has_header);
                for (i, h) in info.headers.iter().enumerate() {
                    println!("  col{i}: {h}");
                }
            }
        }
        CsvCommand::Head { file, lines, delim } => {
            let file = must_exist(&file, "csv")?;
            let info = core_csv::inspect(&file, delim.byte())?;
            let mut rdr = core_csv::reader_for(&file, delim.byte())?;
            let mut out = csv::Writer::from_writer(std::io::stdout());
            let mut count = 0usize;
            for result in rdr.records() {
                if count >= lines {
                    break;
                }
                let rec = result?;
                // Skip the header record when printing data rows.
                if info.has_header && count == 0 {
                    count += 1;
                    continue;
                }
                out.write_record(&rec)?;
                count += 1;
            }
            out.flush()?;
        }
        CsvCommand::Stats { file, delim, json } => {
            let file = must_exist(&file, "csv")?;
            let stats = core_csv::stats(&file, delim.byte())?;
            if json {
                println!("{}", serde_json::to_string_pretty(&stats)?);
            } else {
                println!(
                    "{:<20} {:>6} {:>7} {:>7} {:>7} {:>7}",
                    "column", "rows", "nonempty", "numeric", "min", "max"
                );
                for s in &stats {
                    println!(
                        "{:<20} {:>6} {:>7} {:>7} {:>7} {:>7}",
                        s.name,
                        s.index,
                        s.non_empty,
                        s.numeric,
                        s.min
                            .map(|v| format!("{v:.4}"))
                            .unwrap_or_else(|| "-".into()),
                        s.max
                            .map(|v| format!("{v:.4}"))
                            .unwrap_or_else(|| "-".into()),
                    );
                }
            }
        }
        CsvCommand::DeleteRows {
            file,
            rows,
            output,
            delim,
        } => {
            let rows = parse_ranges(&rows)?;
            transform_file(&file, delim.byte(), output, |records| {
                core_csv::delete_rows(&records, &rows)
            })?;
        }
        CsvCommand::DeleteColumns {
            file,
            columns,
            output,
            delim,
        } => {
            let columns = parse_ranges(&columns)?;
            transform_file(&file, delim.byte(), output, |records| {
                core_csv::delete_columns(&records, &columns)
            })?;
        }
        CsvCommand::MoveRow {
            file,
            from,
            to,
            output,
            delim,
        } => {
            let (from, to) = (one_based(from)?, one_based(to)?);
            transform_file(&file, delim.byte(), output, |records| {
                core_csv::move_row(&records, from, to)
            })?;
        }
        CsvCommand::Split {
            file,
            rows,
            output_dir,
            delim,
        } => {
            let file = must_exist(&file, "csv")?;
            let output_dir = output_dir.unwrap_or_else(|| {
                let stem = file
                    .file_stem()
                    .and_then(|value| value.to_str())
                    .unwrap_or("csv");
                file.with_file_name(format!("{stem}-parts"))
            });
            for path in core_csv::split_file(&file, &output_dir, rows, delim.byte())? {
                println!("{}", path.display());
            }
        }
        CsvCommand::MoveColumn {
            file,
            from,
            to,
            output,
            delim,
        } => {
            let (from, to) = (one_based(from)?, one_based(to)?);
            transform_file(&file, delim.byte(), output, |records| {
                core_csv::move_column(&records, from, to)
            })?;
        }
        CsvCommand::Query {
            file,
            sql,
            delim,
            table,
        } => {
            let file = must_exist(&file, "csv")?;
            let table = table.unwrap_or_else(|| table_name_for(&file));
            let db = SqliteDb::memory()?;
            load_csv_into(&db, &file, delim.byte(), &table, false)?;
            let rows = db.query_json(&sql)?;
            if rows.is_empty() {
                println!("(0 rows)");
            } else {
                println!("{}", serde_json::to_string_pretty(&rows)?);
            }
        }
        CsvCommand::ToSqlite {
            file,
            db,
            table,
            append,
            delim,
        } => {
            let file = must_exist(&file, "csv")?;
            let table = table.unwrap_or_else(|| table_name_for(&file));
            let db = SqliteDb::open(&db, true)?;
            load_csv_into(&db, &file, delim.byte(), &table, append)?;
            let n = db
                .tables()?
                .iter()
                .find(|t| t.name == table)
                .map(|t| t.rows);
            eprintln!("imported {} -> {} rows", file.display(), n.unwrap_or(0));
        }
        CsvCommand::ToXml {
            file,
            output,
            root,
            row,
            no_header,
            delim,
        } => {
            let file = must_exist(&file, "csv")?;
            let info = core_csv::inspect(&file, delim.byte())?;
            let records = core_csv::read_records(&file, delim.byte())?;
            let has_header = info.has_header && !no_header;
            let data = if has_header {
                &records[1..]
            } else {
                &records[..]
            };
            let root = root.unwrap_or_else(|| table_name_for(&file));
            let row = row.unwrap_or_else(|| "row".to_string());
            let xml = open_csv_core::to_xml(data, &root, &row, &info.headers, info.columns);
            if let Some(output) = output {
                std::fs::write(&output, xml)?;
            } else {
                print!("{xml}");
            }
        }
        CsvCommand::FromXml {
            file,
            output,
            delim,
        } => {
            let file = must_exist(&file, "xml")?;
            let xml = std::fs::read_to_string(&file)?;
            let csv = open_csv_core::xml_to_csv(&xml, delim.byte().unwrap_or(b','))?;
            if let Some(output) = output {
                std::fs::write(&output, csv)?;
            } else {
                print!("{csv}");
            }
        }
        CsvCommand::ToPdf {
            file,
            output,
            title,
            no_header,
            delim,
        } => {
            use std::io::Write as _;
            let file = must_exist(&file, "csv")?;
            let info = core_csv::inspect(&file, delim.byte())?;
            let records = core_csv::read_records(&file, delim.byte())?;
            let has_header = info.has_header && !no_header;
            let data = if has_header {
                &records[1..]
            } else {
                &records[..]
            };
            let title = title.unwrap_or_else(|| table_name_for(&file));
            let pdf = open_csv_core::to_pdf(data, &info.headers, info.columns, &title);
            if let Some(output) = output {
                std::fs::write(&output, pdf)?;
            } else {
                std::io::stdout().write_all(&pdf)?;
            }
        }
    }
    Ok(())
}

fn one_based(index: usize) -> Result<usize> {
    index
        .checked_sub(1)
        .ok_or_else(|| "positions are 1-based; use 1 or greater".into())
}

fn parse_ranges(input: &str) -> Result<std::collections::BTreeSet<usize>> {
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
            return Err(format!("invalid descending position range: {part}").into());
        }
        indexes.extend((start - 1)..end);
    }
    if indexes.is_empty() {
        return Err("at least one row/column position is required".into());
    }
    Ok(indexes)
}

fn transform_file(
    file: &std::path::Path,
    delimiter_override: Option<u8>,
    output: Option<PathBuf>,
    transform: impl FnOnce(
        Vec<csv::StringRecord>,
    ) -> std::result::Result<Vec<csv::StringRecord>, core_csv::CsvError>,
) -> Result<()> {
    let file = must_exist(file, "csv")?;
    let delimiter = delimiter_override.unwrap_or_else(|| core_csv::delimiter_of(&file));
    let records = core_csv::read_records(&file, Some(delimiter))?;
    let records = transform(records)?;
    if let Some(output) = output {
        let out = std::fs::File::create(&output)?;
        core_csv::write_records(out, &records, delimiter)?;
    } else {
        core_csv::write_records(std::io::stdout(), &records, delimiter)?;
    }
    Ok(())
}

fn table_name_for(path: &std::path::Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("data")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// Import CSV rows into an existing `SqliteDb` connection.
fn load_csv_into(
    db: &SqliteDb,
    file: &std::path::Path,
    delim: Option<u8>,
    table: &str,
    append: bool,
) -> Result<()> {
    let info = core_csv::inspect(file, delim)?;
    let records = core_csv::read_records(file, delim)?;
    if records.is_empty() {
        return Ok(());
    }
    if !append {
        db.execute(&format!(
            "DROP TABLE IF EXISTS {}",
            open_csv_core::sqlite::quote_ident(table)?
        ))?;
    }
    db.create_table_from_headers(table, &info.headers)?;
    let data = if info.has_header {
        &records[1..]
    } else {
        &records[..]
    };
    for rec in data {
        db.insert_record(table, rec)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::parse_ranges;

    #[test]
    fn parse_ranges_accepts_single_values_and_ranges() {
        let parsed = parse_ranges("1,3-5, 8").unwrap();
        assert_eq!(parsed.into_iter().collect::<Vec<_>>(), vec![0, 2, 3, 4, 7]);
    }

    #[test]
    fn parse_ranges_rejects_zero_descending_and_invalid_input() {
        assert!(parse_ranges("0").is_err());
        assert!(parse_ranges("4-2").is_err());
        assert!(parse_ranges("x").is_err());
        assert!(parse_ranges("").is_err());
    }
}
