# @open.csv/open-csv-vscode — Agent Guide

VS Code extension (TypeScript, esbuild CJS bundle, no wasm).

## Layout

- `src/csv.ts` — quote-aware line splitting + delimiter sniffing (mirrors
  `open-csv-core`'s heuristic)
- `src/rainbow.ts` — per-column `ThemeColor('opencsv.rainbow.N')`
  decorations; colors are contributed in `package.json`, never hardcode hex
- `src/inspect.ts` — document shape report + status-bar text
- `src/cli.ts` — `child_process` bridge to the `open-csv` binary
- `src/csvEditor.ts` — `CustomTextEditorProvider` (`opencsv.csvEditor`,
  default for `*.csv`/`*.tsv`): spreadsheet grid webview, debounced auto-save
  back through the backing `TextDocument`
- `src/activeDocument.ts` — resolves the "current" table file from either a
  text editor or a focused custom editor; all commands go through it
- `src/sqliteEditor.ts` — `CustomTextEditorProvider` for `.db`/`.sqlite`/
  `.sqlite3`/`.db3`/`.sdb`: self-contained webview (inline HTML/JS, CSP
  nonce) showing a table list + editable grid; all reads/writes go through
  `open-csv sqlite rows|update|insert|delete` — no sqlite code in the
  extension itself
- `src/extension.ts` — activation wiring only

## Conventions

- `package.json` `name` stays unscoped (`@open.csv/open-csv-vscode`) — vsce rejects
  `@scope/*`.
- `@types/vscode` must not exceed `engines.vscode`.
- Rainbow decorations are capped (5000 lines) and debounced (250 ms) — keep
  it that way for large files.

## Validation

`pnpm typecheck`, `pnpm lint`, `pnpm build`, `pnpm package`.
