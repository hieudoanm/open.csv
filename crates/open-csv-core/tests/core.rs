use std::io::Write;
use std::path::PathBuf;

use open_csv_core::csv as core_csv;
use open_csv_core::sqlite::SqliteDb;

fn write_tmp(name: &str, contents: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("open-csv-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    let mut f = std::fs::File::create(&path).unwrap();
    f.write_all(contents.as_bytes()).unwrap();
    path
}

#[test]
fn sniff_detects_comma_tab_semicolon_pipe() {
    for (name, delim, text) in [
        ("a.csv", b',', "a,b\n1,2\n"),
        ("a.tsv", b'\t', "a\tb\n1\t2\n"),
        ("a.ssv", b';', "a;b\n1;2\n"),
        ("a.psv", b'|', "a|b\n1|2\n"),
    ] {
        let path = write_tmp(name, text);
        assert_eq!(core_csv::sniff_delimiter(&path).unwrap(), delim, "{name}");
    }
}

#[test]
fn inspect_reports_shape_and_header() {
    let path = write_tmp("data.csv", "name,age\nAlice,30\nBob,25\n");
    let info = core_csv::inspect(&path, None).unwrap();
    assert_eq!(info.rows, 2);
    assert_eq!(info.columns, 2);
    assert!(info.has_header);
    assert_eq!(info.headers, vec!["name", "age"]);
    assert_eq!(info.delimiter, ',');
}

#[test]
fn inspect_without_header_generates_col_names() {
    let path = write_tmp("nums.csv", "1,2\n3,4\n");
    let info = core_csv::inspect(&path, None).unwrap();
    assert!(!info.has_header);
    assert_eq!(info.rows, 2);
    assert_eq!(info.headers, vec!["col1", "col2"]);
}

#[test]
fn stats_counts_numeric_columns() {
    let path = write_tmp("stats.csv", "name,score\na,1.5\nb,2.5\nc,\n");
    let stats = core_csv::stats(&path, None).unwrap();
    assert_eq!(stats.len(), 2);
    assert_eq!(stats[1].name, "score");
    assert_eq!(stats[1].numeric, 2);
    assert_eq!(stats[1].non_empty, 2);
    assert_eq!(stats[1].min, Some(1.5));
    assert_eq!(stats[1].max, Some(2.5));
    assert_eq!(stats[1].distinct, 2);
}

#[test]
fn csv_row_and_column_delete_and_move() {
    let path = write_tmp("transform.csv", "h1,h2,h3\na1,b1,c1\na2,b2,c2\na3,b3,c3\n");
    let records = core_csv::read_records(&path, None).unwrap();

    let rows = [1usize].into_iter().collect();
    let deleted_rows = core_csv::delete_rows(&records, &rows).unwrap();
    assert_eq!(deleted_rows.len(), 3);
    assert_eq!(deleted_rows[1].get(0), Some("a2"));

    let columns = [1usize].into_iter().collect();
    let deleted_columns = core_csv::delete_columns(&records, &columns).unwrap();
    assert_eq!(
        deleted_columns[0].iter().collect::<Vec<_>>(),
        vec!["h1", "h3"]
    );

    let moved_row = core_csv::move_row(&records, 3, 1).unwrap();
    assert_eq!(moved_row[1].get(0), Some("a3"));
    assert_eq!(moved_row[3].get(0), Some("a2"));

    let moved_column = core_csv::move_column(&records, 2, 0).unwrap();
    assert_eq!(
        moved_column[0].iter().collect::<Vec<_>>(),
        vec!["h3", "h1", "h2"]
    );
    assert!(core_csv::move_row(&records, 4, 0).is_err());
    assert!(core_csv::move_column(&records, 0, 3).is_err());
    assert!(core_csv::delete_rows(&records, &[4usize].into_iter().collect()).is_err());
    assert!(core_csv::delete_columns(&records, &[3usize].into_iter().collect()).is_err());
}

#[test]
fn csv_write_preserves_delimiter_and_records() {
    let records = vec![
        csv::StringRecord::from(vec!["a", "b"]),
        csv::StringRecord::from(vec!["1", "2"]),
    ];
    let mut out = Vec::new();
    core_csv::write_records(&mut out, &records, b'\t').unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "a\tb\n1\t2\n");
}

