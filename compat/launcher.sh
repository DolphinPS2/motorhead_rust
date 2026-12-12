#!/usr/bin/env bash
set -e
APP_DIR="/usr/share/motorhead-rust"
[ -n "$SNAP" ] && [ -d "$SNAP/usr/share/motorhead-rust" ] && APP_DIR="$SNAP/usr/share/motorhead-rust"
[ -d "$APP_DIR" ] || APP_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/motorhead-rust"
VENV_DIR="$DATA_DIR/venv"
mkdir -p "$DATA_DIR"

if [ "$1" = "--game" ]; then
    exec "$APP_DIR/motorhead" "${@:2}"
elif [ "$1" = "--launcher" ]; then
    exec "$APP_DIR/motorhead-launcher" "${@:2}"
fi

if [ -n "$SNAP" ] && [ -x "$SNAP/opt/venv/bin/python" ]; then
    exec "$SNAP/opt/venv/bin/python" "$APP_DIR/motorhead-tray.py" "$@"
fi

if python3 -c "import PySide6" 2>/dev/null; then
    exec python3 "$APP_DIR/motorhead-tray.py" "$@"
fi

if [ ! -x "$VENV_DIR/bin/python" ]; then
    python3 -m venv --system-site-packages "$VENV_DIR"
    "$VENV_DIR/bin/pip" install --quiet --upgrade pip PySide6
fi
exec "$VENV_DIR/bin/python" "$APP_DIR/motorhead-tray.py" "$@"
