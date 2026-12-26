# OpenCSV

[![CI](https://github.com/hieudoanm/open.csv/actions/workflows/ci.yaml/badge.svg?branch=master)](https://github.com/hieudoanm/open.csv/actions/workflows/ci.yaml?branch=master) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Topics: `csv`, `sqlite`, `tsv`, `cli`, `rust`, `data-tools`, `vscode`, `zed`, `jetbrains`

> Inspect, profile, query and convert CSV/TSV files and SQLite databases — one Rust binary, plus editor extensions and browser editors.

`open-csv` is a CSV & SQLite toolkit: a single static Rust binary for the
terminal, editor extensions that replace the usual CSV-extension stack
(rainbow columns, table inspect, SQLite queries), and two spreadsheet editors
that run entirely in the browser.

```bash
open-csv csv inspect sales.csv
open-csv csv stats sales.csv --json
open-csv csv query sales.csv --sql "SELECT region, SUM(units) FROM sales GROUP BY region"
open-csv csv to-sqlite sales.csv warehouse.db
open-csv csv move-row sales.csv --from 12 --to 3 > reordered.csv
open-csv csv delete-columns sales.csv --columns 4,7-9 > slim.csv
open-csv csv split sales.csv --rows 10000 -o sales-parts
open-csv csv from-xml export.xml -o export.csv
open-csv sqlite tables warehouse.db
open-csv sqlite export warehouse.db revenue out.csv
```

## Screenshots

| Desktop spreadsheet editor | Browser editors |
| --- | --- |
| <picture><source media="(prefers-color-scheme: dark)" srcset="packages/apps/desktop/rune/e2e/screenshots/dark/02-csv.png"><img alt="open-csv-sheet desktop app editing a CSV file" src="packages/apps/desktop/rune/e2e/screenshots/light/02-csv.png"></picture> | ![Browser spreadsheet editors](packages/landing/screenshots/01-editors.png) |

## Packages

| Path                                    | What                                                           |
| --------------------------------------- | -------------------------------------------------------------- |
| `crates/open-csv-core`                  | Rust library — CSV sniffing/stats, SQLite helpers (`rusqlite`) |
| `crates/open-csv-cli`                   | `open-csv` binary — thin clap layer over `open-csv-core`       |
| `packages/landing`                      | Next.js static site → GitHub Pages (`/open.csv/`)              |
| `packages/extensions/editors/vscode`    | VS Code extension — rainbow columns, inspect/stats, CLI bridge |
| `packages/extensions/editors/zed`       | Zed extension — CSV slash commands (wasm)                      |
| `packages/extensions/editors/jetbrains` | IntelliJ plugin — CSV/SQLite actions via the CLI               |

The landing ships `/editors/lite` (single-grid CSV editor) and
`/editors/full` (multi-sheet workbook) — browser apps migrated from the omni
monorepo.

## CLI

```bash
cargo install --path crates/open-csv-cli   # or: make install
```

```text
open-csv csv inspect <file>     # delimiter, rows, columns, header
open-csv csv head <file> [-n N] # first N rows
open-csv csv stats <file>       # per-column fill/numeric/min/max/distinct
open-csv csv query <file> --sql "…"   # SQL over the CSV (in-memory SQLite)
open-csv csv to-sqlite <file> <db>    # import CSV → SQLite
open-csv csv to-xml <file> [-o out.xml] [--root NAME] [--row NAME]
open-csv csv from-xml <file.xml> [-o out.csv] [-d DELIM]
open-csv csv to-pdf <file> [-o out.pdf] [--title NAME]
open-csv csv delete-rows <file> --rows 2,4-6 [-o out.csv]
open-csv csv delete-columns <file> --columns 2,4-6 [-o out.csv]
open-csv csv move-row <file> --from N --to N [-o out.csv]
open-csv csv move-column <file> --from N --to N [-o out.csv]
open-csv csv split <file> --rows N [-o output-dir]
open-csv sqlite tables <db>
open-csv sqlite schema <db> [table]
open-csv sqlite query <db> <sql> [--limit N]
open-csv sqlite exec <db> <sql>
open-csv sqlite import <db> <file.csv> [--table t] [--append]
open-csv sqlite export <db> <table|SELECT …> <out.csv>   # '-' = stdout
open-csv sqlite rows <db> <table> [--limit N]            # JSON rows
open-csv sqlite update <db> <table> --rowid N --set col=value
open-csv sqlite insert <db> <table> --set col=value
open-csv sqlite delete <db> <table> --rowid N
open-csv sqlite dbml <db> [-o file.dbml]                  # DBML schema
```

`inspect`, `stats` and `sqlite query` emit JSON with `--json`/by default so
they compose with `jq` and scripts. Delimiters (`,` `\t` `;` `|`) are sniffed
automatically; override with `-d`. Row positions are 1-based line numbers
(including any header row); column positions are 1-based. Transformations write
CSV to stdout unless `-o/--output` is given. `split` streams large inputs and
repeats a detected header in every chunk without counting it toward `--rows`;
chunks are named `<stem>.part-00001.<ext>` and existing chunk files are never
overwritten. `from-xml` flattens repeated-row XML: uniformly-named object-shaped
row elements become header columns (sparsely populated columns are unioned),
while positional `<cell>` rows round-trip without a synthetic header.

## Editor extensions

All three extensions target the same job: **replace Edit CSV + Rainbow CSV**
with one toolkit.

- **VS Code** (`open-csv-vscode`): per-column rainbow highlighting
  (contributed theme colors), CSV/TSV language contributions, shape inspect,
  column stats, an **editable CSV custom editor** (edit cells; add, delete,
  and move rows/columns), command-palette row/column transformations, CSV
  splitting, and XML→CSV conversion, plus an **editable SQLite custom editor** (open any
  `.db`/`.sqlite` file — browse
  tables, edit cells, add/delete rows), DBML export, and `csv to-sqlite` /
  `sqlite *` commands that shell out to the `open-csv` CLI
  (`opencsv.cliPath` setting).
- **Zed** (`open-csv-zed`): wasm extension with `/open-csv-*` slash
  commands — CSV inspect/head/stats plus row/column delete/move transformations
  parsed in-process (append `write` to rewrite the file through the CLI), CSV
  splitting and `/open-csv-xml-to-csv` through the CLI, and
  `/open-csv-sqlite-{tables,rows,dbml,update,insert,delete}` delegated to the
  `open-csv` CLI on PATH.
- **JetBrains** (`open-csv-jetbrains`): Tools-menu actions for CSV inspect,
  stats, row/column delete/move, splitting, XML→CSV conversion, SQLite
  import/tables/schema/query/export, an editable **SQLite table browser**
  dialog, and DBML generation — all via the CLI.

## Web editors

`/editors/lite` — a single-grid CSV/TSV editor (cell editing, formulas, find,
filters, row/column add/delete/move, CSV/TSV/XML import, CSV/TSV/XLSX export, and
split-CSV ZIP export).

`/editors/full` — the multi-sheet workbook (sheet tabs, frozen panes,
comments, fill handle, localStorage persistence).
Both are static, client-side only, and need no account.

## Development

```bash
make help          # cargo + pnpm entry points
make build         # cargo build (workspace)
make cli           # release build + smoke test
make test          # cargo test + landing vitest
make lint          # clippy -D warnings
make landing       # next build → packages/landing/out
make extensions    # build all three editor extensions
make ci            # ./scripts/ci.sh — full local CI reproduction
```

pnpm 12 + Node 26 workspace for the JS side (`packages/**`); Cargo workspace
for `crates/*` (the Zed extension is excluded — it only builds for
`wasm32-wasip2`).

## License

MIT — see [LICENSE](LICENSE).
