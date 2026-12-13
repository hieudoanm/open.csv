# 04 — Architecture

## Crates

| Crate            | Role                                                        |
| ---------------- | ----------------------------------------------------------- |
| `open-csv-core` | Library: CSV parsing/dialect sniffing, column stats, SQLite helpers |
| `open-csv-cli`  | Thin clap layer exposing `csv` and `sqlite` subcommands     |

Dependency direction is one-way: `open-csv-cli` → `open-csv-core`. All
business logic lives in `open-csv-core`; the CLI only parses arguments and
formats output.

## Key design rules

- **SQLite is the query engine.** `csv query` loads the file into an in-memory
  SQLite database and runs real SQL — no bespoke expression language to
  maintain.
- **Dialect sniffing over flags.** Delimiter/quote detection happens
  automatically; explicit flags are an override, not a requirement.
- **JSON is a first-class output.** `inspect`, `stats` and `sqlite query`
  support `--json` so the toolkit composes with `jq` and scripts.
- **Deterministic output.** Same input → same bytes, so snapshots and diffs
  stay meaningful.

## Workspace

- Rust workspace rooted at `Cargo.toml` (`members = ["crates/*"]`).
- pnpm/Turborepo workspace for `packages/*` — currently only
  `packages/landing` (Next.js static export → GitHub Pages).
- `packages/extensions/editors/` holds editor extension skeletons
  (VS Code, Zed, JetBrains) — see its README.
