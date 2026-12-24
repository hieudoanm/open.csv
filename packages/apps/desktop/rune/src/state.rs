//! Application state: the sheet model, file identity, grid editing state,
//! undo/redo, and transient notices. Rune views are synchronous — file
//! dialogs run on the UI thread via `rfd` (modal panels are app-modal anyway).

use std::path::{Path, PathBuf};

use open_csv_core::csv::looks_like_header;
use rune_kit::{GridCellEdit, GridCommitKind, GridEditState};

use crate::csvio;
use crate::sheet::{self, Sheet, UndoEntry};

/// Delimiters cycled by the toolbar button, in order.
pub const DELIMITERS: [u8; 4] = *b",\t;|";

/// A transient status-bar message.
#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    pub text: String,
    pub is_error: bool,
}

pub struct State {
    pub sheet: Sheet,
    /// File the sheet was loaded from / will save to (`None` = untitled).
    pub path: Option<PathBuf>,
    /// Unsaved changes.
    pub dirty: bool,
    /// Field delimiter used when saving (sniffed on open).
    pub delimiter: u8,
    /// Row 0 supplies column titles when set (auto-detected on open).
    pub header: bool,
    /// Content version forwarded to the grid — bumped on structural changes.
    pub version: u64,
    /// Headless grid state owned by `EditableGrid`.
    pub grid: GridEditState,
    pub notice: Option<Notice>,
    /// Light/dark override; `System` follows the OS appearance.
    pub theme: ThemeMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    /// `RUNE_THEME=light|dark|system` overrides the OS appearance (used by e2e).
    pub fn from_env() -> Self {
        match std::env::var("RUNE_THEME").as_deref() {
            Ok("light") => Self::Light,
            Ok("dark") => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn effective(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Auto",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

impl State {
    pub fn new() -> Self {
        let mut s = Self {
            sheet: Sheet::new(),
            path: None,
            dirty: false,
            delimiter: b',',
            header: true,
            version: 0,
            grid: GridEditState::new().key("sheet"),
            notice: None,
            theme: ThemeMode::from_env(),
        };
        s.sheet.replace(empty_sheet());
        s
    }

    /// Load `path` into the sheet. Returns `Err` with a readable message.
    pub fn open(&mut self, path: &Path) -> Result<(), String> {
        let (rows, delim) = csvio::load(path).map_err(|e| e.to_string())?;
        let header = rows
            .first()
            .map(|r| looks_like_header(&csv::StringRecord::from(r.clone())))
            .unwrap_or(false);
        self.structural(|sheet| sheet.replace(rows));
        self.path = Some(path.to_path_buf());
        self.delimiter = delim;
        self.header = header;
        self.dirty = false;
        self.notice = Some(Notice {
            text: format!("Opened {}", path.display()),
            is_error: false,
        });
        Ok(())
    }

    /// Reset to an empty untitled sheet.
    pub fn new_sheet(&mut self) {
        self.structural(|sheet| sheet.replace(empty_sheet()));
        self.path = None;
        self.dirty = false;
        self.delimiter = b',';
        self.header = true;
        self.notice = Some(Notice {
            text: "New sheet".to_string(),
            is_error: false,
        });
    }

    /// Write to `path` (or prompt via caller when `None`).
    pub fn save_to(&mut self, path: &Path) -> Result<(), String> {
        csvio::save(path, &self.sheet.rows, self.delimiter).map_err(|e| e.to_string())?;
        self.path = Some(path.to_path_buf());
        self.dirty = false;
        self.notice = Some(Notice {
            text: format!("Saved {}", path.display()),
            is_error: false,
        });
        Ok(())
    }

    /// Save to the current path; `Err(NoPath)` when untitled.
    pub fn save(&mut self) -> Result<(), SaveError> {
        let Some(p) = self.path.clone() else {
            return Err(SaveError::NoPath);
        };
        self.save_to(&p).map_err(|_| SaveError::Failed)
    }

    /// ⌘S / Save button: writes to `path`, or shows a Save-As dialog when the
    /// sheet is untitled. Cancelled dialogs are silent.
    pub fn save_prompting(&mut self) {
        if let Some(p) = self.path.clone() {
            if let Err(e) = self.save_to(&p) {
                self.notice = Some(Notice {
                    text: e,
                    is_error: true,
                });
            }
            return;
        }
        self.save_as_prompting();
    }

    /// Save-As… button / ⇧⌘S: always shows the save panel.
    pub fn save_as_prompting(&mut self) {
        if let Some(p) = pick_save(&self.path) {
            if let Err(e) = self.save_to(&p) {
                self.notice = Some(Notice {
                    text: e,
                    is_error: true,
                });
            }
        }
    }

    /// Open… button / ⌘O: shows an open panel, loads the pick.
    pub fn open_prompting(&mut self) {
        if let Some(p) = pick_open() {
            if let Err(e) = self.open(&p) {
                self.notice = Some(Notice {
                    text: e,
                    is_error: true,
                });
            }
        }
    }

    /// Apply a committed grid batch atomically: one undo entry per batch.
    pub fn commit(&mut self, edits: Vec<GridCellEdit>, _kind: GridCommitKind) {
        if edits.is_empty() {
            return;
        }
        self.sheet.push_undo(UndoEntry::Cells(edits.clone()));
        self.sheet.apply_edits(&edits, true);
        self.dirty = true;
    }

    pub fn undo(&mut self) {
        let Some(entry) = self.sheet.undo.pop() else {
            return;
        };
        self.apply_undo(&entry, false);
        self.sheet.redo.push(entry);
        self.dirty = true;
    }

    pub fn redo(&mut self) {
        let Some(entry) = self.sheet.redo.pop() else {
            return;
        };
        self.apply_undo(&entry, true);
        self.sheet.undo.push(entry);
        self.dirty = true;
    }

    fn apply_undo(&mut self, entry: &UndoEntry, forward: bool) {
        match entry {
            UndoEntry::Cells(edits) => self.sheet.apply_edits(edits, forward),
            UndoEntry::Snapshot { before, after } => {
                self.sheet.rows = if forward {
                    after.clone()
                } else {
                    before.clone()
                };
            }
        }
        self.version += 1;
    }

    /// Run a structural mutation with snapshot-based undo when the sheet is
    /// small enough; bumps the grid content version.
    fn structural(&mut self, f: impl FnOnce(&mut Sheet)) {
        let before = self.sheet.snapshot();
        f(&mut self.sheet);
        if let Some(before) = before {
            if self.sheet.cell_count() <= self.sheet.snapshot_cell_limit {
                let after = self.sheet.rows.clone();
                self.sheet.push_undo(UndoEntry::Snapshot { before, after });
            }
        }
        self.version += 1;
    }

    /// Append an empty row after the last row.
    pub fn add_row(&mut self) {
        self.structural(|s| s.add_row());
        self.dirty = true;
    }

    /// Delete the rows covered by the current selection (or active cell).
    pub fn delete_selected_rows(&mut self) {
        let range = self.grid.selection_range();
        let active = self.grid.active_cell();
        let rows = sheet::rows_in_range(range, active);
        if rows.is_empty() {
            return;
        }
        self.structural(|s| s.delete_rows(&rows));
        self.dirty = true;
    }

    /// Append an empty column.
    pub fn add_column(&mut self) {
        self.structural(|s| s.add_column());
        self.dirty = true;
    }

    /// Delete the columns covered by the current selection (or active cell).
    pub fn delete_selected_columns(&mut self) {
        let range = self.grid.selection_range();
        let active = self.grid.active_cell();
        let cols = sheet::cols_in_range(range, active);
        if cols.is_empty() {
            return;
        }
        self.structural(|s| s.delete_columns(&cols));
        self.dirty = true;
    }

    /// Cycle the save delimiter `, → tab → ; → | → ,`.
    pub fn cycle_delimiter(&mut self) {
        let i = DELIMITERS
            .iter()
            .position(|&d| d == self.delimiter)
            .unwrap_or(0);
        self.delimiter = DELIMITERS[(i + 1) % DELIMITERS.len()];
        self.dirty = true;
    }

    pub fn toggle_header(&mut self) {
        self.header = !self.header;
    }

    /// Status text for the title bar area.
    pub fn title(&self) -> String {
        let name = self
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "untitled.csv".to_string());
        if self.dirty {
            format!("{name} •")
        } else {
            name
        }
    }

    /// One-line sheet summary for the status bar.
    pub fn summary(&self) -> String {
        let delim = if self.delimiter == b'\t' {
            "tab".to_string()
        } else {
            (self.delimiter as char).to_string()
        };
        format!(
            "{} rows × {} cols · delimiter {} · {}",
            self.sheet.row_count(),
            self.sheet.width(),
            delim,
            if self.header { "header" } else { "no header" }
        )
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveError {
    /// No path yet — caller should show a Save-As dialog.
    NoPath,
    Failed,
}

/// Starting sheet for a new/untitled document: 8 empty rows × 3 cols.
fn empty_sheet() -> Vec<Vec<String>> {
    vec![vec![String::new(); 3]; 8]
}

/// Native open panel for CSV/TSV/text files.
fn pick_open() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("CSV / TSV", &["csv", "tsv", "txt"])
        .pick_file()
}

/// Native save panel, pre-filled with the current file name.
fn pick_save(path: &Option<PathBuf>) -> Option<PathBuf> {
    let name = csvio::default_name(path.as_ref());
    rfd::FileDialog::new()
        .set_file_name(name)
        .add_filter("CSV", &["csv"])
        .add_filter("TSV", &["tsv"])
        .save_file()
}
