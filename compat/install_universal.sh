#!/usr/bin/env bash
set -e
SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN="$HOME/.local/bin"
APP="$HOME/.local/share/motorhead-rust-app"
DESK="$HOME/.local/share/applications"
ICON="$HOME/.local/share/icons/hicolor/scalable/apps"
mkdir -p "$BIN" "$APP" "$DESK" "$ICON"
cp -rf "$SRC/app/"* "$APP/"
cp -f "$SRC/launcher.sh" "$BIN/motorhead-rust"
sed -i "s|/usr/share/motorhead-rust|$APP|g" "$BIN/motorhead-rust"
chmod +x "$BIN/motorhead-rust" "$APP/motorhead" "$APP/motorhead-launcher" "$APP/motorhead-tray.py"
cp -f "$SRC/motorhead-rust.svg" "$ICON/motorhead-rust.svg"
printf "[Desktop Entry]
Type=Application
Name=Motorhead (1998) RU
Exec=$BIN/motorhead-rust
Icon=motorhead-rust
Categories=Game;ArcadeGame;
" > "$DESK/motorhead-rust.desktop"
chmod +x "$DESK/motorhead-rust.desktop"
command -v zenity >/dev/null 2>&1 && zenity --info --text="Motorhead (1998) RU установлен!" || echo "Motorhead (1998) RU installed!"
