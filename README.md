# WallOff — Wallpaper Engine Optimizer & Game Mode for KDE Plasma 6

🇧🇷 **[Versão em Português (README.pt-BR.md)](README.pt-BR.md)** · 🇪🇸 **[Versión en Español (README.es.md)](README.es.md)**

> **Transparency / AI Disclosure:**  
> This guide, the Bash scripts, and the **Tauri v2 (Rust + HTML/CSS/JS) desktop app** (`app/`) in this repository were built with **AI assistance** during real-world troubleshooting and testing on a **CachyOS / Arch Linux + KDE Plasma 6 (Wayland) + AMD RX 7600 (8 GB)** desktop. Everything here was tested on a real machine, the scripts are short and readable, and releases include SHA-256 checksums.  
> This is an independent community project — not affiliated with Wallpaper Engine or the `wallpaper-engine-kde-plugin` maintainers. Provided as-is under the MIT License to help others running into the same issues.

---

## What this repository covers

1. **Maintained KDE Plasma 6 plugin** ([CaptSilver/wallpaper-engine-kde-plugin](https://github.com/CaptSilver/wallpaper-engine-kde-plugin) `v1.5.4+`) with native Wallpaper Engine 2.9 support, Audio Responsive scenes, particles, customization, and Vulkan rendering.
2. **Fix for sped-up / broken animations on comma-decimal locales** (`LC_NUMERIC=C` systemd drop-in for `plasma-plasmashell.service`).
3. **One-shortcut Game Mode (`Ctrl+Shift+'`)**: instantly toggles all monitors between Wallpaper Engine and your selected static image via D-Bus (`qdbus6`) without restarting `plasmashell`, freeing **~450–700 MB of VRAM** before launching heavy games.
4. **GPU & VRAM optimization settings** for gamers (`Fps=30`, `MsaaMode=1`, `PauseMode=2`, `PauseFilterByScreen=false`).
5. **Lock screen video freezing on frame 1** (`kscreenlockerrc` fix).
6. **Launching the Windows Wallpaper Engine app via Steam/Proton** (`GE-Proton` / `icudt68.dll`).
7. **Audio visualizers rendering as a solid white rectangle** (GLSL `float` array index error under `glslang`).

---

## WallOff — Desktop App (Recommended)

This repository includes **WallOff** (formerly *Wallpaper Engine KDE Helper*, `app/`), a lightweight native Linux desktop app built with **Tauri v2 (Rust + HTML/CSS/JS)** organized into **4 clean tabs** (**Home**, **Gamer**, **Updates**, **Maintenance**) in **English, Portuguese, and Spanish**:

- **Home tab**: one-sentence status summary, live **GPU / VRAM Monitor** (AMD sysfs + NVIDIA `nvidia-smi`), 1-click **Game Mode** hero button, last measured VRAM savings, and guided onboarding if anything is missing.
- **Gamer tab**:
  - **Automatic Game Mode** (`we-kde-autogame.service`, `systemd --user`) with collapsible **Advanced** settings (configurable restore delay `0s`–`30s` and process/AppId exceptions list).
  - **Manual Game Mode** (per-monitor state preservation; locked while Auto Mode is ON), **Laptop Battery Mode**, **Global Fullscreen Pause**, and **KDE-style FPS Slider (`5–60 FPS` with magnetic snap) + `MSAA Off`**.
  - **Visual VRAM Savings Benchmark (~3s)**: takes the median of 3 readings before and after Game Mode, guarantees wallpaper restoration even on error, shows proportional before/after bars + hero MB freed (`%` of total GPU VRAM), and includes **Copy result**.
- **Updates tab**: numeric tab badge when updates are pending, `kconfig` / KDE Frameworks compatibility warning before updating the plugin, and **Update All (Safe Order)**.
- **Maintenance tab**: `LC_NUMERIC=C` fix, custom global Game Mode shortcut recorder, optional **Minimize to System Tray on Close** (OFF by default = 0 MB RAM when closed), shader cache cleanup, quick tips, collapsible Activity Log + **Auto Service Logs** + **Copy Diagnostics**, and organized **Safe Uninstall** (Steam wallpapers are never touched). See [CHANGELOG.md](CHANGELOG.md).

#### Screenshots (sample data — v1.4.1)

| Home Tab | Gamer Tab & VRAM Benchmark |
| :---: | :---: |
| ![Home Tab](docs/screenshots/app-en-home.webp) | ![Gamer Tab & VRAM Benchmark](docs/screenshots/app-en-gamer.webp) |

### Quick install (1 command)
Install the binary (with **mandatory fail-closed SHA-256 verification** against `SHA256SUMS.txt`), icon, and KDE menu shortcut in one step:
```bash
curl -fsSL https://raw.githubusercontent.com/RixusDev/wallpaper-engine-kde-linux-guide/main/scripts/install-app.sh | bash
```
Or download the **`.AppImage`** / native `we-kde-helper` binary directly from **[GitHub Releases](https://github.com/RixusDev/wallpaper-engine-kde-linux-guide/releases)** (on first launch, the app automatically installs its icon and KDE menu shortcut; AppImage self-update is supported).

> **Runtime dependencies (native binary):** On Arch / CachyOS, the native binary needs `webkit2gtk-4.1` and (optionally, for the system tray icon) `libayatana-appindicator`:
> ```bash
> sudo pacman -S --needed webkit2gtk-4.1 libayatana-appindicator
> ```
> Prefer zero system dependencies? Use the **`.AppImage`** from Releases.

> **Platform note & safe uninstall:** Tested on **CachyOS / Arch Linux** (KDE Plasma 6 / Wayland). You can uninstall optional components individually or click **Uninstall Everything (Safe)** inside the app to cleanly remove the app, menu shortcut, icon, Auto Game Mode service, Game Mode, `LC_NUMERIC=C`, shader cache, and local repo clone — your Steam wallpapers are never touched.

---

## 1. Use the maintained KDE Plasma 6 plugin

Use **[CaptSilver/wallpaper-engine-kde-plugin](https://github.com/CaptSilver/wallpaper-engine-kde-plugin)** (`v1.5.4` or newer) instead of older unmaintained forks.

- On Arch / CachyOS, make sure your system is up to date (`sudo pacman -Syu`) before installing the prebuilt `.pkg.tar.zst` package from GitHub Releases (older KDE Frameworks / `kconfig` versions may miss symbols like `KConfig::syncNow`):
  ```bash
  sudo pacman -Syu
  sudo pacman -U wallpaper-engine-kde-plugin-*.pkg.tar.zst
  ```
- Plugin ID: `com.github.captsilver.wallpaperEngineKde`.
- `v1.5.4+` includes native fixes for **Wallpaper Engine 2.9** shaders (`_rt_FullDepthBuffer`, soft-blending, `g_ParticleNearFadePlane`) and GPU device-loss recovery.

---

## 2. Fix decimal locale bug (`LC_NUMERIC=C`)

On locales that use a comma `,` as decimal separator (e.g. `pt_BR.UTF-8`, `de_DE.UTF-8`, `fr_FR.UTF-8`), `std::stof()` in the scene renderer can truncate decimal floats (e.g. `0.5` → `0`), causing sped-up or broken particle effects.

### Quick install (review the script first)
```bash
./scripts/fix-lc-numeric.sh
```

### Manual setup
Create `~/.config/systemd/user/plasma-plasmashell.service.d/lc_numeric.conf`:
```ini
[Service]
Environment=LC_NUMERIC=C
```
Then reload and restart Plasma:
```bash
systemctl --user daemon-reload
systemctl --user restart plasma-plasmashell.service
```

---

## 3. Game Mode (free VRAM with a single keyboard shortcut)

Pausing a wallpaper drops **GPU compute** to 0%, but **does not free VRAM** because scene textures remain allocated. On 8 GB GPUs, freeing ~500 MB before heavy games helps reduce VRAM pressure.

[`scripts/wallpaper-game-mode.sh`](scripts/wallpaper-game-mode.sh):
- Uses `qdbus6` to toggle all desktop containments between `com.github.captsilver.wallpaperEngineKde` and `org.kde.image` **instantly** (no `plasmashell` restart).
- **Preserves** both your chosen static wallpaper and your Wallpaper Engine scenes/settings on every monitor.
- Sends a brief desktop notification when toggled.
- Requires no root (`sudo`) privileges.

### Quick install (review the script first)
```bash
./scripts/install-game-mode.sh
```
> **Keyboard layout note (ABNT2 / US):** Pressing `Ctrl+Shift+'` on ABNT2 consumes `Shift` to produce `"`. The installer registers `Ctrl+"`, `Ctrl+Shift+"`, and `Ctrl+Shift+'` in `kglobalaccel` for reliability on Wayland. You can customize or remove the shortcut anytime in **System Settings → Keyboard → Shortcuts → Alternar Modo Jogo (Wallpaper)**.

---

## 4. Recommended settings for gamers

In **Desktop & Wallpaper Settings → Settings** for each monitor:

| Setting | Recommended value | Why |
|---|---|---|
| **FPS** | `30` | Smooth animations with low GPU load (does not change monitor refresh rate) |
| **MSAA** | `Off` (`MsaaMode=1`) | Avoids expensive 2x/4x MSAA on Vulkan scenes with negligible visual difference |
| **Pause Mode** | `Maximized` (`2`) or `Focus` (`1`) | Drops GPU usage to 0% while gaming or using maximized apps |
| **Filter By Screen** | Unchecked (`PauseFilterByScreen=false`) | Pauses **all** monitors when any window goes fullscreen/maximized |
| **Mpv Power Saving** | Enabled (`true`) | Lower overhead for video wallpapers |

> **VRAM tip:** On 1080p monitors, prefer 1080p scenes (or 1 monitor on Video + 1 on Scene) rather than two heavy 4K scenes simultaneously.

---

## 5. Lock screen video freezing on the 1st frame

In `~/.config/kscreenlockerrc` under `[Greeter][Wallpaper][com.github.captsilver.wallpaperEngineKde][General]`:
```ini
PauseMode=0
ScreenSaverPolicy=0
```

---

## 6. Launching the Windows Wallpaper Engine app via Steam/Proton

If the app closes immediately on launch with `FileNotFoundError: .../icudt68.dll` under `Proton - Experimental`:
- Go to **Wallpaper Engine Properties in Steam → Compatibility** and select **GE-Proton** (or **Proton-CachyOS**).
- If an old prefix is corrupted, back up/rename `<SteamLibrary>/steamapps/compatdata/431960` so Steam recreates a clean prefix.

---

## 7. Quick troubleshooting

- **Restart only `plasmashell`** (if VRAM overload or long sessions cause a glitch):
  ```bash
  systemctl --user restart plasma-plasmashell.service
  ```
- **Clear compiled shader cache**:
  ```bash
  rm -rf ~/.cache/wescene-renderer
  systemctl --user restart plasma-plasmashell.service
  ```
- **Blank wallpaper settings screen after upgrading to `v1.5.4+`**: check `journalctl --user -u plasma-plasmashell -n 60 --no-pager | grep -iE "wallpaper|captsilver|qml|error|symbol"`. The two most common causes are:
  1. **Stale local copy overriding `/usr/share`**: if you previously installed the plugin manually in `~/.local/share/plasma/wallpapers/com.github.captsilver.wallpaperEngineKde` (or the old `catsout` fork), remove that folder so Plasma loads the updated system package, then run `systemctl --user restart plasma-plasmashell.service`.
  2. **Outdated KDE Frameworks (`kconfig` missing symbol like `KConfig::syncNow`)**: update your system first (`sudo pacman -Syu`) before installing the prebuilt `.pkg.tar.zst`, or build `v1.5.4+` from source on your machine.
- **Audio visualizer renders as a solid white rectangle**: check `journalctl --user -u plasma-plasmashell -n 50 --no-pager | grep -iE "glslang|shader|ERROR"`. If you see `'[]' : scalar integer expression required`, a custom Workshop shader is indexing an array with a `float` (accepted by HLSL on Windows, rejected by `glslang` on Linux unless cast with `int(...)`).
- **NVIDIA GPUs (e.g. GTX 1660 SUPER 6 GB) — `VK_ERROR_DEVICE_LOST` / Plasma crashing**: certain Vulkan **Scene** wallpapers can trigger `VK_ERROR_DEVICE_LOST` (`VulkanRender.cpp`) inside `plasmashell` on NVIDIA Wayland even on plugin `v1.5.4-1` and low FPS. If this happens, switch to a static image (WallOff's **Safe Mode** banner does this in 1 click when detected), test a different Scene or use a **Video** wallpaper instead, and check `journalctl -k` for `NVRM: Xid` errors.

---

## Steam Launch Options (Alternative to Auto Game Mode)

If you prefer triggering Game Mode only for specific Steam games instead of running the background watcher, add this to any game's **Properties → Launch Options** in Steam:
```bash
~/.local/bin/wallpaper-game-mode.sh on && %command%; ~/.local/bin/wallpaper-game-mode.sh off
```

---

## Compatibility Matrix

Only verified reports are listed below. Tested a different distro or GPU (especially **NVIDIA** or **Intel**)? Click **Copy Diagnostics** in the app and open an issue so we can add your setup!

| Distro | Desktop / Session | GPU | Status | Notes |
|---|---|---|---|---|
| **CachyOS / Arch Linux** | KDE Plasma 6 (Wayland) | AMD Radeon RX 7600 (8 GB) | ✅ Verified | Full support (native plugin, Game Mode, Auto Game Mode, live VRAM) |
| **CachyOS / Arch Linux** | KDE Plasma 6 (Wayland) | NVIDIA GTX 1660 SUPER (6 GB) | ⚠️ Partial (scene-dependent) | WallOff works normally; some Vulkan Scene wallpapers (e.g. Workshop `2030461737`) can trigger `VK_ERROR_DEVICE_LOST` in `plasmashell` even on `v1.5.4-1` — test another scene or use Video wallpapers and check `journalctl -k` for `NVRM: Xid` |
| Other distros / Intel | KDE Plasma 6 | NVIDIA / Intel | 🧪 Community reports welcome | `nvidia-smi` VRAM fallback included; plugin package install uses `pacman` on Arch-based distros |

---

## Alternatives

This Helper is designed for users who want to keep using the **native KDE Plasma 6 wallpaper plugin (`CaptSilver`)** inside KDE's Desktop Settings. If you prefer a standalone wallpaper manager outside `plasmashell` (or use GNOME, Hyprland, Niri, COSMIC, or Sway), check out **[Waywallen](https://github.com/waywallen/waywallen)** + **[open-wallpaper-engine](https://github.com/waywallen/open-wallpaper-engine)**.

---

## Credits & Disclaimer

- Full credit for the KDE plugin and scene renderer goes to **[CaptSilver](https://github.com/CaptSilver/wallpaper-engine-kde-plugin)** and all upstream contributors.
- This repository contains **only** documentation, Bash helper scripts, and the open-source Tauri v2 desktop app (`app/`) — no proprietary Wallpaper Engine files or Steam Workshop assets are included.
- Licensed under the **MIT License** — see [LICENSE](LICENSE). Always inspect scripts before running them on your system.
