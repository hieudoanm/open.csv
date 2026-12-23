#!/usr/bin/env bash
# Build open-csv-sheet and install the .app into /Applications (or
# ~/Applications), then launch it — the bundled app is what shows the real
# dock icon.
set -euo pipefail

APP_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$APP_DIR/scripts/package-app.sh"

# Quit a running instance (debug or bundled) so the bundle can be replaced
# cleanly and the new build is what launches.
osascript -e 'tell application "open-csv Sheet" to quit' 2>/dev/null || true
pkill -f "open-csv-sheet" 2>/dev/null || true
sleep 0.5

DEST="/Applications"
if [ ! -w "$DEST" ]; then
  DEST="$HOME/Applications"
  mkdir -p "$DEST"
fi
rm -rf "$DEST/open-csv Sheet.app"
cp -R "$APP_DIR/target/dist/open-csv Sheet.app" "$DEST/open-csv Sheet.app"
xattr -dr com.apple.quarantine "$DEST/open-csv Sheet.app" 2>/dev/null || true
open "$DEST/open-csv Sheet.app"
echo "Installed and launched $DEST/open-csv Sheet.app"
