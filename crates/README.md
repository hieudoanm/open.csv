# crates/ — open.csv Rust workspace

The Rust workspace behind the CSV & SQLite toolkit — parsing, dialect sniffing, inspect and stats core consumed by the CLI, editor extensions and desktop sheet.

Members of the root Cargo workspace. Clients (CLI, desktop, extensions,
landing) never reimplement shared logic — they consume these crates.

| Crate | Kind | Purpose |
| ----- | ---- | ------- |
| [`open-csv-cli`](open-csv-cli/) | binary (`open-csv`) | open-csv — CSV and SQLite toolkit |
| [`open-csv-core`](open-csv-core/) | library | CSV and SQLite primitives for the open-csv toolkit |

## Commands

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo run -p open-csv-cli   # run the CLI
```

The Rune desktop app under `packages/apps/desktop/rune` is deliberately
**excluded** from this workspace — it pins the Rune framework by git revision
and carries its own lockfile.
