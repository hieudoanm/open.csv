# 10 — Implementation Plan

## Delivered

- `open-csv` CLI: `csv` (inspect/head/stats/query/to-sqlite) and
  `sqlite` (tables/schema/query/exec/import/export) subcommands with
  `--json` output.
- `open-csv-core` library with dialect sniffing, column stats and
  SQLite helpers.
- Landing site with `/downloads` and the two browser editors.
- Editor extensions for VS Code, Zed and JetBrains (in progress per
  `packages/extensions/editors/README.md`).
- CI: CLI quality + release matrix (`cli-open-csv-<triple>`), landing
  build/deploy.

## Next

- Complete editor extension surfaces (JetBrains polish, Zed wasm
  coverage).
- Browser editor parity work ported from omni.
- Consider `install.sh` checksum coverage as the release matrix grows.
