use serde::Serialize;
use std::env;
use std::path::PathBuf;
use std::process::Command;

pub const REPO_OWNER: &str = "RixusDev";
pub const REPO_NAME: &str = "wallpaper-engine-kde-linux-guide";
pub const REPO_URL: &str = "https://github.com/RixusDev/wallpaper-engine-kde-linux-guide.git";
pub const REPO_WEB_URL: &str = "https://github.com/RixusDev/wallpaper-engine-kde-linux-guide";
pub const PLUGIN_REPO: &str = "CaptSilver/wallpaper-engine-kde-plugin";
pub const WE_PLUGIN_ID: &str = "com.github.captsilver.wallpaperEngineKde";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Universal Plasma 6 JS helper that falls back to desktopsForActivity('') and activities()
/// when desktops() returns empty (e.g. systems with an empty current Plasma activity).
pub const PLASMA_GET_DESKTOPS_JS: &str = "function getAllDesktops(){var l=desktops();if(l&&l.length>0)return l;var out=[];if(typeof desktopsForActivity==='function'){var d0=desktopsForActivity('');if(d0&&d0.length>0)return d0;if(typeof activities==='function'){var acts=activities();for(var a=0;a<acts.length;a++){var dl=desktopsForActivity(acts[a]);if(dl){for(var j=0;j<dl.length;j++)out.push(dl[j]);}}}}return out;}";

pub const QT_SHIFT: i32 = 0x0200_0000;
pub const QT_CTRL: i32 = 0x0400_0000;
pub const QT_ALT: i32 = 0x0800_0000;
pub const QT_META: i32 = 0x1000_0000;

#[derive(Serialize, Clone)]
pub struct ActionResult {
    pub ok: bool,
    pub message: String,
    pub message_en: String,
    pub output: String,
    pub needs_restart: bool,
}

impl ActionResult {
    pub fn ok(msg_pt: impl Into<String>, msg_en: impl Into<String>, output: impl Into<String>) -> Self {
        Self {
            ok: true,
            message: msg_pt.into(),
            message_en: msg_en.into(),
            output: output.into(),
            needs_restart: false,
        }
    }

    pub fn ok_restart(
        msg_pt: impl Into<String>,
        msg_en: impl Into<String>,
        output: impl Into<String>,
    ) -> Self {
        Self {
            ok: true,
            message: msg_pt.into(),
            message_en: msg_en.into(),
            output: output.into(),
            needs_restart: true,
        }
    }

    pub fn err(msg_pt: impl Into<String>, msg_en: impl Into<String>, output: impl Into<String>) -> Self {
        Self {
            ok: false,
            message: msg_pt.into(),
            message_en: msg_en.into(),
            output: output.into(),
            needs_restart: false,
        }
    }
}

pub fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn repo_dir() -> PathBuf {
    home_dir().join(".local/share").join(REPO_NAME)
}

pub fn run_cmd(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("Failed to run {}: {}", program, e))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok(if stdout.is_empty() { stderr } else { stdout })
    } else {
        let combined = if stderr.is_empty() { stdout } else { stderr };
        Err(format!("{} exited with {}: {}", program, out.status, combined))
    }
}

pub fn restart_plasmashell() -> Result<String, String> {
    let _ = run_cmd("systemctl", &["--user", "reset-failed", "plasma-plasmashell.service"]);
    run_cmd("systemctl", &["--user", "restart", "plasma-plasmashell.service"])
}

pub fn curl_json(url: &str) -> Result<serde_json::Value, String> {
    let body = run_cmd(
        "curl",
        &[
            "-fsSL",
            "--max-time",
            "12",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: we-kde-helper",
            url,
        ],
    )?;
    serde_json::from_str(&body).map_err(|e| format!("Invalid JSON from {}: {}", url, e))
}

pub fn github_latest_release_tag(repo: &str) -> Result<String, String> {
    let url = format!("https://github.com/{}/releases/latest", repo);
    let effective = run_cmd(
        "curl",
        &[
            "-fsSLI",
            "--max-time",
            "12",
            "-o",
            "/dev/null",
            "-w",
            "%{url_effective}",
            &url,
        ],
    )?;
    if let Some((_, tag)) = effective.split_once("/releases/tag/") {
        let clean = tag.trim().trim_end_matches('/').to_string();
        if !clean.is_empty() {
            return Ok(clean);
        }
    }
    Err(format!("No release tag found at {}", effective))
}

