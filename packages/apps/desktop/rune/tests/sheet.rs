//! Tests for the pure sheet model and column helpers.

use open_csv_sheet::sheet::{
    SNAPSHOT_CELL_LIMIT, Sheet, UndoEntry, col_name, cols_in_range, column_title, rows_in_range,
};
use rune_kit::{CellCoord, GridCellEdit};

fn edit(row: usize, col: usize, previous: &str, value: &str) -> GridCellEdit {
    GridCellEdit {
        coord: CellCoord::new(row, col),
        previous: previous.to_string(),
        value: value.to_string(),
    }
}

#[test]
fn width_is_max_row_length_and_missing_cells_read_empty() {
    let mut s = Sheet::new();
    s.replace(vec![vec!["a".into(), "b".into()], vec!["c".into()]]);
    assert_eq!(s.width(), 2);
    assert_eq!(s.row_count(), 2);
    assert_eq!(s.cell(0, 1), "b");
    assert_eq!(s.cell(1, 1), "");
    assert_eq!(s.cell(9, 9), "");
}

#[test]
fn set_cell_grows_ragged_rows() {
    let mut s = Sheet::new();
    s.replace(vec![vec!["a".into()]]);
    s.set_cell(0, 3, "d");
    assert_eq!(s.cell(0, 3), "d");
    assert_eq!(s.cell(0, 1), "");
    assert_eq!(s.width(), 4);
    // Out-of-range rows are ignored.
    s.set_cell(5, 0, "x");
    assert_eq!(s.row_count(), 1);
}

#[test]
fn apply_edits_forward_and_inverse() {
    let mut s = Sheet::new();
    s.replace(vec![vec!["a".into(), "b".into()]]);
    let edits = vec![edit(0, 0, "a", "x"), edit(0, 1, "b", "y")];
    s.apply_edits(&edits, true);
    assert_eq!(s.cell(0, 0), "x");
    assert_eq!(s.cell(0, 1), "y");
    s.apply_edits(&edits, false);
    assert_eq!(s.cell(0, 0), "a");
    assert_eq!(s.cell(0, 1), "b");
}

#[test]
fn undo_redp_entry_lifecycle() {
    let mut s = Sheet::new();
    s.replace(vec![vec!["a".into()]]);
    let e = vec![edit(0, 0, "a", "b")];
    s.push_undo(UndoEntry::Cells(e.clone()));
    s.apply_edits(&e, true);
    // New commits clear redo.
    s.redo.push(UndoEntry::Cells(vec![]));
    s.push_undo(UndoEntry::Cells(vec![edit(0, 0, "b", "c")]));
    assert!(s.redo.is_empty());
    assert_eq!(s.undo.len(), 2);
}

#[test]
fn undo_is_bounded() {
    let mut s = Sheet::new();
    s.max_undo = 3;
    for i in 0..10 {
        s.push_undo(UndoEntry::Cells(vec![edit(0, 0, "", &i.to_string())]));
    }
    assert_eq!(s.undo.len(), 3);
}

#[test]
fn snapshot_respects_cell_limit() {
    let mut s = Sheet::new();
    s.snapshot_cell_limit = 4;
    s.replace(vec![
        vec!["a".into(), "b".into()],
        vec!["c".into(), "d".into()],
    ]);
    assert!(s.snapshot().is_some());
    s.replace(vec![vec![
        "a".into(),
        "b".into(),
        "c".into(),
        "d".into(),
        "e".into(),
    ]]);
    assert!(s.snapshot().is_none());
    assert_eq!(SNAPSHOT_CELL_LIMIT, 200_000);
}

#[test]
fn row_operations() {
    let mut s = Sheet::new();
    s.replace(vec![
        vec!["r0".into()],
        vec!["r1".into()],
        vec!["r2".into()],
        vec!["r3".into()],
    ]);
    s.add_row();
    assert_eq!(s.row_count(), 5);
    s.insert_row(1);
    // [r0, "", r1, r2, r3, ""]
    assert_eq!(s.cell(1, 0), "");
    assert_eq!(s.cell(2, 0), "r1");
    // delete_rows removes descending indexes: idx 3 ("r2") then idx 0 ("r0").
    s.delete_rows(&[0, 3]);
    let first_col: Vec<&str> = (0..s.row_count()).map(|r| s.cell(r, 0)).collect();
    assert_eq!(first_col, vec!["", "r1", "r3", ""]);
    // Duplicate indexes in one call collapse — only one row is removed.
    s.delete_rows(&[1, 1]);
    assert_eq!(s.row_count(), 3);
}

#[test]
fn column_operations() {
    let mut s = Sheet::new();
    s.replace(vec![
        vec!["a".into(), "b".into(), "c".into()],
        vec!["1".into(), "2".into()],
    ]);
    s.add_column();
    assert_eq!(s.width(), 4);
    s.insert_column(1);
    assert_eq!(s.cell(0, 1), "");
    assert_eq!(s.cell(0, 2), "b");
    s.delete_column(0);
    assert_eq!(s.cell(0, 0), "");
    assert_eq!(s.cell(0, 1), "b");
    s.delete_columns(&[2, 3]);
    assert_eq!(s.width(), 2);
}

#[test]
fn col_name_spreadsheet_letters() {
    assert_eq!(col_name(0), "A");
    assert_eq!(col_name(25), "Z");
    assert_eq!(col_name(26), "AA");
    assert_eq!(col_name(27), "AB");
    assert_eq!(col_name(51), "AZ");
    assert_eq!(col_name(52), "BA");
    assert_eq!(col_name(701), "ZZ");
    assert_eq!(col_name(702), "AAA");
}

#[test]
fn column_title_prefers_header_row() {
    let mut s = Sheet::new();
    s.replace(vec![vec!["name".into(), "".into(), "age".into()]]);
    assert_eq!(column_title(&s, 0, true), "name");
    assert_eq!(column_title(&s, 1, true), "B"); // empty header cell falls back
    assert_eq!(column_title(&s, 2, true), "age");
    assert_eq!(column_title(&s, 0, false), "A");
}

#[test]
fn selection_ranges() {
    let range = Some((CellCoord::new(2, 1), CellCoord::new(5, 3)));
    assert_eq!(rows_in_range(range, None), vec![2, 3, 4, 5]);
    assert_eq!(cols_in_range(range, None), vec![1, 2, 3]);
    // Reversed anchors normalise.
    let rev = Some((CellCoord::new(5, 3), CellCoord::new(2, 1)));
    assert_eq!(rows_in_range(rev, None), vec![2, 3, 4, 5]);
    // No range → active cell only.
    let active = Some(CellCoord::new(4, 2));
    assert_eq!(rows_in_range(None, active), vec![4]);
    assert_eq!(cols_in_range(None, active), vec![2]);
    assert!(rows_in_range(None, None).is_empty());
}

#[test]
fn is_empty_detects_blank_sheets() {
    let mut s = Sheet::new();
    assert!(s.is_empty());
    s.replace(vec![vec![String::new(); 2]; 2]);
    assert!(s.is_empty());
    s.set_cell(0, 0, "x");
    assert!(!s.is_empty());
    s.set_cell(0, 0, "");
    assert!(s.is_empty());
}
