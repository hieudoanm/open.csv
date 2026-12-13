# open-csv-zed

Zed extension for OpenCSV — CSV/TSV slash commands, compiled to
`wasm32-wasip2`.

- `/open-csv-inspect <file.csv>` — delimiter, rows, columns, header
- `/open-csv-head <file.csv> [n]` — first n rows as CSV
- `/open-csv-stats <file.csv>` — per-column fill/numeric/min/max/distinct
- `/open-csv-sqlite-tables <file.db>` — tables + row counts
- `/open-csv-sqlite-rows <file.db> <table> [limit]` — rows as JSON
- `/open-csv-sqlite-dbml <file.db>` — DBML schema text
- `/open-csv-sqlite-update <file.db> <table> <rowid> <col> <value>`
- `/open-csv-sqlite-insert <file.db> <table> [col=value ...]`
- `/open-csv-sqlite-delete <file.db> <table> <rowid>`

CSV parsing is in-process via the `csv` crate; the `open-csv-sqlite-*`
commands delegate to the `open-csv` CLI on PATH (`zed_extension_api`'s
`process::Command`, added in API 0.7) — install the CLI first.

## Develop

```bash
make build     # cargo build --release --target wasm32-wasip2
make package   # → download/extension-zed-open-csv.tar.gz
make lint      # clippy -D warnings
```
