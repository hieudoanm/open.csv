# 09 — Testing Strategy

- **Rust** — `cargo test --workspace` covers `open-csv-core` (sniffing,
  stats, SQLite helpers) and `open-csv-cli` end-to-end; CI smoke-tests
  the release binary (`csv inspect` on a fixture).
- **Determinism** — identical inputs must produce identical output;
  snapshot/`--json` comparisons are the regression net.
- **Fixtures** — `examples/` holds sample CSV/SQLite files used by tests
  and docs.
- **JS side** — `pnpm typecheck && pnpm lint && pnpm test && pnpm build`
  per package; landing build must emit `out/` with the `/editors*`
  routes.
- **Coverage** — keep new/changed code tested; `--json` contract changes
  require explicit review since scripts depend on field names.
