#!/bin/bash
set -e

APOHARA_DIR="${APOHARA_DIR:-$HOME/.apohara}"
BIN_DIR="$APOHARA_DIR/bin"
CONFIG_DIR="$APOHARA_DIR/config"

echo "Installing APOHARA Framework..."

mkdir -p "$BIN_DIR" "$CONFIG_DIR"

if command -v cargo &> /dev/null; then
    echo "Building from source..."
    cd "$(dirname "$0")"
    cargo build --release
    cp target/release/apohara "$BIN_DIR/" 2>/dev/null || cp target/debug/apohara "$BIN_DIR/"
    # Binario para los hooks del plugin (referenciado via ${CLAUDE_PLUGIN_ROOT}/bin/apohara)
    mkdir -p bin
    cp target/release/apohara bin/apohara 2>/dev/null || cp target/debug/apohara bin/apohara
    chmod 755 bin/apohara
else
    echo "Cargo not found. Please install Rust: https://rustup.rs"
    exit 1
fi

if [ ! -f "$CONFIG_DIR/apohara.toml" ]; then
    cp "$(dirname "$0")/apohara.toml" "$CONFIG_DIR/"
fi

# Cablear la statusline en ~/.claude/settings.json (con backup)
SETTINGS="$HOME/.claude/settings.json"
BIN_ABS="$HOME/.apohara/bin/apohara"
if command -v jq >/dev/null 2>&1; then
    mkdir -p "$HOME/.claude"
    [ -f "$SETTINGS" ] || echo '{}' > "$SETTINGS"
    cp "$SETTINGS" "$SETTINGS.bak-$(date +%Y%m%d%H%M%S)"
    if jq --arg cmd "$BIN_ABS statusline" \
          '.statusLine = {type:"command", command:$cmd, padding:0}' \
          "$SETTINGS" > "$SETTINGS.tmp"; then
        mv "$SETTINGS.tmp" "$SETTINGS"
        echo "statusLine cableado en $SETTINGS (backup .bak-*)"
    else
        rm -f "$SETTINGS.tmp"
        echo "no pude actualizar $SETTINGS; añadi manualmente statusLine.command = \"$BIN_ABS statusline\""
    fi
else
    echo "jq no encontrado; añadi manualmente statusLine.command = \"$BIN_ABS statusline\""
fi

echo "Adding to PATH..."
# Idempotente: solo añade la línea si no está ya presente.
if [ -f "$HOME/.bashrc" ] && ! grep -q '.apohara/bin' "$HOME/.bashrc"; then
    echo 'export PATH="$HOME/.apohara/bin:$PATH"' >> "$HOME/.bashrc"
fi
if [ -f "$HOME/.zshrc" ] && ! grep -q '.apohara/bin' "$HOME/.zshrc"; then
    echo 'export PATH="$HOME/.apohara/bin:$PATH"' >> "$HOME/.zshrc"
fi

echo "APOHARA installed successfully!"
echo "Run 'apohara version' to verify."