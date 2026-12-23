#!/usr/bin/env bash
set -euo pipefail

WE_PLUGIN="com.github.captsilver.wallpaperEngineKde"
IMG_PLUGIN="org.kde.image"

# Detecta se algum monitor está usando Wallpaper Engine atualmente
CURRENT_STATE=$(qdbus6 org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript "
var list = desktops();
var usingWe = false;
for (var i = 0; i < list.length; i++) {
    if (list[i].wallpaperPlugin === '${WE_PLUGIN}') {
        usingWe = true;
        break;
    }
}
print(usingWe ? 'we' : 'img');
" 2>/dev/null | tr -d '[:space:]')

if [ "$CURRENT_STATE" = "we" ]; then
    TARGET="$IMG_PLUGIN"
    TITLE="Modo Jogo: ATIVADO"
    BODY="Wallpapers alterados para imagem estática (VRAM liberada)."
    ICON="input-gaming"
else
    TARGET="$WE_PLUGIN"
    TITLE="Modo Jogo: DESATIVADO"
    BODY="Wallpaper Engine for KDE restaurado."
    ICON="preferences-desktop-wallpaper"
fi

qdbus6 org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript "
var list = desktops();
for (var i = 0; i < list.length; i++) {
    list[i].wallpaperPlugin = '${TARGET}';
}
" >/dev/null

if command -v notify-send >/dev/null 2>&1; then
    notify-send -a "Modo Jogo" -i "$ICON" -t 2500 "$TITLE" "$BODY" || true
fi
