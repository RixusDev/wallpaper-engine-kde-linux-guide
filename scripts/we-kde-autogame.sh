#!/usr/bin/env bash
set -euo pipefail

# Lightweight background watcher for Automatic Game Mode & Battery Mode (systemd --user).
# Supports:
# - User exceptions (~/.config/we-kde-helper/autogame-ignore.txt)
# - Configurable restore delay (~/.config/we-kde-helper/autogame-delay.txt, default 5s)
# - Laptop battery mode (~/.config/we-kde-helper/battery-mode.txt, "1" = enabled)
# Logs concise trigger reasons to stdout (visible via journalctl --user -u we-kde-autogame.service).

GM_SCRIPT="${HOME}/.local/bin/wallpaper-game-mode.sh"
CFG_DIR="${XDG_CONFIG_HOME:-${HOME}/.config}/we-kde-helper"
IGNORE_FILE="${CFG_DIR}/autogame-ignore.txt"
DELAY_FILE="${CFG_DIR}/autogame-delay.txt"
BATTERY_FILE="${CFG_DIR}/battery-mode.txt"
POLL_SECONDS=3
PAUSED_BY_WATCHER=0
NO_TRIGGER_ELAPSED=0
LAST_REASON=""

log_msg() {
    echo "[autogame] $*"
}

read_restore_delay() {
    local val=5
    if [ -r "$DELAY_FILE" ]; then
        local raw
        raw=$(tr -d '[:space:]' < "$DELAY_FILE" 2>/dev/null || true)
        if [[ "$raw" =~ ^[0-9]+$ ]]; then
            if [ "$raw" -gt 120 ]; then
                val=120
            else
                val="$raw"
            fi
        fi
    fi
    echo "$val"
}

is_battery_mode_enabled() {
    if [ -r "$BATTERY_FILE" ]; then
        local raw
        raw=$(tr -d '[:space:]' < "$BATTERY_FILE" 2>/dev/null || true)
        [ "$raw" = "1" ] && return 0
    fi
    return 1
}

is_on_battery() {
    local f status
    for f in /sys/class/power_supply/BAT*/status; do
        if [ -r "$f" ]; then
            status=$(tr -d '[:space:]' < "$f" 2>/dev/null || true)
            if [ "$status" = "Discharging" ]; then
                return 0
            fi
        fi
    done
    return 1
}

matches_ignore_list() {
    local line="$1"
    [ -r "$IGNORE_FILE" ] || return 1
    local entry
    while IFS= read -r entry; do
        entry="${entry%%#*}"
        entry=$(printf '%s' "$entry" | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')
        [ -z "$entry" ] && continue
        if [[ "$entry" =~ ^[0-9]+$ ]]; then
            if printf '%s\n' "$line" | grep -Eq "AppId=${entry}([^0-9]|$)"; then
                return 0
            fi
        else
            if printf '%s\n' "$line" | grep -Fqi -- "$entry"; then
                return 0
            fi
        fi
    done < "$IGNORE_FILE"
    return 1
}

find_non_ignored_match() {
    local lines="$1"
    local line
    while IFS= read -r line; do
        [ -z "$line" ] && continue
        if ! matches_ignore_list "$line"; then
            printf '%s' "$line" | cut -c1-120
            return 0
        fi
    done <<< "$lines"
    return 1
}

detect_trigger_reason() {
    local matches found

    # 1. Laptop Battery Mode
    if is_battery_mode_enabled && is_on_battery; then
        echo "battery discharging"
        return 0
    fi

    # 2. Feral GameMode active clients
    if command -v gamemoded >/dev/null 2>&1; then
        if gamemoded -s 2>/dev/null | grep -qi "is active"; then
            echo "Feral GameMode active"
            return 0
        fi
    fi

    # 3. Steam games via SteamLaunch AppId=... (always ignoring 431960 = Wallpaper Engine)
    matches=$(pgrep -af 'SteamLaunch[[:space:]]+AppId=' 2>/dev/null | grep -Ev 'AppId=431960([^0-9]|$)' || true)
    if [ -n "$matches" ]; then
        found=$(find_non_ignored_match "$matches" || true)
        if [ -n "$found" ]; then
            echo "Steam game: ${found}"
            return 0
        fi
    fi

    # 4. Gamescope or Wine/Proton runners
    matches=$(pgrep -af '(^|/)gamescope([[:space:]]|$)' 2>/dev/null || true)
    if [ -n "$matches" ]; then
        found=$(find_non_ignored_match "$matches" || true)
        if [ -n "$found" ]; then
            echo "Gamescope: ${found}"
            return 0
        fi
    fi

    matches=$(pgrep -af '(wine64-preloader|wine-preloader)' 2>/dev/null || true)
    if [ -n "$matches" ]; then
        found=$(find_non_ignored_match "$matches" || true)
        if [ -n "$found" ]; then
            echo "Wine/Proton: ${found}"
            return 0
        fi
    fi

    return 1
}

cleanup() {
    if [ "$PAUSED_BY_WATCHER" -eq 1 ] && [ -x "$GM_SCRIPT" ]; then
        log_msg "Service stopping -> restoring wallpapers"
        "$GM_SCRIPT" off >/dev/null 2>&1 || true
    fi
    exit 0
}
trap cleanup SIGTERM SIGINT

log_msg "Watcher started (poll=${POLL_SECONDS}s)"

while true; do
    if [ -x "$GM_SCRIPT" ]; then
        REASON=$(detect_trigger_reason || true)
        if [ -n "$REASON" ]; then
            NO_TRIGGER_ELAPSED=0
            if [ "$PAUSED_BY_WATCHER" -eq 0 ]; then
                log_msg "Trigger detected (${REASON}) -> enabling Game Mode"
                if "$GM_SCRIPT" on >/dev/null 2>&1; then
                    PAUSED_BY_WATCHER=1
                    LAST_REASON="$REASON"
                else
                    log_msg "Failed to enable Game Mode via wallpaper-game-mode.sh"
                fi
            elif [ "$REASON" != "$LAST_REASON" ]; then
                LAST_REASON="$REASON"
            fi
        else
            if [ "$PAUSED_BY_WATCHER" -eq 1 ]; then
                RESTORE_DELAY=$(read_restore_delay)
                if [ "$NO_TRIGGER_ELAPSED" -ge "$RESTORE_DELAY" ]; then
                    log_msg "No game/battery trigger for ${RESTORE_DELAY}s -> restoring wallpapers"
                    if "$GM_SCRIPT" off >/dev/null 2>&1; then
                        PAUSED_BY_WATCHER=0
                        NO_TRIGGER_ELAPSED=0
                        LAST_REASON=""
                    fi
                else
                    NO_TRIGGER_ELAPSED=$((NO_TRIGGER_ELAPSED + POLL_SECONDS))
                fi
            fi
        fi
    fi
    sleep "$POLL_SECONDS"
done
