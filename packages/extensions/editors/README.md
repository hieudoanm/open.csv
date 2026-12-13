# open-csv editor extensions

Editor integrations for the open-csv CSV/SQLite toolkit — together they
replace the typical "Edit CSV + Rainbow CSV" extension stack.

| Dir | Editor | Approach |
| --- | ------ | -------- |
| `vscode/` | VS Code | TS extension: rainbow column highlights, CSV inspect/stats, `open-csv` CLI commands |
| `zed/`    | Zed      | Rust `cdylib` → `wasm32-wasip2`; `/open-csv-*` slash commands, in-process CSV parsing |
| `jetbrains/` | JetBrains | Kotlin plugin; Tools-menu actions shelling out to the `open-csv` CLI |

See each subdirectory's README/AGENTS.md for build commands.
