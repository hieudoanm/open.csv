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
