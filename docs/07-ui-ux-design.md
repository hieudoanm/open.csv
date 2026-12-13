# 07 — UI/UX Design

- **Landing** (`packages/landing`) — Next.js static export under
  `basePath: /open.csv`, DaisyUI themes `open-csv-light` /
  `open-csv-dark`, shared molecules per the cross-repo contract.
- **Browser editors** — `/editors/lite` is a single-grid CSV/TSV editor
  (cell editing, formulas, find); `/editors/full` is a multi-sheet
  workbook. Both run entirely client-side — files never leave the
  browser.
- **Editor extensions** — VS Code/Zed/JetBrains surfaces are thin
  wrappers over the same engine (WASM or CLI); UX conventions live in
  each package's own docs.
- **CLI UX** — stdout carries only command output; diagnostics go to
  stderr; `--json` is the scripting surface.
