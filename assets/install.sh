#!/bin/sh
set -e
cd "$(dirname "$0")"

BIN="$HOME/.local/bin"
APPS="$HOME/.local/share/applications"
ICONS="$HOME/.local/share/icons/hicolor/256x256/apps"

mkdir -p "$BIN" "$APPS" "$ICONS"
cp bin/Tetris "$BIN/"
cp share/icons/hicolor/256x256/apps/tetris.png "$ICONS/"
sed "s|^Exec=.*|Exec=$BIN/Tetris|" share/applications/tetris.desktop > "$APPS/tetris.desktop"
update-desktop-database "$APPS" 2>/dev/null || true

echo "Installed. Look for Tetris in your app menu."