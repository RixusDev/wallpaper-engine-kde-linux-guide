#!/usr/bin/env bash
set -euo pipefail

BIN_DIR="${HOME}/.local/bin"
ICON_DIR="${HOME}/.local/share/icons/hicolor/256x256/apps"
APP_DIR="${HOME}/.local/share/applications"
REPO_API="https://api.github.com/repos/RixusDev/wallpaper-engine-kde-linux-guide/releases/latest"

mkdir -p "$BIN_DIR" "$ICON_DIR" "$APP_DIR"

echo "Baixando última versão do Wallpaper Engine KDE Helper..."
DL_URL=$(curl -fsSL -H "User-Agent: we-kde-helper" "$REPO_API" | grep -oE 'https://github.com/[^"]+/we-kde-helper' | head -n 1 || true)

if [ -n "$DL_URL" ]; then
    curl -fL -o "${BIN_DIR}/we-kde-helper" "$DL_URL"
    chmod +x "${BIN_DIR}/we-kde-helper"
else
    SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
    MANIFEST="${SCRIPT_DIR}/../app/src-tauri/Cargo.toml"
    echo "Release pré-compilada não encontrada; compilando a partir do código-fonte com cargo..."
    cargo build --release --manifest-path "$MANIFEST"
    install -m 755 "${SCRIPT_DIR}/../app/src-tauri/target/release/we-kde-helper" "${BIN_DIR}/we-kde-helper"
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -f "${SCRIPT_DIR}/../app/src-tauri/icons/icon.png" ]; then
    cp "${SCRIPT_DIR}/../app/src-tauri/icons/icon.png" "${ICON_DIR}/we-kde-helper.png"
fi

cat > "${APP_DIR}/we-kde-helper.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Wallpaper Engine KDE Helper
GenericName=Wallpaper Engine KDE Manager
Comment=Install, optimize, and update Wallpaper Engine on KDE Plasma 6
Exec=${BIN_DIR}/we-kde-helper
Icon=${ICON_DIR}/we-kde-helper.png
Terminal=false
Categories=Utility;Settings;System;
Keywords=wallpaper;kde;plasma;vram;game mode;
StartupWMClass=we-kde-helper
EOF

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" || true
command -v kbuildsycoca6 >/dev/null 2>&1 && kbuildsycoca6 >/dev/null 2>&1 || true

echo "Instalado! Procure por 'Wallpaper Engine KDE Helper' no menu de aplicativos."
