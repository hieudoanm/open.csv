//! `open-csv sqlite` subcommands.

use std::path::PathBuf;

use clap::Subcommand;
use open_csv_core::sqlite::{SqliteDb, quote_ident};

use crate::{DelimiterArg, csv_cmd::Result, must_exist};

#[derive(Subcommand)]
pub enum SqliteCommand {
    /// List tables with row counts.
    Tables {
        db: PathBuf,
        /// Emit JSON instead of an aligned table.
        #[arg(long)]
        json: bool,
    },
    /// Show the schema (all tables, or one).
    Schema { db: PathBuf, table: Option<String> },
    /// Run a read query and print JSON rows.
    Query {
        db: PathBuf,
        sql: String,
        /// Max rows to print (default: all).
        #[arg(long)]
        limit: Option<usize>,
    },
    /// Run arbitrary SQL (DDL/DML). Prints affected row count.
    Exec { db: PathBuf, sql: String },
    /// Import a CSV file as a table.
    Import {
        db: PathBuf,
        file: PathBuf,
        /// Target table name (default: file stem).
        #[arg(long)]
        table: Option<String>,
        #[command(flatten)]
        delim: DelimiterArg,
        /// Append to an existing table instead of replacing it.
        #[arg(long)]
        append: bool,
    },
    /// Export a table (or query result) to CSV.
    Export {
        db: PathBuf,
        /// Table name, or a SELECT statement when it starts with SELECT/WITH.
        source: String,
        out: PathBuf,
    },
    /// Show rows of a table as JSON (includes `_tb_rowid` for rowid tables).
    Rows {
        db: PathBuf,
        table: String,
        /// Max rows to print (default: all).
        #[arg(long)]
        limit: Option<usize>,
    },
    /// Update one cell: `open-csv sqlite update db t --rowid N --set col=value`.
    /// Values are parsed as JSON when possible (`12`, `1.5`, `true`, `null`,
    /// `"text"`), otherwise stored as TEXT.
    Update {
        db: PathBuf,
        table: String,
        #[arg(long)]
        rowid: i64,
        /// Column assignment, repeatable: `--set name=Alice --set age=30`.
        #[arg(long = "set", value_name = "COL=VALUE", required = true)]
        sets: Vec<String>,
    },
    /// Insert a row: `--set col=value` per column (repeatable).
    Insert {
        db: PathBuf,
        table: String,
        #[arg(long = "set", value_name = "COL=VALUE")]
        sets: Vec<String>,
    },
    /// Delete one row by rowid.
    Delete {
        db: PathBuf,
        table: String,
        #[arg(long)]
        rowid: i64,
    },
    /// Generate DBML (dbdiagram.io schema) for the whole database.
    Dbml {
        db: PathBuf,
        /// Write to a file instead of stdout.
        #[arg(long, short = 'o')]
        out: Option<PathBuf>,
    },
}

