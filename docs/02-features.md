# 02 — Features

## CSV toolkit

- `inspect` — delimiter/quote sniffing, row and column counts, header
  preview.
- `head` — first N rows with sensible defaults.
- `stats` — per-column statistics: fill rate, numeric ratio, min/max,
  distinct count; `--json` for scripting.
- `query` — SQL over the CSV through in-memory SQLite (the file becomes a
  table named after its stem).
- `to-sqlite` — bulk import into a `.db` file.
- `to-xml` — convert to XML: one element per cell named by the header row
  (`field1`, `field2`… without one), with `--root`/`--row` element names and
  `--no-header` to force generated names.
- `from-xml` — flatten repeated-row XML back to CSV. Object-shaped rows
  (uniformly named elements with unique child elements) become header
  columns; positional `<cell>` rows round-trip with no added header.
- `delete-rows` / `delete-columns` — remove 1-based rows/columns, including
  comma-separated ranges such as `2,4-6`.
- `move-row` / `move-column` — reorder one row or column by 1-based source
  and destination positions. Transformations write to stdout or `-o`.
- `split` — stream large CSV/TSV files into row-limited chunk files. Detected
  headers are repeated in each chunk and do not count toward `--rows`.

## SQLite toolkit

- `tables` — list tables with row counts; `schema` — DDL for all or one
  table.
- `query` — read queries as JSON rows; `exec` — arbitrary SQL reporting
  affected rows.
- `import` / `export` — CSV ↔ SQLite in both directions.

## Editor surfaces

- **VS Code** — rainbow column highlights, CSV inspect/stats, an editable
  CSV grid with row/column add/delete/move, CSV splitting, XML→CSV
  conversion, and `open-csv` CLI commands.
- **Zed** — Rust `cdylib` → `wasm32-wasip2`; `/open-csv-*` slash
  commands with in-process CSV parsing, row/column transformations, CLI splitting, and `/open-csv-xml-to-csv`
  conversion.
- **JetBrains** — Kotlin plugin; Tools-menu CSV row/column, split, and XML→CSV actions
  shell out to the CLI.
- **Browser** — `/editors/lite` single-grid CSV/TSV editor and
  `/editors/full` multi-sheet workbook with row/column add/delete/move and
  split-CSV ZIP export, and XML import, ported from omni; all client-side.
