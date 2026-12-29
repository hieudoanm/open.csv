//! Round-trip tests for CSV load/save through `open-csv-core`.

use std::io::Write;

use open_csv_sheet::csvio;
use open_csv_sheet::state::State;

fn temp_csv(contents: &str) -> std::path::PathBuf {
    let mut f = tempfile::NamedTempFile::new().unwrap();
    f.write_all(contents.as_bytes()).unwrap();
    f.into_temp_path().keep().unwrap()
}

#[test]
fn load_sniffs_delimiter_and_pads_rows() {
    let path = temp_csv("a,b,c\n1,2\n3,4,5,6\n");
    let (rows, delim) = csvio::load(&path).unwrap();
    assert_eq!(delim, b',');
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0], vec!["a", "b", "c", ""]);
    assert_eq!(rows[1], vec!["1", "2", "", ""]);
    assert_eq!(rows[2], vec!["3", "4", "5", "6"]);
    std::fs::remove_file(path).ok();
}

#[test]
fn load_tsv() {
    let path = temp_csv("name\tage\nada\t36\n");
    let (rows, delim) = csvio::load(&path).unwrap();
    assert_eq!(delim, b'\t');
    assert_eq!(rows[1], vec!["ada", "36"]);
    std::fs::remove_file(path).ok();
}

#[test]
fn load_semicolon_and_quoted_fields() {
    let path = temp_csv("name;note\nada;\"hi, there\"\n");
    let (rows, delim) = csvio::load(&path).unwrap();
    assert_eq!(delim, b';');
    assert_eq!(rows[1][1], "hi, there");
    std::fs::remove_file(path).ok();
}

#[test]
fn save_round_trips_quotes_and_delimiter() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("out.csv");
    let rows = vec![
        vec!["name".to_string(), "note".to_string()],
        vec!["ada, lovelace".to_string(), "say \"hi\"".to_string()],
        vec!["line\nbreak".to_string(), String::new()],
    ];
    csvio::save(&path, &rows, b',').unwrap();
    let (loaded, delim) = csvio::load(&path).unwrap();
    assert_eq!(delim, b',');
    assert_eq!(loaded, rows);
}

#[test]
fn to_string_escapes_fields() {
    let rows = vec![vec!["a,b".to_string(), "c\"d".to_string()]];
    let out = csvio::to_string(&rows, b',').unwrap();
    assert_eq!(out, "\"a,b\",\"c\"\"d\"\n");
}

#[test]
fn state_open_sets_path_delimiter_and_header() {
    let path = temp_csv("name,age\nada,36\ngrace,85\n");
    let mut s = State::new();
    s.open(&path).unwrap();
    assert_eq!(s.path.as_deref(), Some(path.as_path()));
    assert_eq!(s.delimiter, b',');
    assert!(s.header);
    assert!(!s.dirty);
    assert_eq!(s.sheet.row_count(), 3);
    assert_eq!(s.sheet.cell(1, 0), "ada");
    std::fs::remove_file(path).ok();
}

#[test]
fn state_open_numeric_first_row_disables_header() {
    let path = temp_csv("1,2,3\n4,5,6\n");
    let mut s = State::new();
    s.open(&path).unwrap();
    assert!(!s.header);
    std::fs::remove_file(path).ok();
}

#[test]
fn state_commit_marks_dirty_and_undo_restores() {
    let mut s = State::new();
    s.sheet.replace(vec![vec!["a".to_string()]]);
    let edits = vec![rune_kit::GridCellEdit {
        coord: rune_kit::CellCoord::new(0, 0),
        previous: "a".to_string(),
        value: "b".to_string(),
    }];
    s.commit(edits, rune_kit::GridCommitKind::Edit);
    assert_eq!(s.sheet.cell(0, 0), "b");
    assert!(s.dirty);
    s.undo();
    assert_eq!(s.sheet.cell(0, 0), "a");
    s.redo();
    assert_eq!(s.sheet.cell(0, 0), "b");
}

#[test]
fn state_structural_ops_are_undoable() {
    let mut s = State::new();
    s.sheet.replace(vec![vec!["a".to_string()]]);
    let before = s.sheet.rows.clone();
    s.add_row();
    assert_eq!(s.sheet.row_count(), 2);
    s.undo();
    assert_eq!(s.sheet.rows, before);
    s.redo();
    assert_eq!(s.sheet.row_count(), 2);
}

#[test]
fn save_to_writes_file_and_clears_dirty() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.csv");
    let mut s = State::new();
    s.sheet
        .replace(vec![vec!["x".to_string(), "y".to_string()]]);
    s.dirty = true;
    s.save_to(&path).unwrap();
    assert!(!s.dirty);
    assert_eq!(s.path.as_deref(), Some(path.as_path()));
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text, "x,y\n");
}
