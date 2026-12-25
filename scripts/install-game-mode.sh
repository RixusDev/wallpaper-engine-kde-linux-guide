#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="${HOME}/.local/bin"
APP_DIR="${HOME}/.local/share/applications"

mkdir -p "$BIN_DIR" "$APP_DIR"
install -m 755 "${SCRIPT_DIR}/wallpaper-game-mode.sh" "${BIN_DIR}/wallpaper-game-mode.sh"

cat > "${APP_DIR}/wallpaper-game-mode.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Alternar Modo Jogo (Wallpaper)
Comment=Alterna os wallpapers entre Wallpaper Engine for KDE e imagem estática para liberar VRAM
Exec="${BIN_DIR}/wallpaper-game-mode.sh"
Icon=input-gaming
NoDisplay=true
Terminal=false
Categories=Utility;
EOF

if command -v kbuildsycoca6 >/dev/null 2>&1; then
    kbuildsycoca6 >/dev/null 2>&1 || true
fi

if command -v gdbus >/dev/null 2>&1; then
    ACTION="['wallpaper-game-mode.desktop', '_launch', 'Alternar Modo Jogo (Wallpaper)', 'Alternar Modo Jogo (Wallpaper)']"
    gdbus call --session --dest org.kde.kglobalaccel --object-path /kglobalaccel \
        --method org.kde.KGlobalAccel.doRegister "$ACTION" >/dev/null
    # Registra Ctrl+Shift+", Ctrl+" e Ctrl+Shift+' (compatibilidade ABNT2/US no Wayland)
    gdbus call --session --dest org.kde.kglobalaccel --object-path /kglobalaccel \
        --method org.kde.KGlobalAccel.setShortcut "$ACTION" "[100663330, 67108898, 100663335]" 6 >/dev/null
    echo "Instalado! Atalho global registrado: Ctrl+Shift+' (Ctrl+Shift+\")."
else
    echo "Script instalado em ${BIN_DIR}/wallpaper-game-mode.sh."
    echo "Configure o atalho manualmente em Configurações do Sistema -> Teclado -> Atalhos."
fi
