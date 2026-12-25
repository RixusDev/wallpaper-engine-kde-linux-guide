#!/usr/bin/env bash
set -euo pipefail

MODE="${1:-toggle}"
WE_PLUGIN="com.github.captsilver.wallpaperEngineKde"
IMG_PLUGIN="org.kde.image"
STATE_DIR="${XDG_STATE_HOME:-${HOME}/.local/state}/we-kde-helper"
STATE_FILE="${STATE_DIR}/game-mode-state.txt"
VRAM_FILE="${STATE_DIR}/last-vram-saved.txt"

if ! command -v qdbus6 >/dev/null 2>&1; then
    echo "Erro: qdbus6 não encontrado." >&2
    exit 1
fi

read_vram_mb() {
    local f val
    for f in /sys/class/drm/card*/device/mem_info_vram_used; do
        if [ -r "$f" ]; then
            val=$(cat "$f" 2>/dev/null || true)
            if [[ "$val" =~ ^[0-9]+$ ]]; then
                echo $((val / 1024 / 1024))
                return 0
            fi
        fi
    done
    if command -v nvidia-smi >/dev/null 2>&1; then
        val=$(nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits 2>/dev/null | head -n 1 | tr -d '[:space:]' || true)
        if [[ "$val" =~ ^[0-9]+$ ]]; then
            echo "$val"
            return 0
        fi
    fi
    return 1
}

# Lê os plugins atuais de cada desktop (id=plugin) com fallback para todas as atividades do Plasma
DESKTOP_PLUGINS=$(qdbus6 org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript "
function getAllDesktops() {
    var l = desktops();
    if (l && l.length > 0) return l;
    var out = [];
    if (typeof desktopsForActivity === 'function') {
        var d0 = desktopsForActivity('');
        if (d0 && d0.length > 0) return d0;
        if (typeof activities === 'function') {
            var acts = activities();
            for (var a = 0; a < acts.length; a++) {
                var dl = desktopsForActivity(acts[a]);
                if (dl) { for (var j = 0; j < dl.length; j++) out.push(dl[j]); }
            }
        }
    }
    return out;
}
var list = getAllDesktops();
if (!list || list.length === 0) {
    print('EMPTY');
} else {
    for (var i = 0; i < list.length; i++) {
        print(list[i].id + '=' + list[i].wallpaperPlugin);
    }
}
" 2>/dev/null | sed '/^[[:space:]]*$/d' || true)

if [ -z "$DESKTOP_PLUGINS" ] || [ "$DESKTOP_PLUGINS" = "EMPTY" ]; then
    echo "Erro: plasmashell não respondeu via qdbus6. Nenhuma alteração foi feita." >&2
    if command -v notify-send >/dev/null 2>&1; then
        notify-send -a "Modo Jogo" -i "dialog-error" -t 3000 "Modo Jogo: Erro" "plasmashell não respondeu via qdbus6." || true
    fi
    exit 1
fi

HAS_WE=0
if printf '%s\n' "$DESKTOP_PLUGINS" | grep -q "=${WE_PLUGIN}\$"; then
    HAS_WE=1
fi

case "$MODE" in
    on)
        if [ "$HAS_WE" -eq 0 ]; then
            exit 0
        fi
        ACTION="enable"
        ;;
    off)
        if [ "$HAS_WE" -eq 1 ]; then
            exit 0
        fi
        ACTION="disable"
        ;;
    toggle)
        if [ "$HAS_WE" -eq 1 ]; then
            ACTION="enable"
        else
            ACTION="disable"
        fi
        ;;
    *)
        echo "Uso: $0 [toggle|on|off]" >&2
        exit 1
        ;;
esac

if [ "$ACTION" = "enable" ]; then
    VRAM_BEFORE=$(read_vram_mb || true)
    mkdir -p "$STATE_DIR"
    printf '%s\n' "$DESKTOP_PLUGINS" > "$STATE_FILE"

    if ! qdbus6 org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript "
