#!/usr/bin/env bash
# Build (if needed) and install Task Manager for the current user.
set -euo pipefail
cd "$(dirname "$0")/.."

if [ ! -x target/release/task-manager ]; then
  echo "Building release binary (this can take a few minutes the first time)…"
  cargo build --release
fi

BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"

install -Dm755 target/release/task-manager "$BIN_DIR/task-manager"
install -Dm644 assets/task-manager.svg "$ICON_DIR/task-manager.svg"
mkdir -p "$APP_DIR"
sed "s|@EXEC@|$BIN_DIR/task-manager|g" assets/task-manager.desktop.in > "$APP_DIR/task-manager.desktop"
chmod 644 "$APP_DIR/task-manager.desktop"

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database -q "$APP_DIR" || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t -f "$HOME/.local/share/icons/hicolor" || true

echo "Installed:"
echo "  binary:  $BIN_DIR/task-manager"
echo "  launcher: $APP_DIR/task-manager.desktop"
echo "Launch it from your app grid, or run: $BIN_DIR/task-manager"
