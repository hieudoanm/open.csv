# open-csv-core — Agent Guide

Library crate: CSV sniffing/stats + SQLite helpers + DBML generation. No
I/O beyond file reads/writes it is asked to do; no CLI formatting.

Modules: `csv` (dialect sniffing, stats), `sqlite` (`SqliteDb` — queries,
introspection, rowid-addressed row ops), `dbml` (DBML schema output),
`xml` (CSV records → escaped/sanitized XML), `pdf` (records → paginated
PDF table via printpdf base-14 fonts).

## Conventions

- Public types derive `Serialize` where the CLI emits `--json`.
- Identifier interpolation goes through `quote_ident` — never format user
  input into SQL directly.
- `looks_like_header` is the single header heuristic — `inspect`, `stats`
  and the importers all share it; don't fork it.

## Validation

```bash
cargo test -p open-csv-core
cargo clippy -p open-csv-core --all-targets -- -D warnings
```
