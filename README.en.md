# Wallpaper Engine on Linux (KDE Plasma 6) — Optimization Guide & Game Mode

[Versão em Português (README.md)](README.md)

Practical guide, fixes, and scripts to run **Wallpaper Engine** on **KDE Plasma 6 (Wayland)** with maximum compatibility, low GPU/VRAM overhead, and a **one-shortcut Game Mode** — tested on **CachyOS / Arch Linux** with an AMD Radeon RX 7600 (8 GB) and dual monitors.

---

## What this repository covers

1. **Modern KDE Plasma 6 plugin** (`CaptSilver/wallpaper-engine-kde-plugin` v1.5.4+) with native Wallpaper Engine 2.9 support, Audio Responsive scenes, particles, customization, and Vulkan rendering.
2. **Fix for sped-up / broken animations on non-English locales** (`LC_NUMERIC=C` systemd drop-in for `plasma-plasmashell.service`).
3. **One-shortcut Game Mode (`Ctrl+Shift+'`)**: instantly toggles all monitors between Wallpaper Engine and your selected static image via D-Bus (without restarting `plasmashell`), freeing **~450–700 MB of VRAM** before launching heavy games.
4. **GPU & VRAM optimization settings** for gamers (`Fps=30`, `MsaaMode=1`, `PauseMode=2`, `PauseFilterByScreen=false`).
5. **Lock screen video freezing on frame 1** (`kscreenlockerrc` fix).
6. **Launching the Windows Wallpaper Engine app via Steam/Proton** (`GE-Proton` / `icudt68.dll`).
7. **Audio visualizers rendering as a solid white rectangle** (GLSL `float` array index error under `glslang`).

---

## 1. Use the maintained KDE Plasma 6 plugin

Use **[CaptSilver/wallpaper-engine-kde-plugin](https://github.com/CaptSilver/wallpaper-engine-kde-plugin)** (`v1.5.4` or newer) instead of older unmaintained forks.

- On Arch / CachyOS, download the `.pkg.tar.zst` package from GitHub Releases and install it:
  ```bash
  sudo pacman -U wallpaper-engine-kde-plugin-*.pkg.tar.zst
  ```
- Plugin ID: `com.github.captsilver.wallpaperEngineKde`.
- `v1.5.4+` includes native fixes for **Wallpaper Engine 2.9** shaders (`_rt_FullDepthBuffer`, soft-blending, `g_ParticleNearFadePlane`) and GPU device-loss recovery.

---

## 2. Fix decimal locale bug (`LC_NUMERIC=C`)

On locales that use a comma `,` as decimal separator (e.g. `pt_BR.UTF-8`, `de_DE.UTF-8`, `fr_FR.UTF-8`), `std::stof()` in the scene renderer can truncate decimal floats (e.g. `0.5` → `0`), causing sped-up or broken particle effects.

### Quick install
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

Pausing a wallpaper drops **GPU compute** to 0%, but **does not free VRAM** because scene textures remain allocated. On 8 GB GPUs, freeing ~500 MB before heavy games helps avoid VRAM spills.

[`scripts/wallpaper-game-mode.sh`](scripts/wallpaper-game-mode.sh):
- Uses `qdbus6` to toggle all desktop containments between `com.github.captsilver.wallpaperEngineKde` and `org.kde.image` **instantly** (no `plasmashell` restart).
- **Preserves** both your chosen static wallpaper and your Wallpaper Engine scenes/settings on every monitor.
- Sends a brief desktop notification (*Modo Jogo: ATIVADO / DESATIVADO*).

### Quick install
```bash
./scripts/install-game-mode.sh
```
You can customize the shortcut anytime in **System Settings → Keyboard → Shortcuts → Alternar Modo Jogo (Wallpaper)**.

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
- **Audio visualizer renders as a solid white rectangle**: check `journalctl --user -u plasma-plasmashell -n 50 --no-pager | grep -iE "glslang|shader|ERROR"`. If you see `'[]' : scalar integer expression required`, a custom Workshop shader is indexing an array with a `float` (accepted by HLSL on Windows, rejected by `glslang` on Linux unless cast with `int(...)`).

---

## License

MIT — see [LICENSE](LICENSE).  
This repository contains only original scripts and documentation; it does not include any proprietary Wallpaper Engine or Steam Workshop assets.
