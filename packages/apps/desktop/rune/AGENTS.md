# packages/apps/desktop/rune — open-csv Sheet

Native CSV/TSV editor: Rune + rune-kit `EditableGrid` over the shared
`open-csv-core` parsing/writing. No webview. See the repo-root `AGENTS.md`
for workspace conventions.

## Commands

```sh
cargo run -- examples.csv        # open a file at launch (or no arg = untitled)
cargo run                        # the app
cargo test                       # sheet model + csv round-trip tests
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
./scripts/install-local.sh       # release .app → /Applications + launch
```

## Structure

- `src/sheet.rs` — pure grid model: ragged rows, cell get/set, row/column
  add/delete, spreadsheet column names (`A`…`ZZ`…), selection→row/col
  mapping, `UndoEntry` (`Cells` batches vs `Snapshot` for structural ops).
- `src/csvio.rs` — load/save via `open-csv-core` (`read_records` sniffs the
  delimiter, `write_records` preserves quoting); rows padded to uniform
  width on load.
- `src/state.rs` — `State`: sheet + path/dirty/delimiter/header +
  `GridEditState` + undo/redo + notices; `rfd` native open/save panels.
- `src/view.rs` — toolbar (New/Open/Save, delimiter cycle, header toggle,
  row/col ops, undo/redo), the `EditableGrid`, status bar. 14pt top spacer
  clears the macOS traffic lights — keep it.
- `src/theme.rs` — Linear palette (`#5e6ad2` accent), same as sibling apps.
- `src/main.rs` — `AppSpec` + global keys only.

## Conventions

- The crate is **standalone**: excluded from the root workspace, own
  `Cargo.lock` (committed), Rune/rune-kit git-pinned at `be1ddc9`,
  `default-features = false` + `features = ["table"]` (that feature gates
  `EditableGrid`).
- CSV semantics live in `open-csv-core` — never reimplement sniffing or
  quoting here.
- Undo is app-owned per rune-kit's contract: cell commits arrive as
  `GridCellEdit` batches (`GridCommitKind`), structural ops snapshot rows
  (skipped above `snapshot_cell_limit` = 200k cells).
- Tests live in `tests/` — no inline `#[cfg(test)]`.
- `.app` bundling: `scripts/package-app.sh` renders
  `assets/branding/svg/logo.svg` → iconset → `iconutil` (needs
  `rsvg-convert`), writes the plist (bundle id
  `io.github.hieudoanm.open-csv.sheet`, CSV/TSV document types), adhoc
  signs; `install-local.sh` installs to `/Applications` and launches.

## Validation

`cargo test` (22 tests), `cargo clippy --all-targets -- -D warnings`,
`cargo fmt --check`, `./scripts/install-local.sh` produces a signed `.app`.
