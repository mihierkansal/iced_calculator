#!/usr/bin/env bash
set -euo pipefail

# --- Configuration ---
APP_NAME="Iced Calculator"
BINARY_NAME="iced_calculator"      
ICON_NAME="accessories-calculator"  
COMMENT="Calculator app written in Iced"
CATEGORIES="Utility;"
# ---------------------

INSTALL_BIN_DIR="$HOME/.local/bin"
INSTALL_APP_DIR="$HOME/.local/share/applications"
DESKTOP_FILE="$INSTALL_APP_DIR/$BINARY_NAME.desktop"

echo "Building $APP_NAME in release mode..."
cargo build --release

echo "Installing binary to $INSTALL_BIN_DIR..."
mkdir -p "$INSTALL_BIN_DIR"
install -m 755 "target/release/$BINARY_NAME" "$INSTALL_BIN_DIR/$BINARY_NAME"

echo "Creating desktop entry at $DESKTOP_FILE..."
mkdir -p "$INSTALL_APP_DIR"
cat <<EOF > "$DESKTOP_FILE"
[Desktop Entry]
Type=Application
Name=$APP_NAME
Comment=$COMMENT
Exec=$INSTALL_BIN_DIR/$BINARY_NAME
Icon=$ICON_NAME
Terminal=false
Categories=$CATEGORIES
StartupWMClass=$BINARY_NAME
EOF

chmod 644 "$DESKTOP_FILE"
 
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$INSTALL_APP_DIR"
fi

echo "Installation complete"
