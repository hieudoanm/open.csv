# @open.csv/open-csv-vscode

VS Code extension for the OpenCSV CSV/SQLite toolkit — a Rainbow CSV /
Edit CSV replacement.

## Features

- **Rainbow columns** — per-column background tints on CSV/TSV files
  (`opencsv.rainbow.enabled`, toggle via *OpenCsv: Toggle Rainbow
  Columns*). Colors are contributed theme keys (`opencsv.rainbow.0–11`),
  themeable like any other color.
- **Inspect** — *OpenCsv: Inspect CSV/TSV* shows delimiter, row/column
  counts, header guess and column names; a status-bar item shows `rows×cols`.
- **Stats** — *OpenCsv: CSV Column Stats* runs `open-csv csv stats`.
- **SQLite custom editor** — opening a `.sqlite`/`.db`/`.sqlite3`/`.db3`/`.sdb`
  file shows an editable table browser: table list with row counts, cell
  editing (writes through `open-csv sqlite update`), add/delete rows, and a
  *Generate DBML* button. WITHOUT ROWID tables open read-only.
- **SQLite commands** — *List SQLite Tables*, *Query SQLite Database*,
  *Export SQLite to CSV*, *Generate DBML from SQLite* — all via the
  `open-csv` CLI (`opencsv.cliPath` setting, default `open-csv` on PATH).

## Develop

```bash
pnpm install
pnpm typecheck && pnpm lint && pnpm build
pnpm package   # → build/extension-vscode-open-csv.vsix
```