pub fn run(command: SqliteCommand) -> Result<()> {
    match command {
        SqliteCommand::Tables { db, json } => {
            let db = must_exist(&db, "database")?;
            let conn = SqliteDb::open(&db, false)?;
            let tables = conn.tables()?;
            if json {
                println!("{}", serde_json::to_string_pretty(&tables)?);
            } else {
                for t in tables {
                    println!("{:<40} {}", t.name, t.rows);
                }
            }
        }
        SqliteCommand::Schema { db, table } => {
            let db = must_exist(&db, "database")?;
            let conn = SqliteDb::open(&db, false)?;
            match table {
                Some(t) => print_schema(&conn, &t)?,
                None => {
                    for t in conn.tables()? {
                        print_schema(&conn, &t.name)?;
                    }
                }
            }
        }
        SqliteCommand::Query { db, sql, limit } => {
            let db = must_exist(&db, "database")?;
            let conn = SqliteDb::open(&db, false)?;
            let mut rows = conn.query_json(&sql)?;
            if let Some(n) = limit {
                rows.truncate(n);
            }
            if rows.is_empty() {
                println!("(0 rows)");
            } else {
                println!("{}", serde_json::to_string_pretty(&rows)?);
            }
        }
        SqliteCommand::Exec { db, sql } => {
            let db = must_exist(&db, "database")?;
            let conn = SqliteDb::open(&db, false)?;
            let n = conn.execute(&sql)?;
            println!("{n} row(s) affected");
        }
        SqliteCommand::Import {
            db,
            file,
            table,
            delim,
            append,
        } => {
            let db_path = must_exist(&db, "database")?;
            let file = must_exist(&file, "csv")?;
            let table = table.unwrap_or_else(|| table_name_for(&file));
            let conn = SqliteDb::open(&db_path, true)?;
            import_csv(&conn, &file, delim.byte(), &table, append)?;
            let n = conn
                .tables()?
                .into_iter()
                .find(|t| t.name == table)
                .map(|t| t.rows)
                .unwrap_or(0);
            println!("imported {} rows into {table}", n);
        }
        SqliteCommand::Export { db, source, out } => {
            let db = must_exist(&db, "database")?;
            let conn = SqliteDb::open(&db, false)?;
            let is_query = {
                let s = source.trim_start().to_ascii_lowercase();
                s.starts_with("select") || s.starts_with("with")
            };
            let sql = if is_query {
                source.clone()
            } else {
                format!("SELECT * FROM {}", quote_ident(&source)?)
            };
            let rows = conn.query_json(&sql)?;
            if out.as_os_str() == "-" {
                write_csv_stdout(&rows)?;
            } else {
                write_csv(&rows, &out)?;
                println!("wrote {} rows to {}", rows.len(), out.display());
            }
        }
        SqliteCommand::Rows { db, table, limit } => {
            let db = must_exist(&db, "database")?;
            let conn = SqliteDb::open(&db, false)?;
            let rows = conn.rows_json(&table, limit)?;
            if rows.is_empty() {
                println!("(0 rows)");
            } else {
                println!("{}", serde_json::to_string_pretty(&rows)?);
            }
        }
        SqliteCommand::Update {
            db,
            table,
            rowid,
            sets,
        } => {
            let db = must_exist(&db, "database")?;
            let conn = SqliteDb::open(&db, false)?;
            require_rowid(&conn, &table)?;
            let mut changed = 0;
            for (col, val) in parse_sets(&sets)? {
                changed += conn.update_cell(&table, rowid, &col, &val)?;
            }
            println!("{changed} cell(s) updated");
        }
        SqliteCommand::Insert { db, table, sets } => {
            let db = must_exist(&db, "database")?;
            let conn = SqliteDb::open(&db, false)?;
            let values = parse_sets_map(&sets)?;
            let n = conn.insert_row(&table, &values)?;
            println!("{n} row(s) inserted (rowid {})", conn.last_insert_rowid());
        }
        SqliteCommand::Delete { db, table, rowid } => {
            let db = must_exist(&db, "database")?;
            let conn = SqliteDb::open(&db, false)?;
            require_rowid(&conn, &table)?;
            let n = conn.delete_row(&table, rowid)?;
            println!("{n} row(s) deleted");
        }
        SqliteCommand::Dbml { db, out } => {
            let db = must_exist(&db, "database")?;
            let conn = SqliteDb::open(&db, false)?;
            let dbml = open_csv_core::dbml::generate(&conn)?;
            match out {
                Some(path) => {
                    std::fs::write(&path, &dbml)?;
                    println!("wrote {}", path.display());
                }
                None => print!("{dbml}"),
            }
        }
    }
    Ok(())
}

fn require_rowid(conn: &SqliteDb, table: &str) -> Result<()> {
    if conn.has_rowid(table)? {
        Ok(())
    } else {
        Err(format!("table {table} is WITHOUT ROWID — row editing not supported").into())
    }
}

