# scripts

Helper scripts for `open.csv`. Run from the repository root unless noted otherwise.

## `ci.sh`

Local reproduction of .github/workflows/ci.yaml.

## `install-local.sh`

Build open-csv from source and install to ~/.local/bin.

## `install.sh`

Download and install the prebuilt artifacts from the latest GitHub Release (`curl | sh`-style installer).

## `release.sh`

Dispatch the CI / Release workflow for a tag (default: latest).
