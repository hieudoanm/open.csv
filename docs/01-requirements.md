# 01 — Requirements

## Functional requirements

- **FR-1** `csv inspect` shows file shape: delimiter, rows, columns,
  header — with dialect sniffing, not required flags.
- **FR-2** `csv head` prints the first N rows; `csv stats` reports
  per-column fill, numeric ratio, min/max and distinct counts.
- **FR-3** `csv query` runs real SQL over the file via an in-memory
  SQLite table named after the file stem.
- **FR-4** `csv to-sqlite` imports a CSV into a SQLite database;
  `sqlite import`/`export` move data between CSV and SQLite both ways.
- **FR-5** `sqlite tables`/`schema`/`query`/`exec` cover inspection,
  DDL and DML against `.db`/`.sqlite` files.
- **FR-6** `--json` output on `inspect`, `stats` and `sqlite query` is a
  stable machine-readable contract for `jq` and scripts.
- **FR-7** Editor extensions (VS Code, Zed, JetBrains) provide rainbow
  columns, inspect/stats and CLI-bridged commands — replacing the usual
  CSV-extension stack.
- **FR-8** Browser editors `/editors/lite` (single grid) and
  `/editors/full` (multi-sheet workbook) edit CSV/TSV fully client-side.

## Non-functional requirements

- **NFR-1** One static binary; SQLite compiled in; zero runtime
  dependencies, zero configuration.
- **NFR-2** Fully local — no network calls, nothing uploaded.
- **NFR-3** Deterministic output: same input → same bytes; non-zero exit
  codes on failure so the tool is safe in Makefiles and CI.
- **NFR-4** `open-csv-cli` stays thin — all logic in `open-csv-core`.
