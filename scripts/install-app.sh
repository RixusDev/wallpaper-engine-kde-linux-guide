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
    if ! command -v sha256sum >/dev/null 2>&1; then
        echo "Erro: sha256sum não encontrado. Instalação abortada por segurança." >&2
        exit 1
    fi

    TMP_BIN="${BIN_DIR}/we-kde-helper.new"
    TMP_SUMS=$(mktemp)
    trap 'rm -f "$TMP_BIN" "$TMP_SUMS"' EXIT

    curl -fL -o "$TMP_BIN" "$DL_URL"

    SUMS_URL="https://github.com/RixusDev/wallpaper-engine-kde-linux-guide/releases/download/${TAG}/SHA256SUMS.txt"
    if ! curl -fsSL -o "$TMP_SUMS" "$SUMS_URL"; then
        echo "Erro: não foi possível baixar SHA256SUMS.txt da release ${TAG}. Instalação abortada por segurança." >&2
        exit 1
    fi

    EXPECTED=$(grep -E '[[:space:]]we-kde-helper$' "$TMP_SUMS" | awk '{print $1}' | head -n 1 || true)
    if [ -z "$EXPECTED" ]; then
        echo "Erro: checksum para 'we-kde-helper' não encontrado em SHA256SUMS.txt. Instalação abortada." >&2
        exit 1
    fi

    ACTUAL=$(sha256sum "$TMP_BIN" | awk '{print $1}')
    if [ "${EXPECTED,,}" != "${ACTUAL,,}" ]; then
        echo "Erro: falha na verificação SHA-256 do binário (esperado ${EXPECTED}, obtido ${ACTUAL}). Instalação abortada." >&2
        exit 1
    fi
    echo "Checksum SHA-256 verificado com sucesso (${ACTUAL:0:12}...)."

    chmod +x "$TMP_BIN"
    mv "$TMP_BIN" "${BIN_DIR}/we-kde-helper"
    rm -f "$TMP_SUMS"
    trap - EXIT
elif [ -n "${BASH_SOURCE[0]:-}" ] && [ -f "$(dirname "${BASH_SOURCE[0]}")/../app/src-tauri/Cargo.toml" ]; then
    SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
    echo "Release pré-compilada não encontrada; compilando a partir do código-fonte com cargo..."
    cargo build --release --locked --manifest-path "${SCRIPT_DIR}/../app/src-tauri/Cargo.toml"
    install -m 755 "${SCRIPT_DIR}/../app/src-tauri/target/release/we-kde-helper" "${BIN_DIR}/we-kde-helper"
else
    echo "Erro: não foi possível encontrar o binário na última Release do GitHub." >&2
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
Exec="${BIN_DIR}/we-kde-helper"
Icon=${ICON_DIR}/we-kde-helper.png
Terminal=false
Categories=Utility;Settings;System;
Keywords=wallpaper;kde;plasma;vram;game mode;
StartupWMClass=we-kde-helper
EOF

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" || true
command -v kbuildsycoca6 >/dev/null 2>&1 && kbuildsycoca6 --noincremental >/dev/null 2>&1 || true

# Verifica biblioteca opcional do ícone da bandeja (System Tray)
if command -v ldconfig >/dev/null 2>&1; then
    if ! ldconfig -p 2>/dev/null | grep -Eq 'lib(ayatana-)?appindicator3\.so'; then
        echo ""
        echo "Aviso: biblioteca 'libayatana-appindicator' não encontrada."
        echo "O aplicativo funciona normalmente sem ela, mas para exibir o ícone na bandeja instale:"
        echo "  Arch / CachyOS: sudo pacman -S libayatana-appindicator"
        echo "  Debian / Ubuntu: sudo apt install libayatana-appindicator3-1"
        echo "  (Ou use o .AppImage das Releases, que já embute as bibliotecas.)"
    fi
fi

echo "Instalado! Procure por 'Wallpaper Engine KDE Helper' no menu de aplicativos."
