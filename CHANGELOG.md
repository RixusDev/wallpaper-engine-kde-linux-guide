# Changelog

All notable changes to **WallOff** (formerly *Wallpaper Engine KDE Helper*) and the accompanying scripts are documented here.

## [1.4.3] - 2026-12-25

### Added
- **App update restart notice & 1-click Restart Now**: after updating WallOff via **Update App** or **Update All**, displays a confirmation dialog and a persistent top banner reminding the user to restart the app to load the new version, with a 1-click **Restart Now** button that launches the updated binary (native or `.AppImage`) and exits the old instance cleanly.
- **Safe System Cache & Temp Cleanup (Maintenance + Gamer tab)**:
  - **Maintenance tab**: added 3 safe cleanup buttons (**Clear Cache**, **Clear Temp Files**, and **Clear Cache + Temp**) that clean only safe regenerable caches (`wescene-renderer`, `qmlcache`, `thumbnails`, Mesa/NVIDIA shader caches) and stale user-owned non-runtime files in `/tmp` (strictly skipping hidden files, sockets, Wayland/X11/audio/session files, and never touching wallpapers or personal data), reporting exact MB freed inline.
  - **Gamer tab**: added **Clear Gamer Cache/Temp** to clear `wescene-renderer` shader cache, WallOff temp files, and saved VRAM benchmark history/measurements without touching active Game Mode state or preferences.

### Changed
- **Standalone `app/ui/i18n.json` + eval-free CI**: extracted all PT/EN/ES translations out of `app/ui/app.js` into `app/ui/i18n.json` and replaced `eval(...)` in `.github/workflows/ci.yml` with pure `JSON.parse()` plus automated validation of all `data-i18n` references in `index.html`.

## [1.4.2] - 2026-12-25

### Added
- **Automatic `VK_ERROR_DEVICE_LOST` crash detector & 1-click Safe Mode**: checks `plasma-plasmashell` logs for the current boot; if a Vulkan device-loss crash is detected while Wallpaper Engine is active, displays an emergency banner on the **Home** tab with a 1-click **Safe Mode (Static Image)** button and includes the status in **Copy Diagnostics**.
- **Hardware-aware risk banner & confirmation dialog**: detects GPU VRAM total and active monitor count (`monitor_count`). If the currently applied KDE wallpaper settings exceed what is recommended for the hardware, displays a live risk warning with a 1-click **Apply Recommended** button and a **View details** comparison table (`Your PC` vs `Recommended`), plus a confirmation dialog before applying heavy FPS/MSAA presets. High-VRAM GPUs (`≥ 12 GB`) and safe presets apply immediately with no prompt.
- **Clear VRAM Benchmark lock notice**: displays the exact reason whenever **Run VRAM Test** is disabled (e.g. instructing users to temporarily disable Auto Game Mode).
- **Quick emergency "Clear & Restart" button on Home + highlighted Maintenance button**: added a compact amber **Clear & Restart** button right in the **Home** status bar for quick recovery (clears `~/.cache/wescene-renderer` and restarts `plasmashell`), and highlighted the matching button in **Maintenance**.

### Changed
- **Accurate NVIDIA GTX 1660 SUPER notes**: updated the Compatibility Matrix and Troubleshooting sections in `README.md`, `README.pt-BR.md`, and `README.es.md` to reflect that certain Vulkan Scene wallpapers can trigger `VK_ERROR_DEVICE_LOST` even on plugin `v1.5.4-1`, recommending testing another scene / Video wallpaper and checking `journalctl -k` for `NVRM: Xid`.

## [1.4.1] - 2026-12-25

### Changed
- **Rebranded to WallOff**: updated app title, window title, KDE menu `.desktop` entry (auto-migrates existing shortcuts on launch), System Tray tooltip, Diagnostics header, VRAM Benchmark copy output, installer messages, and all 3 READMEs (`EN`, `PT-BR`, `ES`).
- **Seamless backward compatibility**: kept the native binary filename (`we-kde-helper`) and GitHub repository path unchanged so existing `v1.4.0` users can upgrade smoothly via the built-in updater.

## [1.4.0] - 2026-12-25

> Consolidates all post-`v1.3.1` improvements into a single release (no intermediate public releases between `v1.3.1` and `v1.4.0`).  
> *Special thanks to a community tester on Arch/KDE for helping uncover and verify the empty Plasma activity edge case and the optional `libayatana-appindicator` runtime requirement.*

