# packages/apps/desktop — open.csv desktop app

Native desktop CSV/TSV editor for [open.csv](../../../README.md). No webview —
a single Rust binary built with Rune + rune-kit over the shared
`open-csv-core` parsing/writing. See `rune/AGENTS.md` for details.

## Layout

- `rune/` (`open-csv-sheet`) — the app:
  - `src/sheet.rs` — pure grid model (ragged rows, cell ops, undo/redo)
  - `src/csvio.rs` — load/save via `open-csv-core` (`read_records`/`write_records`)
  - `src/state.rs` — app state, `rfd` native open/save panels
  - `src/view.rs` — toolbar + `EditableGrid` + status bar
  - `src/theme.rs` — Linear palette (`#5e6ad2` accent)
  - Standalone crate: excluded from the root workspace, own committed
    `Cargo.lock`, Rune/rune-kit git-pinned

## Commands

Run inside `rune/`:

```bash
cargo run -- examples.csv   # open a file at launch (or no arg = untitled)
cargo test                  # sheet model + csv round-trip tests
cargo clippy --all-targets -- -D warnings
./scripts/install-local.sh  # release .app → /Applications + launch
```

## Conventions

- CSV semantics (delimiter sniffing, quoting) live in `open-csv-core` — never
  reimplement here.
- Undo is app-owned: cell commits arrive as `GridCommitKind` batches;
  structural ops snapshot rows (skipped above 200k cells).
