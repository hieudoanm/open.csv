# open-csv-jetbrains

IntelliJ Platform plugin for the OpenCSV CSV/SQLite toolkit. Tools-menu
actions shell out to the `open-csv` CLI (path configurable in
Settings → Tools → OpenCSV).

- CSV: Inspect, Column Stats, Import into SQLite
- SQLite: List Tables, Show Schema, Query, Export to CSV,
  **Browse SQLite Tables** (editable grid dialog — cell edits, add/delete
  rows via the CLI), Generate DBML

## Develop

```bash
./gradlew runIde       # sandbox IDE with the plugin
./gradlew buildPlugin  # → build/distributions/open-csv-jetbrains-<v>.zip
./gradlew test         # unit tests (pure-Kotlin helpers)
```
