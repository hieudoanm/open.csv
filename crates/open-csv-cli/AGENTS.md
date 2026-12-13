# open-csv-cli — Agent Guide

Binary crate: clap parsing, file existence checks, output formatting,
exit codes. All real work happens in `open-csv-core` — keep it that way.

## Conventions

- clap derive; subcommand enums live in `csv_cmd.rs` / `sqlite_cmd.rs`.
- `DelimiterArg` (`-d/--delimiter`) is the shared override flag.
- JSON output uses `serde_json::to_string_pretty`; tables print aligned
  columns. Don't add colorized output — scripts consume this.

## Validation

```bash
cargo build -p open-csv-cli
cargo run -p open-csv-cli -- csv inspect file.csv
cargo clippy -p open-csv-cli --all-targets -- -D warnings
```
