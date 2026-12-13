//! DBML (Database Markup Language) generation from a SQLite schema.
//!
//! Emits one `Table` block per user table with column types, `pk`/`not null`/
//! `default` attributes, `indexes` blocks, and `Ref:` lines for foreign keys.

use std::fmt::Write as _;

use crate::sqlite::{SqliteDb, SqliteError, quote_ident};

/// Generate DBML text for every user table in `conn`.
pub fn generate(conn: &SqliteDb) -> Result<String, SqliteError> {
    let mut out = String::new();
    for table in conn.tables()? {
        write_table(conn, &table.name, &mut out)?;
    }
    Ok(out)
}

fn write_table(conn: &SqliteDb, table: &str, out: &mut String) -> Result<(), SqliteError> {
    let cols = conn.columns(table)?;
    if cols.is_empty() {
        return Ok(());
    }
    let _ = writeln!(out, "Table {} {{", quote_ident(table)?);
    for c in &cols {
        let _ = write!(out, "  {} {}", quote_ident(&c.name)?, dbml_type(c));
        let mut attrs = Vec::new();
        if c.pk > 0 {
            attrs.push("pk".to_string());
        }
        if c.not_null && c.pk == 0 {
            attrs.push("not null".to_string());
        }
        if let Some(d) = &c.default {
            attrs.push(format!("default: `{d}`"));
        }
        if !attrs.is_empty() {
            let _ = write!(out, " [{}]", attrs.join(", "));
        }
        let _ = writeln!(out);
    }

    for idx in conn.indexes(table)? {
        if idx.origin == "pk" {
            continue; // PK already expressed via [pk]
        }
        let mut attrs = Vec::new();
        if !idx.name.is_empty() {
            attrs.push(format!("name: '{}'", idx.name.replace('\'', "\\'")));
        }
        if idx.unique {
            attrs.push("unique".to_string());
        }
        let cols = idx.columns.join(", ");
        let _ = writeln!(out, "  indexes {{ ({cols}) [{}] }}", attrs.join(", "));
    }
    let _ = writeln!(out, "}}");

    for fk in conn.foreign_keys(table)? {
        let target_col = fk.to.unwrap_or_default();
        let target = if target_col.is_empty() {
            quote_ident(&fk.referenced_table)?
        } else {
            format!(
                "{}.{}",
                quote_ident(&fk.referenced_table)?,
                quote_ident(&target_col)?
            )
        };
        let _ = writeln!(
            out,
            "Ref: {}.{} > {}",
            quote_ident(table)?,
            quote_ident(&fk.from)?,
            target
        );
    }
    let _ = writeln!(out);
    Ok(())
}

fn dbml_type(col: &crate::sqlite::ColumnInfo) -> String {
    let t = col.decl_type.trim();
    if t.is_empty() {
        "text".to_string()
    } else {
        t.to_string()
    }
}

// `quote_ident` produces `"name"` for unusual identifiers, which DBML
// accepts verbatim.
