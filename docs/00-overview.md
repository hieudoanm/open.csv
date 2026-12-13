# 00 — Overview

Product vision and scope for `open-csv`.

`open-csv` is a CSV and SQLite toolkit in a single Rust binary. It exists to
replace the pile of one-off scripts people write to answer simple questions
about tabular data:

- "What does this CSV actually look like?" → `open-csv csv inspect`
- "Give me per-column stats" → `open-csv csv stats`
- "Run a quick GROUP BY without importing anything" → `open-csv csv query`
- "Load this CSV into my database" → `open-csv sqlite import` /
  `open-csv csv to-sqlite`
- "Dump this table back out" → `open-csv sqlite export`

Design goals:

- **Zero configuration.** No config file, no project scaffolding — point the
  binary at a file.
- **Zero runtime dependencies.** One static binary; SQLite is compiled in.
- **Scriptable.** Deterministic output, `--json` where it matters, non-zero
  exit codes on failure — safe in Makefiles, CI jobs and pipelines.
- **Local-first.** Everything runs on your machine; nothing is uploaded.

Non-goals (for now): a query REPL, a GUI, streaming multi-GB files, and
non-SQLite database drivers.
