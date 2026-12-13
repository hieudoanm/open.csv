# open-csv-core

CSV and SQLite primitives shared by the `open-csv` CLI and editor tooling.

- `csv` — delimiter sniffing (`,` `\t` `;` `|`), record reading, header
  heuristic, `CsvInfo`/`ColumnStats` (serde-serializable for `--json`)
- `sqlite` — `SqliteDb` wrapper: open/create, `query_json` (rows → JSON),
  table listing with row counts, CSV import helpers, identifier quoting

Zero CLI concerns — no clap, no printing. All fallible APIs return
`CsvError`/`SqliteError` (`thiserror`).
