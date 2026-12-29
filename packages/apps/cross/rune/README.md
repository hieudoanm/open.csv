# open-csv Sheet

A native CSV/TSV editor for macOS, built with [Rune](https://github.com/anomalyco/rune)
and rune-kit — no webview, no Electron.

## Features

- **Editable grid** — virtualized `EditableGrid`: click-to-edit cells,
  arrow-key navigation, 2D range selection, TSV copy/paste between cells,
  fill-paste, zebra rows, resizable columns
- **CSV dialects** — delimiter sniffing on open (`,`, tab, `;`, `|`),
  proper quoting/escaping on save via `open-csv-core`
- **File workflow** — Open/Save/Save-As via native panels (`rfd`),
  dirty indicator, delimiter cycle button, optional header row
- **Row/column ops** — add/delete rows and columns at the selection
- **Undo/redo** — every cell batch and structural change is undoable
  (⌘Z / ⇧⌘Z, toolbar buttons)
- **Keyboard** — ⌘S save, ⇧⌘S save-as, ⌘O open, ⌘N new, ⌘Z/⇧⌘Z undo/redo

## Run

```sh
cargo run -- path/to/file.csv   # open a file
cargo run                      # untitled sheet
./scripts/install-local.sh     # build + install /Applications/open-csv Sheet.app
```

Requires a Rust toolchain; `install-local.sh` additionally needs
`rsvg-convert` (Homebrew `librsvg`) to render the dock icon.

The crate is standalone (excluded from the root workspace) with its own
`Cargo.lock`; see `AGENTS.md` for layout and conventions.
