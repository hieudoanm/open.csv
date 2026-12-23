# AGENTS.md — OpenCSV

CSV & SQLite toolkit: a Rust CLI (`open-csv`), three editor extensions
(VS Code / Zed / JetBrains), a Next.js landing with browser spreadsheet
editors, and a shared Rust core.

## Structure

- `crates/open-csv-core` — library: CSV dialect sniffing, inspect, column
  stats; SQLite open/query/import helpers (`rusqlite`, bundled)
- `crates/open-csv-cli` — thin `open-csv` binary (clap derive); business
  logic stays in `open-csv-core`
- `packages/landing` — Next.js 16 static export → GitHub Pages
  (`basePath: "/open.csv"`); routes: `/`, `/downloads`, `/editors`,
  `/editors/lite`, `/editors/full`
- `packages/extensions/editors/vscode` — TS extension (esbuild bundle,
  `open-csv` CLI via `child_process`)
- `packages/extensions/editors/zed` — Rust `cdylib` for `wasm32-wasip2`,
  slash commands only (no CLI subprocess, no rusqlite — wasm can't bundle
  SQLite)
- `packages/extensions/editors/jetbrains` — Kotlin IntelliJ plugin shelling
  out to the `open-csv` CLI
- `packages/apps/desktop/rune` — `open-csv-sheet`: native CSV/TSV editor
  (Rune + rune-kit `EditableGrid` over `open-csv-core`); standalone crate,
  excluded from the workspace, own `Cargo.lock` (own AGENTS.md)

## Commands

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo run -p open-csv-cli -- csv inspect file.csv
cargo run -p open-csv-cli -- sqlite query db.sqlite "SELECT 1"

pnpm install
pnpm typecheck && pnpm lint && pnpm test && pnpm build   # turbo, all packages
make ci          # scripts/ci.sh — everything above + extensions + landing
```

## Conventions

- Rust 2024 edition; `cargo fmt` + `clippy -D warnings` must stay clean.
- `open-csv-cli` stays thin — parsing/SQLite logic lives in
  `open-csv-core` so the Zed wasm build and tests can share it (Zed uses
  its own small CSV parser because `rusqlite` doesn't compile to wasm).
- Landing: `output: "export"` stays; `basePath` is `/open.csv` in
  production. DaisyUI themes are `open-csv-light`/`open-csv-dark`.
- The `/editors/*` spreadsheet code lives under
  `src/{components,hooks,lib}/editors/csv/` — ported from omni; keep the
  atoms/molecules/organisms split.
- Editor extensions must not embed the CLI — they invoke `open-csv` on
  PATH (configurable) or parse CSV in-process (Zed).
- Conventional Commits (commitlint); git hooks via husky + lint-staged.

## Validation

- `cargo test --workspace` + clippy `-D warnings` + `cargo fmt --check`
- `pnpm typecheck`, `pnpm lint`, `pnpm test`, `pnpm build` per package
- `make -C packages/extensions/editors/zed lint && make -C .../zed build`
  (wasm32-wasip2)
- `cd packages/extensions/editors/jetbrains && ./gradlew test koverVerify`
- Landing `pnpm build` produces `out/` with `/editors*` routes
