# Changelog

All notable changes to **Wallpaper Engine KDE Helper** and the accompanying scripts are documented here.

## [1.2.0] - 2026-12-25

### Added
- **Redesigned UI layout**: custom gear+play app icon, top 3 status cards (App Version, KDE Plugin, Local Repo), dedicated live GPU/VRAM monitor bar (with AMD sysfs + NVIDIA `nvidia-smi` fallback), and 4 separated sections: **Updates**, **Controls (ON/OFF Toggle Switches)**, **Optional Features & Maintenance**, and **Uninstall**.
- **Global Fullscreen Pause toggle (Multi-monitor)**: toggle `PauseFilterByScreen` (`PauseMode=2`) directly from the app with automatic `systemctl --user reset-failed` before `plasmashell` restart to prevent systemd `start-limit-hit` black screens.
- **Custom Game Mode shortcut picker**: record any custom key combination (or restore the default `Ctrl+Shift+'` ABNT2/US binding) directly from the app via `org.kde.KGlobalAccel`.
- **Automatic Game Mode (`we-kde-autogame.service`)**: lightweight `systemd --user` background watcher that detects Steam/Proton (excluding Wallpaper Engine `AppId=431960`), Gamescope, Wine/Lutris/Heroic, and Feral GameMode sessions to automatically toggle Game Mode ON when a game starts and OFF when it exits, locking manual Game Mode while active.
- **Per-monitor Game Mode state**: `scripts/wallpaper-game-mode.sh` now supports explicit `on`/`off`/`toggle` modes, saves each monitor's exact wallpaper plugin before switching to static images and restores each screen individually, while validating `qdbus6` responses before notifying.
- **Update All (Safe Order)**: automatically appears when 2+ updates are pending (Repository → KDE Plugin → App).
- **Copy Diagnostics button**: copies a sanitized Markdown system report (no username or personal paths) to the clipboard for bug reports.
- **Automatic language detection & persistence**: initializes from `localStorage` or `navigator.language` (`pt` / `en`), displays the active language alongside a clearly labeled `TROCAR / SWITCH` button, and translates all backend action/error messages.
- **CI workflow, unit tests, and issue templates**: added `.github/workflows/ci.yml` (`shellcheck`, `cargo test`, `cargo clippy`, version sync check), `CHANGELOG.md`, and structured GitHub issue forms.

### Security & Reliability
- **Fail-closed SHA-256 verification**: both `scripts/install-app.sh` and `update_app()` now strictly abort and delete temporary files if `SHA256SUMS.txt` cannot be downloaded, the asset entry is missing, or the checksum mismatches.
- **AppImage self-update**: `update_app()` detects `APPIMAGE` and updates the running `.AppImage` file directly instead of only writing to `~/.local/bin/we-kde-helper`.
- **Safe repository updates**: `update_repository()` uses `git pull --ff-only` and refuses to overwrite uncommitted local changes.
- **Async Tauri commands**: all backend commands now run via `tauri::async_runtime::spawn_blocking` so network checks never freeze the UI.
- **Plugin detection in `~/.local`**: detects `wallpaper-engine-kde-plugin` installed in `~/.local/share/plasma/wallpapers` in addition to system/pacman packages.
- **Quoted `.desktop` `Exec=`**: quotes executable paths and repairs stale `.desktop` entries automatically.

## [1.1.1] - 2026-12-24
- Eliminated GitHub API rate-limit (HTTP 403) errors by switching update checks to `git ls-remote` and `/releases/latest` redirects.
- Added `SHA256SUMS.txt` generation to the release workflow and pinned workflow tool versions.
- Committed `Cargo.lock` for reproducible builds.

## [1.1.0] - 2026-12-24
- Added smart download/update/installed button states, safe individual & full uninstall, automatic 15-minute update checks, and one-line installer (`scripts/install-app.sh`).

## [1.0.0] - 2026-12-24
- Initial release of the native Tauri v2 desktop app (`we-kde-helper`), KDE Plasma 6 guide, `LC_NUMERIC=C` fix, and Game Mode toggle script.