/// Parse `--set col=value` pairs. `value` is JSON-decoded when possible
/// (number, true/false, null, "quoted"), else kept as a raw string.
fn parse_sets(sets: &[String]) -> Result<Vec<(String, serde_json::Value)>> {
    sets.iter().map(|s| parse_set(s)).collect()
}

fn parse_sets_map(sets: &[String]) -> Result<serde_json::Map<String, serde_json::Value>> {
    let mut map = serde_json::Map::new();
    for (k, v) in parse_sets(sets)? {
        map.insert(k, v);
    }
    Ok(map)
}

fn parse_set(s: &str) -> Result<(String, serde_json::Value)> {
    let (col, raw) = s.split_once('=').ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("--set expects COL=VALUE, got {s:?}"),
        )
    })?;
    let col = col.trim().to_string();
    if col.is_empty() {
        return Err("--set has an empty column name".into());
    }
    let value = serde_json::from_str(raw)
        .unwrap_or_else(|_| serde_json::Value::String(raw.trim_matches('"').to_string()));
    Ok((col, value))
}

fn table_name_for(path: &std::path::Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("data")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

fn print_schema(conn: &SqliteDb, table: &str) -> Result<()> {
    let rows = conn.query_json(&format!(
        "SELECT sql FROM sqlite_master WHERE name = '{}'",
        table.replace('\'', "''")
    ))?;
    if let Some(sql) = rows
        .first()
        .and_then(|r| r.get("sql"))
        .and_then(|v| v.as_str())
    {
        println!("{sql};");
        return Ok(());
    }
    println!("-- no such table: {table}");
    Ok(())
}

fn import_csv(
    conn: &SqliteDb,
    file: &std::path::Path,
    delim: Option<u8>,
    table: &str,
    append: bool,
) -> Result<()> {
    use open_csv_core::csv as core_csv;
    let info = core_csv::inspect(file, delim)?;
    let records = core_csv::read_records(file, delim)?;
    if records.is_empty() {
        return Ok(());
    }
    if !append {
        conn.execute(&format!("DROP TABLE IF EXISTS {}", quote_ident(table)?))?;
    }
    conn.create_table_from_headers(table, &info.headers)?;
    let data = if info.has_header {
        &records[1..]
    } else {
        &records[..]
    };
    for rec in data {
        conn.insert_record(table, rec)?;
    }
    Ok(())
}

/// Write JSON rows to CSV using the first row's keys as headers. Column order
/// follows first-seen key order across rows (JSON objects preserve insertion
/// order via serde_json's preserve_order feature only when enabled — so we
/// union keys in first-seen order explicitly).
fn write_csv_stdout(rows: &[serde_json::Value]) -> Result<()> {
    let stdout = std::io::stdout();
    let mut wtr = csv::Writer::from_writer(stdout.lock());
    write_csv_rows(rows, &mut wtr)
}

fn write_csv(rows: &[serde_json::Value], out: &std::path::Path) -> Result<()> {
    let file = std::fs::File::create(out)?;
    let mut wtr = csv::Writer::from_writer(file);
    write_csv_rows(rows, &mut wtr)?;
    wtr.flush()?;
    Ok(())
}

fn write_csv_rows(
    rows: &[serde_json::Value],
    wtr: &mut csv::Writer<impl std::io::Write>,
) -> Result<()> {
    let mut headers: Vec<String> = Vec::new();
    for row in rows {
        if let Some(obj) = row.as_object() {
            for key in obj.keys() {
                if !headers.contains(key) {
                    headers.push(key.clone());
                }
            }
        }
    }
    wtr.write_record(&headers)?;
    for row in rows {
        let obj = row.as_object();
        let rec: Vec<String> = headers
            .iter()
            .map(|h| {
                obj.and_then(|o| o.get(h))
                    .map(|v| match v {
                        serde_json::Value::Null => String::new(),
                        serde_json::Value::String(s) => s.clone(),
                        other => other.to_string(),
                    })
                    .unwrap_or_default()
            })
            .collect();
        wtr.write_record(&rec)?;
    }
    wtr.flush()?;
    Ok(())
}
