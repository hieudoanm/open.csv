# 03 — User Stories

- **US-1** As a data user, I want `open-csv csv inspect file.csv` to tell
  me the shape of a file I have never seen, without opening a spreadsheet.
- **US-2** As an analyst, I want `csv stats` per-column numbers so I can
  sanity-check a dataset before modelling.
- **US-3** As a developer, I want `csv query --sql "SELECT … GROUP BY …"`
  so I can answer questions without importing pandas or loading a DB GUI.
- **US-4** As a pipeline author, I want `--json` output and non-zero exit
  codes so OpenCSV composes inside Makefiles and CI.
- **US-5** As a DB user, I want `csv to-sqlite` / `sqlite export` to move
  data between files and databases with one command.
- **US-6** As an editor user, I want rainbow columns and inspect/stats in
  VS Code/Zed/JetBrains instead of installing three CSV extensions.
- **US-7** As a browser user, I want `/editors/lite` and `/editors/full`
  to edit CSV/TSV without installing anything.