pub fn git_remote_main_sha() -> Result<String, String> {
    let out = run_cmd("git", &["ls-remote", REPO_URL, "refs/heads/main"])?;
    let sha = out
        .split_whitespace()
        .next()
        .ok_or_else(|| "Empty git ls-remote output".to_string())?;
    Ok(sha.chars().take(7).collect())
}

pub fn parse_version_tuple(s: &str) -> Vec<u32> {
    let clean = s.trim().trim_start_matches('v').split('-').next().unwrap_or("");
    clean
        .split('.')
        .filter_map(|p| p.parse::<u32>().ok())
        .collect()
}

pub fn is_newer_version(remote: &str, local: &str) -> bool {
    let r = parse_version_tuple(remote);
    let l = parse_version_tuple(local);
    if r.is_empty() || l.is_empty() {
        return false;
    }
    let max_len = r.len().max(l.len());
    for i in 0..max_len {
        let rv = *r.get(i).unwrap_or(&0);
        let lv = *l.get(i).unwrap_or(&0);
        if rv != lv {
            return rv > lv;
        }
    }
    false
}

/// Parse a SHA256SUMS.txt body and return the expected lowercase hex digest for `target_filename`.
pub fn parse_sha256_for_asset(sums_body: &str, target_filename: &str) -> Option<String> {
    sums_body.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if name == target_filename && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
            Some(hash.to_lowercase())
        } else {
            None
        }
    })
}

/// Convert a human-readable shortcut (e.g. "Ctrl+Shift+G", "Meta+Alt+F9", "Ctrl+Shift+'")
/// into KDE/Qt KGlobalAccel integer keycode(s).
pub fn shortcut_to_qt_keycodes(shortcut: &str) -> Result<Vec<i32>, String> {
    let trimmed = shortcut.trim();
    if trimmed.is_empty() {
        return Err("Empty shortcut".to_string());
    }

    // Special default ABNT2/US multi-binding for Ctrl+Shift+'
    if trimmed.eq_ignore_ascii_case("default")
        || trimmed == "Ctrl+Shift+'"
        || trimmed == "Ctrl+Shift+\""
    {
        return Ok(vec![100_663_330, 67_108_898, 100_663_335]);
    }

    let mut mods: i32 = 0;
    let mut key_token: Option<&str> = None;

    for part in trimmed.split('+') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        match p.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => mods |= QT_CTRL,
            "shift" => mods |= QT_SHIFT,
            "alt" => mods |= QT_ALT,
            "meta" | "super" | "win" => mods |= QT_META,
            _ => key_token = Some(p),
        }
    }

    let key = key_token.ok_or_else(|| format!("Missing main key in shortcut '{}'", trimmed))?;
    let base: i32 = match key.to_ascii_uppercase().as_str() {
        "F1" => 0x0100_0030,
        "F2" => 0x0100_0031,
        "F3" => 0x0100_0032,
        "F4" => 0x0100_0033,
        "F5" => 0x0100_0034,
        "F6" => 0x0100_0035,
        "F7" => 0x0100_0036,
        "F8" => 0x0100_0037,
        "F9" => 0x0100_0038,
        "F10" => 0x0100_0039,
        "F11" => 0x0100_003A,
        "F12" => 0x0100_003B,
        "SPACE" => 0x20,
        "TAB" => 0x0100_0001,
        "INSERT" => 0x0100_0006,
        "DELETE" => 0x0100_0007,
        "PAUSE" => 0x0100_0008,
        "HOME" => 0x0100_0010,
        "END" => 0x0100_0011,
        "PAGEUP" => 0x0100_0016,
        "PAGEDOWN" => 0x0100_0017,
        s if s.chars().count() == 1 => {
            let ch = s.chars().next().unwrap();
            if ch.is_ascii_graphic() {
                ch.to_ascii_uppercase() as i32
            } else {
                return Err(format!("Unsupported key '{}'", key));
            }
        }
        _ => return Err(format!("Unsupported key '{}'", key)),
    };

    // Require at least one modifier unless it's a function key (F1-F12) or Pause
    let is_fn_key = (0x0100_0030..=0x0100_003B).contains(&base) || base == 0x0100_0008;
    if mods == 0 && !is_fn_key {
        return Err("Use at least one modifier (Ctrl, Alt, Shift, Meta) or a function key (F1-F12)".to_string());
    }

    Ok(vec![mods | base])
}

