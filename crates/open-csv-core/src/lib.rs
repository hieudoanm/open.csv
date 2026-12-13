//! CSV inspection and SQLite helpers shared by the `open-csv` CLI and the
//! editor extensions.

pub mod csv;
pub mod dbml;
pub mod sqlite;

pub use csv::{ColumnStats, CsvInfo, sniff_delimiter};
pub use sqlite::{ColumnInfo, ForeignKey, IndexInfo, SqliteDb, TableInfo};