function getAllDesktops() {
    var l = desktops();
    if (l && l.length > 0) return l;
    var out = [];
    if (typeof desktopsForActivity === 'function') {
        var d0 = desktopsForActivity('');
        if (d0 && d0.length > 0) return d0;
        if (typeof activities === 'function') {
            var acts = activities();
            for (var a = 0; a < acts.length; a++) {
                var dl = desktopsForActivity(acts[a]);
                if (dl) { for (var j = 0; j < dl.length; j++) out.push(dl[j]); }
            }
        }
    }
    return out;
}
var list = getAllDesktops();
for (var i = 0; i < list.length; i++) {
    if (list[i].wallpaperPlugin === '${WE_PLUGIN}') {
        list[i].wallpaperPlugin = '${IMG_PLUGIN}';
    }
}
print('OK');
" 2>/dev/null | grep -q 'OK'; then
        echo "Erro: falha ao ativar Modo Jogo via qdbus6." >&2
        exit 1
    fi

    # Mede VRAM liberada em segundo plano (~1.5s depois) sem atrasar a resposta do atalho
    if [[ "$VRAM_BEFORE" =~ ^[0-9]+$ ]]; then
        (
            sleep 1.5
            VRAM_AFTER=$(read_vram_mb || true)
            if [[ "$VRAM_AFTER" =~ ^[0-9]+$ ]] && [ "$VRAM_BEFORE" -gt "$VRAM_AFTER" ]; then
                SAVED=$((VRAM_BEFORE - VRAM_AFTER))
                if [ "$SAVED" -ge 10 ]; then
                    printf '%s|%s\n' "$SAVED" "$(date '+%Y-%m-%d %H:%M')" > "$VRAM_FILE"
                fi
            fi
        ) >/dev/null 2>&1 &
    fi

    TITLE="Modo Jogo: ATIVADO"
    BODY="Wallpapers alterados para imagem estática (VRAM liberada)."
    ICON="input-gaming"
else
    RESTORE_MAP=""
    if [ -f "$STATE_FILE" ]; then
        while IFS='=' read -r d_id d_plugin; do
            [ -z "$d_id" ] && continue
            [ -z "$d_plugin" ] && continue
            if [[ "$d_id" =~ ^[0-9]+$ ]] && [[ "$d_plugin" =~ ^[a-zA-Z0-9._-]+$ ]]; then
                RESTORE_MAP="${RESTORE_MAP}saved[${d_id}] = '${d_plugin}';"
            fi
        done < "$STATE_FILE"
    fi

    if ! qdbus6 org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript "
function getAllDesktops() {
    var l = desktops();
    if (l && l.length > 0) return l;
    var out = [];
    if (typeof desktopsForActivity === 'function') {
        var d0 = desktopsForActivity('');
        if (d0 && d0.length > 0) return d0;
        if (typeof activities === 'function') {
            var acts = activities();
            for (var a = 0; a < acts.length; a++) {
                var dl = desktopsForActivity(acts[a]);
                if (dl) { for (var j = 0; j < dl.length; j++) out.push(dl[j]); }
            }
        }
    }
    return out;
}
var saved = {};
${RESTORE_MAP}
var hasSaved = Object.keys(saved).length > 0;
var list = getAllDesktops();
for (var i = 0; i < list.length; i++) {
    var target = hasSaved ? saved[list[i].id] : '${WE_PLUGIN}';
    if (target) {
        list[i].wallpaperPlugin = target;
    }
}
print('OK');
" 2>/dev/null | grep -q 'OK'; then
        echo "Erro: falha ao restaurar Wallpaper Engine via qdbus6." >&2
        exit 1
    fi

    rm -f "$STATE_FILE"
    TITLE="Modo Jogo: DESATIVADO"
    BODY="Wallpapers originais restaurados por monitor."
    ICON="preferences-desktop-wallpaper"
fi

if command -v notify-send >/dev/null 2>&1; then
    notify-send -a "Modo Jogo" -i "$ICON" -t 2500 "$TITLE" "$BODY" || true
fi
