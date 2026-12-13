#!/bin/sh
# Install the open-csv CLI from the latest GitHub release.
# Usage: curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.csv/master/scripts/install.sh | sh
set -eu

REPO="hieudoanm/open.csv"
BIN="open-csv"
DEST="${HOME}/.local/bin"

os="$(uname -s | tr '[:upper:]' '[:lower:]')"
arch="$(uname -m)"

case "$os" in
  darwin) os="apple-darwin" ;;
  linux)  os="unknown-linux-gnu" ;;
  *) echo "unsupported OS: $os" >&2; exit 1 ;;
esac

case "$arch" in
  arm64|aarch64) arch="aarch64" ;;
  x86_64|amd64)  arch="x86_64" ;;
  *) echo "unsupported arch: $arch" >&2; exit 1 ;;
esac

asset="cli-open-csv-${arch}-${os}"
[ "$os" = "apple-darwin" ] && asset="cli-open-csv-${arch}-apple-darwin"

url="https://github.com/${REPO}/releases/latest/download/${asset}"
echo "downloading ${url}"

mkdir -p "$DEST"
tmp="$(mktemp)"
trap 'rm -f "$tmp"' EXIT

curl -fsSL "$url" -o "$tmp"
chmod +x "$tmp"
mv "$tmp" "$DEST/$BIN"
trap - EXIT

echo "installed $BIN → $DEST/$BIN"
echo "ensure $DEST is on your PATH"
