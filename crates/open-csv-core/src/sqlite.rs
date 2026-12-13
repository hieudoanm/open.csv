//! SQLite helpers: open/create databases, list tables, run queries.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags, params};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SqliteError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid identifier: {0}")]
    BadIdent(String),
}

/// Quote an identifier for safe interpolation into DDL/DML. Only
/// `[A-Za-z0-9_]` passes through unquoted; everything else is `"`-escaped.
pub fn quote_ident(name: &str) -> Result<String, SqliteError> {
    if name.is_empty() || name.len() > 128 {
        return Err(SqliteError::BadIdent(name.to_string()));
    }
    if name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        Ok(name.to_string())
    } else {
        Ok(format!("\"{}\"", name.replace('"', "\"\"")))
    }
}

#[derive(Debug)]
pub struct SqliteDb {
    conn: Connection,
    pub path: PathBuf,
}

impl SqliteDb {
    /// Open an existing database read-write, or create it when `create` is set.
    pub fn open(path: &Path, create: bool) -> Result<Self, SqliteError> {
        let flags = if create {
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_URI
        } else {
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_URI
        };
        let conn = Connection::open_with_flags(path, flags)?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        Ok(Self {
            conn,
            path: path.to_path_buf(),
        })
    }

    /// In-memory database — used by `csv query` to run SQL over imported rows.
    pub fn memory() -> Result<Self, SqliteError> {
        Ok(Self {
            conn: Connection::open_in_memory()?,
            path: PathBuf::from(":memory:"),
        })
    }

    pub fn execute(&self, sql: &str) -> Result<usize, SqliteError> {
        Ok(self.conn.execute(sql, params![])?)
    }

