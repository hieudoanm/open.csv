# open-csv-jetbrains — Agent Guide

Kotlin IntelliJ plugin; all work delegates to the `open-csv` CLI via
`ProcessBuilder` off the EDT. Modeled on markers-jetbrains.

## Layout

- `OpenCsvCli.kt` — pure argument builders + file-type checks (IDE-free,
  unit-tested)
- `actions/OpenCsvActions.kt` — notifications + `runCli` + the CSV/SQLite
  actions; IDE-bound, excluded from the coverage gate
- `actions/SqliteBrowserDialog.kt` — editable JTable browser for database
  tables (cell edits → `sqlite update`, add/delete row buttons); parses
  `tables --json`/`rows` output with Gson
- `OpenCsvSettings*.kt` — CLI path persisted to `opencsv.xml`
- `plugin.xml` — id `io.github.hieudoanm.opencsv.idea`

## Conventions

- Requires the `open-csv` CLI on PATH (or configured path); the plugin
  embeds nothing.
- Keep new pure logic in `OpenCsvCli.kt` (or another IDE-free class) so
  `koverVerify` stays above 80%.
- Gradle wrapper is committed; don't bump platform/Kotlin versions without
  checking the other repos' plugins.

## Validation

`./gradlew test koverVerify` must pass before packaging.
