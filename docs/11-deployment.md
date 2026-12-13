# 11 — Deployment

- **CI** (`.github/workflows/ci.yaml`) — `CLI - Quality` (fmt, clippy
  `-D warnings`, tests) and `CLI - Build` matrix producing
  `cli-open-csv-<triple>` release artifacts; landing build + GitHub
  Pages deploy under `basePath: /open.csv`.
- **Releases** — binaries attached to GitHub Releases; naming shared by
  CI, `RELEASE.md`, `scripts/install.sh` and `scripts/install-local.sh`.
- **Installers** — `scripts/install.sh` downloads a release artifact;
  `install-local.sh` builds from the checkout.
- **Web** — `packages/landing` static export → GitHub Pages; the browser
  editors ship inside the same `out/` bundle — no separate deployment.
