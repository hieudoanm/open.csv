#!/bin/sh
# Build open-csv from source and install to ~/.local/bin,
# then install the VS Code extension if `code` is available.
#
# Usage:
#   ./scripts/install-local.sh                 # CLI + VS Code (default)
#   ./scripts/install-local.sh --cli           # CLI only
#   ./scripts/install-local.sh --vscode        # VS Code extension only
#   ./scripts/install-local.sh --zed           # Zed extension only
#   ./scripts/install-local.sh --jetbrains     # JetBrains plugin only
#   ./scripts/install-local.sh --zed ~/tmp     # DEST = download dir
set -eu

SCRIPT="$0"
cd "$(dirname "$0")/.."

VSCODE_DIR="packages/extensions/editors/vscode"
ZED_DIR="packages/extensions/editors/zed"
JETBRAINS_DIR="packages/extensions/editors/jetbrains"

MODE=all
DEST=""
for arg in "$@"; do
  case "$arg" in
    --cli)        MODE=cli ;;
    --vscode)     MODE=vscode ;;
    --zed)        MODE=zed ;;
    --jetbrains)  MODE=jetbrains ;;
    -h|--help)
      sed -n '2,12p' "$SCRIPT"
      exit 0
      ;;
    --*)          echo "error: unknown flag: $arg" >&2; exit 1 ;;
    *)            [ -z "$DEST" ] && DEST="$arg" || { echo "error: unexpected argument: $arg" >&2; exit 1; } ;;
  esac
done

install_cli() {
  cargo build --release -p open-csv-cli
  mkdir -p "$HOME/.local/bin"
  cp target/release/open-csv "$HOME/.local/bin/open-csv"
  echo "installed open-csv → $HOME/.local/bin/open-csv"
  echo "ensure $HOME/.local/bin is on your PATH"
}

install_vscode() {
  if ! command -v code >/dev/null 2>&1; then
    echo "note: 'code' not found — skipping VS Code extension install"
    return 0
  fi
  echo "building VS Code extension…"
  rm -rf "$VSCODE_DIR/dist" "$VSCODE_DIR/build"
  (cd "$VSCODE_DIR" && pnpm install --frozen-lockfile && pnpm package)
  # Remove any previously installed copy, then install the fresh vsix.
  code --uninstall-extension hieudoanm.@open.csv/open-csv-vscode >/dev/null 2>&1 || true
  code --install-extension "$VSCODE_DIR/build/extension-vscode-open-csv.vsix"
  echo "installed @open.csv/open-csv-vscode extension"
}

install_zed() {
  command -v cargo >/dev/null 2>&1 || { echo "error: cargo not found" >&2; exit 1; }
  command -v make >/dev/null 2>&1 || { echo "error: make not found" >&2; exit 1; }
  rustup target list --installed | grep -q wasm32-wasip2 \
    || { echo "error: wasm32-wasip2 target missing; run: rustup target add wasm32-wasip2" >&2; exit 1; }
  echo "building Zed extension (wasm32-wasip2 + tarball)"
  rm -rf "$ZED_DIR/target"
  (cd "$ZED_DIR" && make package)
  tarball="$ZED_DIR/download/extension-zed-open-csv.tar.gz"
  [ -f "$tarball" ] || { echo "error: expected $tarball after make package" >&2; exit 1; }

  dir="${DEST:-$HOME/Downloads}"
  mkdir -p "$dir/open-csv-zed"
  tar -xzf "$tarball" -C "$dir/open-csv-zed"
  echo "unpacked Zed extension to $dir/open-csv-zed"
  cat <<EOF

Next steps (Zed):
  1. Open the command palette → "zed: install extension"
  2. Choose "Install Dev Extension"
  3. Select: $dir/open-csv-zed
  The extension shells out to the 'open-csv' CLI for SQLite commands —
  install it too (./scripts/install-local.sh --cli) or keep it on PATH.
EOF
}

install_jetbrains() {
  command -v java >/dev/null 2>&1 || { echo "error: java not found; install JDK 21+" >&2; exit 1; }
  echo "building JetBrains plugin (./gradlew buildPlugin)"
  rm -rf "$JETBRAINS_DIR/build"
  (cd "$JETBRAINS_DIR" && ./gradlew buildPlugin --console=plain)
  zip=$(find "$JETBRAINS_DIR/build/distributions" -name '*.zip' | head -1)
  [ -f "$zip" ] || { echo "error: expected a plugin zip under $JETBRAINS_DIR/build/distributions" >&2; exit 1; }

  dir="${DEST:-$HOME/Downloads}"
  mkdir -p "$dir"
  cp "$zip" "$dir/open-csv-jetbrains.zip"
  echo "copied $dir/open-csv-jetbrains.zip"
  cat <<EOF

Next steps (JetBrains):
  1. Open Settings → Plugins → ⚙ → "Install Plugin from Disk…"
  2. Pick: $dir/open-csv-jetbrains.zip
  The plugin shells out to the 'open-csv' CLI — install it too
  (./scripts/install-local.sh --cli) or set the path in
  Settings → Tools → OpenCSV.
EOF
}

case "$MODE" in
  all)        install_cli; install_vscode ;;
  cli)        install_cli ;;
  vscode)     install_vscode ;;
  zed)        install_zed ;;
  jetbrains)  install_jetbrains ;;
esac
