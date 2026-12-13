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

## SQLite toolkit

- `tables` — list tables with row counts; `schema` — DDL for all or one
  table.
- `query` — read queries as JSON rows; `exec` — arbitrary SQL reporting
  affected rows.
- `import` / `export` — CSV ↔ SQLite in both directions.

## Editor surfaces

- **VS Code** — rainbow column highlights, CSV inspect/stats, `open-csv`
  CLI commands.
- **Zed** — Rust `cdylib` → `wasm32-wasip2`; `/open-csv-*` slash
  commands with in-process CSV parsing.
- **JetBrains** — Kotlin plugin; Tools-menu actions shell out to the CLI.
- **Browser** — `/editors/lite` single-grid CSV/TSV editor and
  `/editors/full` multi-sheet workbook, ported from omni; all client-side.