/// Convert a single Qt/KGlobalAccel integer keycode into a human-readable label.
pub fn qt_keycode_to_label(code: i32) -> Option<String> {
    if code <= 0 {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    if (code & QT_CTRL) != 0 {
        parts.push("Ctrl".to_string());
    }
    if (code & QT_ALT) != 0 {
        parts.push("Alt".to_string());
    }
    if (code & QT_SHIFT) != 0 {
        parts.push("Shift".to_string());
    }
    if (code & QT_META) != 0 {
        parts.push("Meta".to_string());
    }
    let base = code & 0x01FF_FFFF;
    let key_str = match base {
        0x0100_0030..=0x0100_003B => format!("F{}", (base - 0x0100_0030) + 1),
        0x20 => "Space".to_string(),
        0x0100_0001 => "Tab".to_string(),
        0x0100_0006 => "Insert".to_string(),
        0x0100_0007 => "Delete".to_string(),
        0x0100_0008 => "Pause".to_string(),
        0x0100_0010 => "Home".to_string(),
        0x0100_0011 => "End".to_string(),
        0x0100_0016 => "PageUp".to_string(),
        0x0100_0017 => "PageDown".to_string(),
        0x21..=0x7E => (base as u8 as char).to_string(),
        _ => return None,
    };
    parts.push(key_str);
    Some(parts.join("+"))
}

pub fn clamp_restore_delay(sec: u32) -> u32 {
    sec.min(120)
}

pub fn parse_ignore_list(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let clean = line.split('#').next().unwrap_or("").trim();
        if !clean.is_empty() && !out.iter().any(|x: &String| x.eq_ignore_ascii_case(clean)) {
            out.push(clean.to_string());
        }
    }
    out
}

pub fn parse_vram_saved_record(raw: &str) -> (Option<u64>, Option<String>) {
    let line = raw.lines().next().unwrap_or("").trim();
    if line.is_empty() {
        return (None, None);
    }
    let mut parts = line.splitn(2, '|');
    let mb = parts.next().and_then(|s| s.trim().parse::<u64>().ok());
    let ts = parts
        .next()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    (mb, ts)
}

pub fn parse_game_mode_probe(output: &str) -> Option<bool> {
    match output.trim() {
        "img" => Some(true),
        "we" => Some(false),
        _ => None,
    }
}

pub fn has_vk_device_lost(log: &str) -> bool {
    log.contains("VK_ERROR_DEVICE_LOST")
}

