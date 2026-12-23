//! Pure spreadsheet model — no rune or I/O dependencies, fully testable.
//!
//! A sheet is a list of rows, each a list of cell strings. Rows may be ragged;
//! [`Sheet::width`] is the maximum row length and missing cells read as empty.

use rune_kit::{CellCoord, GridCellEdit};

/// One undoable mutation. Cell batches invert via their `previous` values;
/// structural changes (row/column add/delete, new/open) snapshot the sheet —
/// those are rare enough that a full copy is acceptable.
#[derive(Clone, Debug, PartialEq)]
pub enum UndoEntry {
    /// Committed cell edits; undo restores `previous`, redo restores `value`.
    Cells(Vec<GridCellEdit>),
    /// Sheet state before and after a structural change (row/column
    /// add/delete, new/open).
    Snapshot {
        before: Vec<Vec<String>>,
        after: Vec<Vec<String>>,
    },
}

/// The editable grid: rows of string cells plus undo/redo history.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub rows: Vec<Vec<String>>,
    pub undo: Vec<UndoEntry>,
    pub redo: Vec<UndoEntry>,
    /// Structural snapshots are skipped for very large sheets to bound memory.
    pub max_undo: usize,
    /// Cell-count above which structural snapshots are not recorded.
    pub snapshot_cell_limit: usize,
}

/// Cell count at which structural snapshots stop being recorded.
pub const SNAPSHOT_CELL_LIMIT: usize = 200_000;
/// Maximum undo depth.
pub const MAX_UNDO: usize = 100;

impl Sheet {
    pub fn new() -> Self {
        Self {
            max_undo: MAX_UNDO,
            snapshot_cell_limit: SNAPSHOT_CELL_LIMIT,
            ..Self::default()
        }
    }

    /// Number of rows.
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    /// Widest row length — the grid's column count.
    pub fn width(&self) -> usize {
        self.rows.iter().map(Vec::len).max().unwrap_or(0)
    }

    /// Cell value at `(row, col)`; out-of-range reads as empty.
    pub fn cell(&self, row: usize, col: usize) -> &str {
        self.rows
            .get(row)
            .and_then(|r| r.get(col))
            .map(String::as_str)
            .unwrap_or("")
    }

    /// Set a cell, growing the row as needed. Does not mark undo — callers
    /// record [`UndoEntry::Cells`] for committed edits.
    pub fn set_cell(&mut self, row: usize, col: usize, value: &str) {
        if row >= self.rows.len() {
            return;
        }
        let r = &mut self.rows[row];
        if col >= r.len() {
            r.resize(col + 1, String::new());
        }
        r[col] = value.to_string();
    }

    /// Apply committed grid edits (values) or their inverses (`previous`).
    pub fn apply_edits(&mut self, edits: &[GridCellEdit], forward: bool) {
        for e in edits {
            let value = if forward { &e.value } else { &e.previous };
            self.set_cell(e.coord.row, e.coord.col, value);
        }
    }

    /// Push an undo entry, clearing redo. Entries beyond `max_undo` drop the
    /// oldest.
    pub fn push_undo(&mut self, entry: UndoEntry) {
        self.undo.push(entry);
        if self.undo.len() > self.max_undo {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Clone of the rows for a structural undo entry, or `None` when the
    /// sheet exceeds `snapshot_cell_limit`.
    pub fn snapshot(&self) -> Option<Vec<Vec<String>>> {
        let cells: usize = self.rows.iter().map(Vec::len).sum();
        (cells <= self.snapshot_cell_limit).then(|| self.rows.clone())
    }

    /// Cell count of the sheet (for snapshot-limit checks).
    pub fn cell_count(&self) -> usize {
        self.rows.iter().map(Vec::len).sum()
    }

    /// Append an empty row.
    pub fn add_row(&mut self) {
        self.rows.push(Vec::new());
    }

    /// Insert an empty row at `index` (clamped to `0..=len`).
    pub fn insert_row(&mut self, index: usize) {
        self.rows.insert(index.min(self.rows.len()), Vec::new());
    }

    /// Remove rows `rows` (a set of zero-based indexes). Returns removed rows
    /// in ascending index order for undo via snapshot anyway.
    pub fn delete_rows(&mut self, rows: &[usize]) {
        let mut sorted = rows.to_vec();
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        sorted.dedup();
        for &r in &sorted {
            if r < self.rows.len() {
                self.rows.remove(r);
            }
        }
    }

    /// Append an empty column (one empty cell per row).
    pub fn add_column(&mut self) {
        for row in &mut self.rows {
            row.push(String::new());
        }
    }

    /// Insert an empty column at `index`.
    pub fn insert_column(&mut self, index: usize) {
        for row in &mut self.rows {
            let at = index.min(row.len());
            row.insert(at, String::new());
        }
    }

    /// Remove column `col` from every row.
    pub fn delete_column(&mut self, col: usize) {
        for row in &mut self.rows {
            if col < row.len() {
                row.remove(col);
            }
        }
    }

    /// Remove several columns at once.
    pub fn delete_columns(&mut self, cols: &[usize]) {
        let mut sorted = cols.to_vec();
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        sorted.dedup();
        for &c in &sorted {
            self.delete_column(c);
        }
    }

    /// Replace the whole sheet (open/new).
    pub fn replace(&mut self, rows: Vec<Vec<String>>) {
        self.rows = rows;
    }

    /// Whether the sheet has no cells at all.
    pub fn is_empty(&self) -> bool {
        self.rows.iter().all(|r| r.iter().all(|c| c.is_empty()))
    }
}

/// Spreadsheet-style column label: 0→"A", 25→"Z", 26→"AA".
pub fn col_name(index: usize) -> String {
    let mut n = index + 1;
    let mut out = Vec::new();
    while n > 0 {
        n -= 1;
        out.push((b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    out.iter().rev().collect()
}

/// Column header title for `col`: the row-0 cell when `header` is on and
/// non-empty, otherwise the spreadsheet letter.
pub fn column_title(sheet: &Sheet, col: usize, header: bool) -> String {
    if header {
        let title = sheet.cell(0, col).trim();
        if !title.is_empty() {
            return title.to_string();
        }
    }
    col_name(col)
}

/// Row indexes covered by a selection range `(anchor, active)` inclusive —
/// used by delete-row to honour 2D selections, falling back to `active`.
pub fn rows_in_range(
    range: Option<(CellCoord, CellCoord)>,
    active: Option<CellCoord>,
) -> Vec<usize> {
    match range {
        Some((a, b)) => {
            let (lo, hi) = (a.row.min(b.row), a.row.max(b.row));
            (lo..=hi).collect()
        }
        None => active.map(|c| vec![c.row]).unwrap_or_default(),
    }
}

/// Column indexes covered by a selection range — same contract as
/// [`rows_in_range`] for delete-column.
pub fn cols_in_range(
    range: Option<(CellCoord, CellCoord)>,
    active: Option<CellCoord>,
) -> Vec<usize> {
    match range {
        Some((a, b)) => {
            let (lo, hi) = (a.col.min(b.col), a.col.max(b.col));
            (lo..=hi).collect()
        }
        None => active.map(|c| vec![c.col]).unwrap_or_default(),
    }
}
