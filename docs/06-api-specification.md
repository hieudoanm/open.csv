# 06 — API Specification

## `open-csv csv`

| Command          | Description                                                                                          |
| ---------------- | ---------------------------------------------------------------------------------------------------- |
| `inspect`        | Show file shape: delimiter, rows, columns, header                                                    |
| `head`           | Print the first N rows (default 10)                                                                  |
| `stats`          | Per-column statistics: fill, numeric ratio, min/max, distinct count                                  |
| `query`          | Run SQL over the CSV (loaded into an in-memory SQLite table named after the file stem)               |
| `from-xml`       | Flatten repeated-row XML to CSV: header from object-shaped rows; positional `<cell>` rows kept as-is |
| `to-sqlite`      | Import a CSV into a SQLite database (creates the table if needed)                                    |
| `delete-rows`    | Delete rows: `--rows 2,4-6`; stdout or `-o` output                                                   |
| `delete-columns` | Delete columns: `--columns 2,4-6`; stdout or `-o` output                                             |
| `move-row`       | Move a row: `--from N --to N`; stdout or `-o` output                                                 |
| `move-column`    | Move a column: `--from N --to N`; stdout or `-o` output                                              |
| `split`          | Split into chunks: `--rows N`; `-o` output directory (default `<stem>-parts`)                        |

## `open-csv sqlite`

| Command  | Description                                              |
| -------- | -------------------------------------------------------- |
| `tables` | List tables with row counts (`--json` for machines)      |
| `schema` | Show the schema (all tables, or one)                     |
| `query`  | Run a read query and print JSON rows                     |
| `exec`   | Run arbitrary SQL (DDL/DML); prints affected row count   |
| `import` | Import a CSV file as a table                             |
| `export` | Export a table (or query result) to CSV                  |
| `rows`   | Show table rows as JSON (`_tb_rowid` on rowid tables)    |
| `update` | Update cells: `--rowid N --set col=value` (repeatable)   |
| `insert` | Insert a row: `--set col=value` (repeatable)             |
| `delete` | Delete a row by `--rowid`                                |
| `dbml`   | Generate DBML (dbdiagram.io) schema; `-o file` or stdout |

`update`/`insert`/`delete` operate on rowid-addressed tables; WITHOUT ROWID
tables are read-only through these commands. `--set` values are JSON-decoded
when possible (`30`, `9.5`, `true`, `null`, `"text"`), else stored as TEXT.

## Examples

```bash
open-csv csv inspect sales.csv
open-csv csv stats sales.csv --json | jq '.columns[].numeric_ratio'
open-csv csv query sales.csv --sql "SELECT region, SUM(units) FROM sales GROUP BY region"
open-csv csv to-sqlite sales.csv sales.db
open-csv csv delete-rows sales.csv --rows 12,20-24 > slim.csv
open-csv csv move-column sales.csv --from 4 --to 2 -o reordered.csv
open-csv csv split sales.csv --rows 10000 -o sales-parts
open-csv csv from-xml export.xml -o export.csv
open-csv sqlite tables sales.db
open-csv sqlite query sales.db "SELECT * FROM sales LIMIT 5"
open-csv sqlite export sales.db sales out.csv
open-csv sqlite rows sales.db sales --limit 5
open-csv sqlite update sales.db sales --rowid 3 --set region=EMEA
open-csv sqlite insert sales.db sales --set region=APAC --set units=10
open-csv sqlite dbml sales.db -o sales.dbml
```
