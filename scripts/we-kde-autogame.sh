#!/usr/bin/env bash
set -euo pipefail

# Lightweight background watcher for Automatic Game Mode (systemd --user service).
# Detects Steam games (excluding Wallpaper Engine AppId=431960), Gamescope, Wine/Proton
# games, or active Feral GameMode sessions, and toggles wallpaper-game-mode.sh on/off.

GM_SCRIPT="${HOME}/.local/bin/wallpaper-game-mode.sh"
POLL_SECONDS=3
IN_GAME=0

is_game_running() {
    # 1. Check Feral GameMode active clients if gamemoded is installed
    if command -v gamemoded >/dev/null 2>&1; then
        if gamemoded -s 2>/dev/null | grep -qi "is active"; then
            return 0
        fi
    fi

    # 2. Check Steam games via SteamLaunch AppId=... (explicitly ignoring 431960 = Wallpaper Engine)
    if pgrep -af 'SteamLaunch[[:space:]]+AppId=' 2>/dev/null | grep -Ev 'AppId=431960([^0-9]|$)' | grep -q .; then
        return 0
    fi

    # 3. Check Gamescope or Wine/Proton game runners (Heroic, Lutris, Bottles, etc.)
    if pgrep -x gamescope >/dev/null 2>&1; then
        return 0
    fi
    if pgrep -f '(wine64-preloader|wine-preloader)' 2>/dev/null | grep -q .; then
        return 0
    fi

    return 1
}

cleanup() {
    if [ "$IN_GAME" -eq 1 ] && [ -x "$GM_SCRIPT" ]; then
        "$GM_SCRIPT" off >/dev/null 2>&1 || true
    fi
    exit 0
}
trap cleanup SIGTERM SIGINT

while true; do
    if [ -x "$GM_SCRIPT" ]; then
        if is_game_running; then
            if [ "$IN_GAME" -eq 0 ]; then
                if "$GM_SCRIPT" on >/dev/null 2>&1; then
                    IN_GAME=1
                fi
            fi
        else
            if [ "$IN_GAME" -eq 1 ]; then
                if "$GM_SCRIPT" off >/dev/null 2>&1; then
                    IN_GAME=0
                fi
            fi
        fi
    fi
    sleep "$POLL_SECONDS"
done