#[test]
fn sqlite_roundtrip_import_export() {
    let csv_path = write_tmp("rt.csv", "id,name\n1,alice\n2,bob\n");
    let db_path = std::env::temp_dir()
        .join(format!("open-csv-test-{}", std::process::id()))
        .join("rt.db");
    let _ = std::fs::remove_file(&db_path);

    let conn = SqliteDb::open(&db_path, true).unwrap();
    let info = core_csv::inspect(&csv_path, None).unwrap();
    let records = core_csv::read_records(&csv_path, None).unwrap();
    conn.create_table_from_headers("t", &info.headers).unwrap();
    for rec in &records[1..] {
        conn.insert_record("t", rec).unwrap();
    }

    let tables = conn.tables().unwrap();
    assert_eq!(tables.len(), 1);
    assert_eq!(tables[0].name, "t");
    assert_eq!(tables[0].rows, 2);

    let rows = conn
        .query_json("SELECT name FROM t WHERE id = '2'")
        .unwrap();
    assert_eq!(rows[0]["name"], "bob");

    let schema = conn
        .query_json("SELECT sql FROM sqlite_master WHERE name='t'")
        .unwrap();
    assert!(schema[0]["sql"].as_str().unwrap().contains("CREATE TABLE"));
}

#[test]
fn row_ops_roundtrip() {
    let conn = SqliteDb::memory().unwrap();
    conn.execute("CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT, score REAL)")
        .unwrap();

    let mut values = serde_json::Map::new();
    values.insert("id".into(), 1.into());
    values.insert("name".into(), "alice".into());
    values.insert("score".into(), 9.5.into());
    conn.insert_row("t", &values).unwrap();

    let rows = conn.rows_json("t", None).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["_tb_rowid"], 1);
    assert_eq!(rows[0]["name"], "alice");
    assert_eq!(rows[0]["score"], 9.5);

    conn.update_cell("t", 1, "name", &"bob".into()).unwrap();
    conn.update_cell("t", 1, "score", &serde_json::json!(10))
        .unwrap();
    let rows = conn.rows_json("t", None).unwrap();
    assert_eq!(rows[0]["name"], "bob");
    assert_eq!(rows[0]["score"], 10.0);

    conn.delete_row("t", 1).unwrap();
    assert!(conn.rows_json("t", None).unwrap().is_empty());
}

#[test]
fn dbml_generation() {
    let conn = SqliteDb::memory().unwrap();
    conn.execute(
        "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL, \
         email TEXT UNIQUE)",
    )
    .unwrap();
    conn.execute(
        "CREATE TABLE orders (id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL, \
         total REAL DEFAULT 0, FOREIGN KEY (user_id) REFERENCES users(id))",
    )
    .unwrap();
    conn.execute("CREATE INDEX idx_orders_total ON orders(total)")
        .unwrap();

    let dbml = open_csv_core::dbml::generate(&conn).unwrap();
    assert!(dbml.contains("Table users {"), "{dbml}");
    assert!(dbml.contains("id INTEGER [pk]"), "{dbml}");
    assert!(dbml.contains("name TEXT [not null]"), "{dbml}");
    assert!(dbml.contains("Table orders {"), "{dbml}");
    assert!(dbml.contains("total REAL [default: `0`]"), "{dbml}");
    assert!(
        dbml.contains("indexes { (total) [name: 'idx_orders_total'] }"),
        "{dbml}"
    );
    assert!(dbml.contains("Ref: orders.user_id > users.id"), "{dbml}");
}

#[test]
fn quote_ident_escapes() {
    assert_eq!(
        open_csv_core::sqlite::quote_ident("plain_name").unwrap(),
        "plain_name"
    );
    assert_eq!(
        open_csv_core::sqlite::quote_ident("weird name").unwrap(),
        "\"weird name\""
    );
    assert_eq!(
        open_csv_core::sqlite::quote_ident("a\"b").unwrap(),
        "\"a\"\"b\""
    );
}
