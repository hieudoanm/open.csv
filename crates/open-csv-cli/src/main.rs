//! `open-csv` — CSV and SQLite toolkit.
//!
//! Thin clap layer; all logic lives in `open-csv-core`.

mod figlet;

mod csv_cmd;
mod sqlite_cmd;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "open-csv",
    version,
    about = "CSV and SQLite toolkit",
    long_about = "Inspect, query and convert CSV files and SQLite databases."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Work with CSV/TSV files.
    Csv {
        #[command(subcommand)]
        command: csv_cmd::CsvCommand,
    },
    /// Work with SQLite databases.
    Sqlite {
        #[command(subcommand)]
        command: sqlite_cmd::SqliteCommand,
    },
}

fn main() -> ExitCode {
    eprintln!("{}", figlet::self_banner());
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Csv { command } => csv_cmd::run(command),
        Command::Sqlite { command } => sqlite_cmd::run(command),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("open-csv: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Shared flag: explicit field delimiter (overrides sniffing).
#[derive(clap::Args)]
pub struct DelimiterArg {
    /// Field delimiter character (default: sniffed from the file).
    #[arg(long, short = 'd')]
    pub delimiter: Option<char>,
}

impl DelimiterArg {
    pub fn byte(&self) -> Option<u8> {
        self.delimiter.map(|c| c as u8)
    }
}

/// Resolve a possibly-relative path and error out early if missing.
pub fn must_exist(path: &Path, what: &str) -> std::io::Result<PathBuf> {
    if path.exists() {
        Ok(path.to_path_buf())
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("{what} not found: {}", path.display()),
        ))
    }
}
