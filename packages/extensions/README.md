# packages/extensions — open.csv editor extensions

Editor integrations for [open.csv](../../README.md), the CSV/TSV + SQLite
inspector. All three editors delegate to the `open-csv` CLI (or its core
heuristics) — see each subdirectory's `AGENTS.md` for details.

## Layout

- `editors/vscode/` (`@open.csv/open-csv-vscode`) — VS Code extension (TypeScript,
  esbuild, no wasm): per-column rainbow delimiter decorations
  (`opencsv.rainbow.N` theme colors), document shape report in the status
  bar, and a `child_process` bridge to the `open-csv` binary.
- `editors/zed/` (`open-csv-zed`) — Zed extension: `cdylib` for
  `wasm32-wasip2` only, excluded from the root Cargo workspace; assistant
  slash commands must match `extension.toml`.
- `editors/jetbrains/` (`open-csv-jetbrains`) — IntelliJ Platform plugin
  (Kotlin) running `open-csv` via `ProcessBuilder` off the EDT; argument
  builders in pure `OpenCsvCli.kt`.

## Commands

Run inside each editor directory:

```bash
pnpm install && pnpm build && pnpm typecheck && pnpm lint   # vscode
cargo build --target wasm32-wasip2                          # zed
./gradlew build                                             # jetbrains
```

Requires the `open-csv` CLI on `PATH` (or configured) for CLI-backed actions.

## Conventions

- Delimiter sniffing in the VS Code extension mirrors `open-csv-core`'s
  heuristic — keep them aligned.
- Rainbow colors are contributed via `package.json` theme colors — never
  hardcode hex values.
- Keep Zed's `Cargo.lock` committed; Zed builds extensions from source.
