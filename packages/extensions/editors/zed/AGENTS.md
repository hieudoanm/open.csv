# open-csv-zed — Agent Guide

Zed extension: `cdylib` built for `wasm32-wasip2` only. Excluded from the
root Cargo workspace — do not add to `members`.

## Conventions

- `extension.toml` `[slash_commands.*]` entries must match the `match` arms
  in `src/lib.rs`.
- Keep `Cargo.lock` committed — Zed builds from source.
- No `rusqlite`/`open-csv-core` deps — they don't compile to wasm; the CSV
  parser in `lib.rs` intentionally mirrors `open-csv-core`'s sniffing.
- `/open-csv-sqlite-*` commands spawn the `open-csv` CLI via
  `zed::process::Command` (API ≥ 0.7) — the CLI must be on PATH; there is no
  configurable path setting.
- Release asset name is fixed: `extension-zed-open-csv.tar.gz`.

## Validation

`make lint` + `make build` (wasm32-wasip2) must pass.
