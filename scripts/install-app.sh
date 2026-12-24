#!/usr/bin/env bash
set -euo pipefail

BIN_DIR="${HOME}/.local/bin"
ICON_DIR="${HOME}/.local/share/icons/hicolor/256x256/apps"
PIX_DIR="${HOME}/.local/share/pixmaps"
APP_DIR="${HOME}/.local/share/applications"
LATEST_URL="https://github.com/RixusDev/wallpaper-engine-kde-linux-guide/releases/latest"
ICON_URL="https://raw.githubusercontent.com/RixusDev/wallpaper-engine-kde-linux-guide/main/app/src-tauri/icons/icon.png"

mkdir -p "$BIN_DIR" "$ICON_DIR" "$PIX_DIR" "$APP_DIR"

echo "Baixando última versão do Wallpaper Engine KDE Helper..."
EFFECTIVE_URL=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "$LATEST_URL" 2>/dev/null || true)
TAG="${EFFECTIVE_URL##*/releases/tag/}"
DL_URL=""
if [ -n "$TAG" ] && [ "$TAG" != "$EFFECTIVE_URL" ]; then
    DL_URL="https://github.com/RixusDev/wallpaper-engine-kde-linux-guide/releases/download/${TAG}/we-kde-helper"
fi

if [ -n "$DL_URL" ]; then
    curl -fL -o "${BIN_DIR}/we-kde-helper.new" "$DL_URL"
    chmod +x "${BIN_DIR}/we-kde-helper.new"
    mv "${BIN_DIR}/we-kde-helper.new" "${BIN_DIR}/we-kde-helper"
elif [ -n "${BASH_SOURCE[0]:-}" ] && [ -f "$(dirname "${BASH_SOURCE[0]}")/../app/src-tauri/Cargo.toml" ]; then
    SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
    echo "Release pré-compilada não encontrada; compilando a partir do código-fonte com cargo..."
    cargo build --release --manifest-path "${SCRIPT_DIR}/../app/src-tauri/Cargo.toml"
    install -m 755 "${SCRIPT_DIR}/../app/src-tauri/target/release/we-kde-helper" "${BIN_DIR}/we-kde-helper"
else
    echo "Erro: não foi possível encontrar o binário na última Release do GitHub."
    exit 1
fi

# Instala o ícone (local se clonado, ou baixa direto do GitHub se rodado via curl | bash)
if [ -n "${BASH_SOURCE[0]:-}" ] && [ -f "$(dirname "${BASH_SOURCE[0]}")/../app/src-tauri/icons/icon.png" ]; then
    SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
    cp "${SCRIPT_DIR}/../app/src-tauri/icons/icon.png" "${ICON_DIR}/we-kde-helper.png"
else
    curl -fsSL -o "${ICON_DIR}/we-kde-helper.png" "$ICON_URL" || true
fi

if [ -f "${ICON_DIR}/we-kde-helper.png" ]; then
    cp "${ICON_DIR}/we-kde-helper.png" "${PIX_DIR}/we-kde-helper.png"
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
command -v kbuildsycoca6 >/dev/null 2>&1 && kbuildsycoca6 --noincremental >/dev/null 2>&1 || true

echo "Instalado! Procure por 'Wallpaper Engine KDE Helper' no menu de aplicativos."