/// Returns true only for safe non-runtime temporary filenames in /tmp.
/// Strictly rejects hidden dotfiles, sockets/locks, Wayland/X11/audio/auth/session files.
pub fn is_safe_tmp_filename(name: &str) -> bool {
    if name.is_empty() || name.starts_with('.') {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    let blocked_tokens = [
        "wayland",
        "xauth",
        "x11",
        "pulse",
        "pipewire",
        "dbus",
        "ssh",
        "gpg",
        "systemd",
        "kio",
        "plasma",
        "sddm",
        "tmux",
        "screen",
        "socket",
        "lock",
        ".sock",
        "nvidia",
        "amdgpu",
    ];
    !blocked_tokens.iter().any(|tok| lower.contains(tok))
}

pub fn format_freed_mb(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb >= 10.0 {
        format!("{:.0} MB", mb)
    } else {
        format!("{:.1} MB", mb)
    }
}

pub fn median_u64(values: &[u64]) -> Option<u64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        Some(sorted[mid])
    } else {
        Some((sorted[mid - 1] + sorted[mid]) / 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_version_tuple() {
        assert_eq!(parse_version_tuple("v1.2.0"), vec![1, 2, 0]);
        assert_eq!(parse_version_tuple("1.5.4-1"), vec![1, 5, 4]);
        assert_eq!(parse_version_tuple("  v2.10.3  "), vec![2, 10, 3]);
        assert!(parse_version_tuple("invalid").is_empty());
    }

    #[test]
    fn test_is_newer_version() {
        assert!(is_newer_version("v1.2.0", "1.1.1"));
        assert!(is_newer_version("1.5.4", "1.5-1"));
        assert!(!is_newer_version("v1.2.0", "1.2.0"));
        assert!(!is_newer_version("v1.1.1", "1.2.0"));
        assert!(!is_newer_version("bad", "1.2.0"));
    }

    #[test]
    fn test_parse_sha256_for_asset() {
        let valid_hash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let sums = format!(
            "{}  we-kde-helper\n{}  we-kde-helper_1.2.0_amd64.AppImage\n",
            valid_hash, valid_hash
        );
        assert_eq!(
            parse_sha256_for_asset(&sums, "we-kde-helper"),
            Some(valid_hash.to_string())
        );
        assert_eq!(
            parse_sha256_for_asset(&sums, "missing-file"),
            None
        );
        assert_eq!(
            parse_sha256_for_asset("short  we-kde-helper\n", "we-kde-helper"),
            None
        );
    }

    #[test]
    fn test_shortcut_conversion_roundtrip() {
        let codes = shortcut_to_qt_keycodes("Ctrl+Alt+G").unwrap();
        assert_eq!(codes.len(), 1);
        assert_eq!(qt_keycode_to_label(codes[0]), Some("Ctrl+Alt+G".to_string()));

        let f9 = shortcut_to_qt_keycodes("F9").unwrap();
        assert_eq!(qt_keycode_to_label(f9[0]), Some("F9".to_string()));

        let def = shortcut_to_qt_keycodes("Ctrl+Shift+'").unwrap();
        assert_eq!(def, vec![100_663_330, 67_108_898, 100_663_335]);

        assert!(shortcut_to_qt_keycodes("G").is_err());
    }

    #[test]
    fn test_gamer_helpers() {
        assert_eq!(clamp_restore_delay(5), 5);
        assert_eq!(clamp_restore_delay(999), 120);

        let list = parse_ignore_list("# comment\n  Launcher  \n123456\nlauncher\n\n");
        assert_eq!(list, vec!["Launcher".to_string(), "123456".to_string()]);

        assert_eq!(
            parse_vram_saved_record("482|2026-12-25 13:05\n"),
            (Some(482), Some("2026-12-25 13:05".to_string()))
        );
        assert_eq!(parse_vram_saved_record(""), (None, None));

        assert_eq!(median_u64(&[1600, 1520, 1540]), Some(1540));
        assert_eq!(median_u64(&[1000, 1100, 1200, 1300]), Some(1150));
        assert_eq!(median_u64(&[]), None);
    }

    #[test]
    fn test_empty_plasma_activity_regression() {
        // Ensure universal desktop resolver includes empty-activity fallback
        assert!(PLASMA_GET_DESKTOPS_JS.contains("desktopsForActivity"));
        assert!(PLASMA_GET_DESKTOPS_JS.contains("activities()"));

        // Ensure probe parser treats empty/unknown output as indeterminate (None), never false ON
        assert_eq!(parse_game_mode_probe("img"), Some(true));
        assert_eq!(parse_game_mode_probe("we\n"), Some(false));
        assert_eq!(parse_game_mode_probe("unknown"), None);
        assert_eq!(parse_game_mode_probe(""), None);
    }

    #[test]
    fn test_has_vk_device_lost() {
        assert!(has_vk_device_lost(
            "Dec 25 16:40:12 cachyos plasmashell[1234]: VulkanRender.cpp:145 VK_ERROR_DEVICE_LOST"
        ));
        assert!(!has_vk_device_lost(
            "Dec 25 16:40:12 cachyos plasmashell[1234]: normal startup message"
        ));
        assert!(!has_vk_device_lost(""));
    }

    #[test]
    fn test_is_safe_tmp_filename() {
        assert!(is_safe_tmp_filename("wallpaper-engine-kde-plugin-latest.pkg.tar.zst"));
        assert!(is_safe_tmp_filename("my-random-export-123.tmp"));
        assert!(!is_safe_tmp_filename(".X11-unix"));
        assert!(!is_safe_tmp_filename("wayland-0"));
        assert!(!is_safe_tmp_filename("pipewire-0"));
        assert!(!is_safe_tmp_filename("ssh-XXXX1234"));
        assert!(!is_safe_tmp_filename("plasma-session.lock"));
        assert!(!is_safe_tmp_filename(""));
    }

    #[test]
    fn test_format_freed_mb() {
        assert_eq!(format_freed_mb(0), "0.0 MB");
        assert_eq!(format_freed_mb(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(format_freed_mb(150 * 1024 * 1024), "150 MB");
    }
}