### Added
- **KDE-style FPS Slider (5–60 FPS) with magnetic snap**: smoothly adjust wallpaper FPS with light snapping on common presets (`10, 15, 24, 25, 30, 60`) and live readout alongside **MSAA Off**, synced reliably to KDE Wallpaper Settings via both `qdbus6` and `kwriteconfig6`.
- **MB + GB VRAM Display**: keeps **MB** as the primary metric (for easy comparison with `nvtop` and other tools) while showing **GB** in parentheses across the live GPU monitor and the Visual VRAM Savings Benchmark (e.g. `457 MB freed (0.45 GB)`).
- **Empty-activity regression test**: added unit test covering `parse_game_mode_probe` and the `desktopsForActivity` / `activities()` Plasma fallback.

### Fixed
- **Empty current Plasma activity fallback**: `wallpaper-game-mode.sh`, `status.rs`, and `actions.rs` now fall back to `desktopsForActivity('')` and `activities()` whenever `desktops()` returns empty, fixing false `plasmashell não respondeu via qdbus6` errors and stuck `Game Mode: ON` states.
- **No more switch flicker on Plasma restarts**: `is_game_mode_active()` now returns an indeterminate state while `plasmashell` is restarting and background polling pauses during active actions, preventing manual Game Mode switches from briefly flashing ON when toggling Global Pause or applying FPS/MSAA.

## [1.3.1] - 2026-12-25

### Fixed
- **Graceful System Tray fallback**: the app now starts cleanly even if `libayatana-appindicator` / `libappindicator3` is not installed on the system (disabling only the tray icon instead of failing to launch).
- **Installer dependency check**: `scripts/install-app.sh` now detects missing `libayatana-appindicator` and prints the exact install command for Arch/CachyOS and Debian/Ubuntu.
- **Documented native binary runtime dependencies**: added `webkit2gtk-4.1` and `libayatana-appindicator` notes to `README.md`, `README.pt-BR.md`, and `README.es.md`.

## [1.3.0] - 2026-12-25

### Added
- **Unified Gamer Section**: replaces the old Controls panel with a single dedicated **Gamer Section** (no duplicate switches), housing Auto Game Mode, Manual Game Mode, Global Fullscreen Pause, and the new FPS/MSAA Optimization Preset.
- **Gamer Optimization Preset (FPS & MSAA)**: configure wallpaper FPS (`15` / `30` / `60`) and toggle **MSAA Off** directly from the app in 1 click.
- **Auto Game Mode Exceptions & Restore Delay**: configure ignored process names / Steam AppIds (`~/.config/we-kde-helper/autogame-ignore.txt`) and a configurable restore delay (`0s`–`30s`, default `5s`) so game launchers that briefly close before starting the game do not flicker wallpapers.
- **Stale Game Mode Recovery**: detects if `game-mode-state.txt` was left active after a crash or forced reboot with no game running, and offers a 1-click **Restore Wallpapers** banner.
- **VRAM Savings Benchmark (~3s)**: controlled 1-click test in the Gamer section that takes the median of 3 VRAM readings before and after Game Mode, guarantees wallpaper restoration via RAII guard even on error, and displays exact MB saved plus percentage of total GPU VRAM.
- **Last Measured VRAM Saved**: `scripts/wallpaper-game-mode.sh` measures VRAM freed after enabling Game Mode (ignoring invalid/negative deltas) and displays it in the Gamer section.
- **Spanish UI (`es`) + i18n Key-Parity Check**: full neutral Spanish translation alongside PT-BR and EN, with automatic locale detection and a CI check enforcing identical keys across all 3 languages.
- **System Tray Icon & Optional Minimize-to-Tray**: native KDE Plasma 6 system tray icon (Show, Toggle Game Mode, Quit) with an opt-in **Minimize to Tray on Close** toggle (OFF by default so closing exits completely with 0 MB RAM).
- **Laptop Battery Mode**: pauses animated wallpapers automatically when running on battery (`/sys/class/power_supply/BAT*/status == Discharging`) and restores them when plugged back in.
- **KDE Plugin Compatibility Check**: checks for pending `kconfig` / KDE Frameworks updates via `pacman -Qu kconfig` before installing a new `.pkg.tar.zst` to prevent blank settings screens.
- **Auto Game Mode Service Logs**: 1-click **Auto Service Logs** button in the Activity Log header displaying recent `journalctl --user -u we-kde-autogame.service` entries.
- **Recommendations & Tips + Reorganized Uninstall**: added a quick-guide Tips section and split Uninstall into **Optional items**, **Core system plugin**, and **Complete safe removal**.
- **Documentation upgrades**: added **Alternatives** note (Waywallen + open-wallpaper-engine), **Steam Launch Options** tip, and a **Compatibility Matrix** to both READMEs.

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