    /// Run a query and return rows as JSON-ish string records.
    pub fn query_json(&self, sql: &str) -> Result<Vec<serde_json::Value>, SqliteError> {
        let mut stmt = self.conn.prepare(sql)?;
        let cols: Vec<String> = stmt.column_names().map(|s| s.to_string()).collect();
        let mut rows = stmt.query([])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let mut obj = serde_json::Map::new();
            for (i, name) in cols.iter().enumerate() {
                let v = row.get_ref(i)?;
                let val = match v {
                    rusqlite::types::ValueRef::Null => serde_json::Value::Null,
                    rusqlite::types::ValueRef::Integer(n) => serde_json::Value::from(n),
                    rusqlite::types::ValueRef::Real(f) => serde_json::Value::from(f),
                    rusqlite::types::ValueRef::Text(t) => {
                        serde_json::Value::from(String::from_utf8_lossy(t).into_owned())
                    }
                    rusqlite::types::ValueRef::Blob(b) => {
                        serde_json::Value::from(format!("<blob {} bytes>", b.len()))
                    }
                };
                obj.insert(name.clone(), val);
            }
            out.push(serde_json::Value::Object(obj));
        }
        Ok(out)
    }

    /// List user tables (excludes `sqlite_*` internals).
    pub fn tables(&self) -> Result<Vec<TableInfo>, SqliteError> {
        let mut stmt = self.conn.prepare(
            "SELECT name FROM sqlite_master \
             WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )?;
        let names = stmt
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        let mut out = Vec::new();
        for name in names {
            let rows: i64 = self.conn.query_row(
                &format!("SELECT COUNT(*) FROM {}", quote_ident(&name)?),
                [],
                |r| r.get(0),
            )?;
            out.push(TableInfo {
                name,
                rows: rows as u64,
            });
        }
        Ok(out)
    }

    /// CREATE TABLE IF NOT EXISTS for CSV import — all columns TEXT, then
    /// callers may ALTER for typed imports later.
    pub fn create_table_from_headers(
        &self,
        table: &str,
        headers: &[String],
    ) -> Result<(), SqliteError> {
        let t = quote_ident(table)?;
        let mut cols = Vec::with_capacity(headers.len());
        for (i, h) in headers.iter().enumerate() {
            let name = if h.trim().is_empty() {
                format!("col{}", i + 1)
            } else {
                h.trim().to_string()
            };
            cols.push(format!("{} TEXT", quote_ident(&name)?));
        }
        let cols = cols.join(", ");
        self.execute(&format!("CREATE TABLE IF NOT EXISTS {t} ({cols})"))?;
        Ok(())
    }

    /// Column metadata for `table` via `PRAGMA table_info`, in column order.
    pub fn columns(&self, table: &str) -> Result<Vec<ColumnInfo>, SqliteError> {
        let t = quote_ident(table)?;
        let mut stmt = self.conn.prepare(&format!("PRAGMA table_info({t})"))?;
        let rows = stmt.query_map([], |r| {
            Ok(ColumnInfo {
                cid: r.get(0)?,
                name: r.get(1)?,
                decl_type: r.get::<_, String>(2).unwrap_or_default(),
                not_null: r.get::<_, i64>(3)? != 0,
                default: r.get::<_, Option<String>>(4)?,
                pk: r.get::<_, i64>(5)? as u32,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Index definitions for `table` via `PRAGMA index_list` + `index_info`.
    pub fn indexes(&self, table: &str) -> Result<Vec<IndexInfo>, SqliteError> {
        let t = quote_ident(table)?;
        let mut stmt = self.conn.prepare(&format!("PRAGMA index_list({t})"))?;
        struct Raw {
            name: String,
            unique: bool,
            origin: String,
        }
        let raws = stmt
            .query_map([], |r| {
                Ok(Raw {
                    name: r.get(1)?,
                    unique: r.get::<_, i64>(2)? != 0,
                    origin: r.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        drop(stmt);
        let mut out = Vec::new();
        for raw in raws {
            let iname = quote_ident(&raw.name)?;
            let mut istmt = self.conn.prepare(&format!("PRAGMA index_info({iname})"))?;
            let cols = istmt
                .query_map([], |r| r.get::<_, Option<String>>(2))?
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .flatten()
                .collect();
            out.push(IndexInfo {
                name: raw.name,
                unique: raw.unique,
                origin: raw.origin,
                columns: cols,
            });
        }
        Ok(out)
    }

    /// Foreign keys declared on `table` via `PRAGMA foreign_key_list`.
    pub fn foreign_keys(&self, table: &str) -> Result<Vec<ForeignKey>, SqliteError> {
        let t = quote_ident(table)?;
        let mut stmt = self
            .conn
            .prepare(&format!("PRAGMA foreign_key_list({t})"))?;
        let rows = stmt.query_map([], |r| {
            Ok(ForeignKey {
                from: r.get(3)?,
                referenced_table: r.get(2)?,
                to: r.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Whether `table` has an implicit `rowid` (i.e. not WITHOUT ROWID).
    pub fn has_rowid(&self, table: &str) -> Result<bool, SqliteError> {
        let row = self.conn.query_row(
            "SELECT sql FROM sqlite_master WHERE type='table' AND name=?1",
            params![table],
            |r| r.get::<_, Option<String>>(0),
        )?;
        Ok(!row
            .map(|s| s.to_ascii_uppercase().contains("WITHOUT ROWID"))
            .unwrap_or(false))
    }

    /// Read rows from `table` as JSON objects. Rowid tables get a
    /// `"_tb_rowid"` field — the stable identity used by update/delete.
    /// WITHOUT ROWID tables are read-only (no `_tb_rowid`).
    pub fn rows_json(
        &self,
        table: &str,
        limit: Option<usize>,
    ) -> Result<Vec<serde_json::Value>, SqliteError> {
        let t = quote_ident(table)?;
        let rowid = if self.has_rowid(table)? {
            "rowid AS \"_tb_rowid\", "
        } else {
            ""
        };
        let sql = format!("SELECT {rowid}* FROM {t}");
        let sql = match limit {
            Some(n) => format!("{sql} LIMIT {n}"),
            None => sql,
        };
        self.query_json(&sql)
    }

    /// Update one column of one row (rowid-addressed).
    pub fn update_cell(
        &self,
        table: &str,
        rowid: i64,
        column: &str,
        value: &serde_json::Value,
    ) -> Result<usize, SqliteError> {
        let t = quote_ident(table)?;
        let c = quote_ident(column)?;
        let v = json_to_value(value);
        Ok(self.conn.execute(
            &format!("UPDATE {t} SET {c} = ?1 WHERE rowid = ?2"),
            rusqlite::params![v, rowid],
        )?)
    }

    /// Insert a row built from a JSON object (keys = column names).
    /// Missing columns get their defaults; unknown keys are ignored.
    pub fn insert_row(
        &self,
        table: &str,
        values: &serde_json::Map<String, serde_json::Value>,
    ) -> Result<usize, SqliteError> {
        let t = quote_ident(table)?;
        let cols = self.columns(table)?;
        let known: std::collections::HashSet<&str> = cols.iter().map(|c| c.name.as_str()).collect();
        let pairs: Vec<(&String, &serde_json::Value)> = values
            .iter()
            .filter(|(k, _)| known.contains(k.as_str()))
            .collect();
        if pairs.is_empty() {
            return self
                .conn
                .execute(&format!("INSERT INTO {t} DEFAULT VALUES"), [])
                .map_err(Into::into);
        }
        let names = pairs
            .iter()
            .map(|(k, _)| quote_ident(k))
            .collect::<Result<Vec<_>, _>>()?;
        let placeholders = (1..=pairs.len())
            .map(|i| format!("?{i}"))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "INSERT INTO {t} ({}) VALUES ({placeholders})",
            names.join(", ")
        );
        let vals: Vec<rusqlite::types::Value> =
            pairs.iter().map(|(_, v)| json_to_value(v)).collect();
        Ok(self
            .conn
            .execute(&sql, rusqlite::params_from_iter(vals.iter()))?)
    }

    /// Rowid of the most recent successful INSERT on this connection.
    pub fn last_insert_rowid(&self) -> i64 {
        self.conn.last_insert_rowid()
    }

    /// Delete one row by rowid.
    pub fn delete_row(&self, table: &str, rowid: i64) -> Result<usize, SqliteError> {
        let t = quote_ident(table)?;
        Ok(self
            .conn
            .execute(&format!("DELETE FROM {t} WHERE rowid = ?1"), params![rowid])?)
    }

    /// Insert one CSV record into `table` positionally. Values stay TEXT —
    /// SQLite's dynamic typing coerces on comparison.
    pub fn insert_record(
        &self,
        table: &str,
        record: &csv::StringRecord,
    ) -> Result<(), SqliteError> {
        let t = quote_ident(table)?;
        let placeholders = (1..=record.len())
            .map(|i| format!("?{i}"))
            .collect::<Vec<_>>()
            .join(", ");
        let mut stmt = self
            .conn
            .prepare(&format!("INSERT INTO {t} VALUES ({placeholders})"))?;
        let values: Vec<String> = record.iter().map(str::to_string).collect();
        stmt.execute(rusqlite::params_from_iter(values.iter()))?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TableInfo {
    pub name: String,
    pub rows: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ColumnInfo {
    pub cid: i64,
    pub name: String,
    pub decl_type: String,
    pub not_null: bool,
    pub default: Option<String>,
    /// 0 = not part of the PK, otherwise 1-based position in the PK.
    pub pk: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct IndexInfo {
    pub name: String,
    pub unique: bool,
    /// `c` = created by CREATE INDEX, `u` = UNIQUE constraint, `pk` = PK.
    pub origin: String,
    pub columns: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ForeignKey {
    pub from: String,
    pub referenced_table: String,
    /// NULL when the FK references the parent's PK implicitly.
    pub to: Option<String>,
}

/// JSON value → SQLite value. Numbers keep their type; everything else
/// (strings, bools, arrays, objects) is stored as TEXT/NULL-friendly forms.
fn json_to_value(v: &serde_json::Value) -> rusqlite::types::Value {
    use rusqlite::types::Value as V;
    match v {
        serde_json::Value::Null => V::Null,
        serde_json::Value::Bool(b) => V::Integer(i64::from(*b)),
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                V::Integer(i)
            } else if let Some(u) = n.as_u64() {
                V::Integer(i64::try_from(u).unwrap_or(i64::MAX))
            } else {
                V::Real(n.as_f64().unwrap_or(f64::NAN))
            }
        }
        serde_json::Value::String(s) => V::Text(s.clone()),
        other => V::Text(other.to_string()),
    }
}
