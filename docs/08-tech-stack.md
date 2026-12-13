# 08 — Tech Stack

## Allowed

- **Rust** (workspace, `crates/*`) — `open-csv-core` library,
  `open-csv-cli` binary; `rusqlite` (bundled SQLite), `clap`, `serde`.
- **Node 26 + pnpm 12 + Turborepo** — `packages/*`.
- **Next.js 16 static export** (`output: "export"`) for the landing site.
- **Tailwind CSS + DaisyUI**; spreadsheet editor deps live only in
  `packages/landing`.
- **wasm32-wasip2** for the Zed extension `cdylib`.

## Forbidden

- No network calls anywhere — the toolkit is local-first.
- No config files, daemons, or runtime dependencies for the CLI.
- No bespoke query language — SQL via SQLite only.
- No server features/API routes in the landing app.
