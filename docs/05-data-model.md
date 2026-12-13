# 05 — Data Model

## CSV side

- **Dialect** — delimiter, quote char and escape are sniffed
  automatically; explicit flags are an override, not a requirement.
- **Shape** — row count, column count, header row and per-column stats
  (fill, numeric ratio, min/max, distinct count) produced by
  `open-csv-core`.
- **Query mapping** — `csv query` loads rows into an in-memory SQLite
  table named after the file stem; SQL semantics are SQLite's, not a
  bespoke expression language.

## SQLite side

- Databases are opened directly via `rusqlite`; `tables`/`schema` expose
  sqlite_master metadata.
- `import`/`export` map CSV columns to table columns positionally; type
  affinity follows SQLite rules.

## Output contract

- `--json` payloads on `inspect`, `stats` and `sqlite query` are a public
  contract — keep field names stable.
- Human output is deterministic for identical inputs so snapshots and
  diffs stay meaningful.
