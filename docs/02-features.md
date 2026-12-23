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
- `delete-rows` / `delete-columns` — remove 1-based rows/columns, including
  comma-separated ranges such as `2,4-6`.
- `move-row` / `move-column` — reorder one row or column by 1-based source
  and destination positions. Transformations write to stdout or `-o`.

## SQLite toolkit

- `tables` — list tables with row counts; `schema` — DDL for all or one
  table.
- `query` — read queries as JSON rows; `exec` — arbitrary SQL reporting
  affected rows.
- `import` / `export` — CSV ↔ SQLite in both directions.

## Editor surfaces

- **VS Code** — rainbow column highlights, CSV inspect/stats, an editable
  CSV grid with row/column add/delete/move, and `open-csv` CLI commands.
- **Zed** — Rust `cdylib` → `wasm32-wasip2`; `/open-csv-*` slash
  commands with in-process CSV parsing and row/column transformations.
- **JetBrains** — Kotlin plugin; Tools-menu CSV row/column actions shell out
  to the CLI.
- **Browser** — `/editors/lite` single-grid CSV/TSV editor and
  `/editors/full` multi-sheet workbook with row/column add/delete/move,
  ported from omni; all client-side.
