# Contributing to open-csv

Thanks for contributing to open-csv — a CSV and SQLite toolkit in a single
Rust binary.

## Repository layout

- `crates/open-csv-core` — library: CSV parsing and dialect sniffing,
  per-column statistics, SQLite helpers.
- `crates/open-csv-cli` — the `open-csv` binary (clap). Thin layer; all
  logic lives in `open-csv-core`.
- `packages/landing` — Next.js static-export site deployed to GitHub Pages.
- `packages/extensions/editors/` — editor extensions (VS Code, Zed,
  JetBrains), work in progress.
- `assets/` — canonical branding SVGs; `assets/svg-to-png.sh` and
  `assets/sync-assets.sh` regenerate PNGs and sync into
  `packages/landing/public/`.
- `scripts/` — `install.sh` / `install-local.sh` for end users.

## Ground rules

- Keep `open-csv-cli` thin — parsing and formatting only; business logic
  belongs in `open-csv-core`.
- SQLite is the query engine: prefer real SQL over bespoke expression
  languages.
- Machine-readable output (`--json`) must stay stable — scripts depend on it.
- Deterministic output for identical inputs.
- No network access in the toolkit; everything is local.

## Development

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

For the landing site:

```bash
pnpm install
pnpm typecheck && pnpm lint && pnpm build
```

Git hooks (Husky + lint-staged + commitlint) enforce Conventional Commits and
Prettier/Rustfmt formatting on commit — install them once with
`pnpm install` at the repo root.

## License

By contributing you agree your contributions are licensed under the project's
[MIT license](LICENSE).
