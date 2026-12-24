//! CSV inspection and SQLite helpers shared by the `open-csv` CLI and the
//! editor extensions.

pub mod csv;
pub mod dbml;
pub mod pdf;
pub mod sqlite;
pub mod xml;

pub use csv::{ColumnStats, CsvInfo, sniff_delimiter};
pub use pdf::to_pdf;
pub use sqlite::{ColumnInfo, ForeignKey, IndexInfo, SqliteDb, TableInfo};
pub use xml::{element_name, to_xml, xml_to_csv, xml_to_records};
