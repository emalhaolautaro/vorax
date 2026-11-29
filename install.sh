#!/usr/bin/env bash
set -euo pipefail

APP_ID="io.github.emalhaolautaro.Vorax"
BIN_DIR="$HOME/.local/bin"
APPS_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/64x64/apps"

mkdir -p "$BIN_DIR" "$APPS_DIR" "$ICON_DIR"

rm -f "$BIN_DIR/vorax"
cp target/release/vorax "$BIN_DIR/vorax"
chmod +x "$BIN_DIR/vorax"

cp assets/idle.png "$ICON_DIR/$APP_ID.png"

sed "s|^Exec=.*|Exec=$BIN_DIR/vorax|" "data/$APP_ID.desktop" > "$APPS_DIR/$APP_ID.desktop"

echo "VØRAX instalado:"
echo "  Binario: $BIN_DIR/vorax"
echo "  Ícono:   $ICON_DIR/$APP_ID.png"
echo "  Desktop: $APPS_DIR/$APP_ID.desktop"
echo ""
echo "Agregalo desde: COSMIC Settings -> Desktop -> Panel -> Configure panel applets"
