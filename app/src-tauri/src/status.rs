use crate::common::{
    home_dir, qt_keycode_to_label, repo_dir, run_cmd, APP_VERSION, WE_PLUGIN_ID,
};
use serde::Serialize;
use std::fs;
use std::path::Path;

#[derive(Serialize)]
pub struct SystemStatus {
    pub app_version: String,
    pub repo_dir: String,
    pub repo_cloned: bool,
    pub local_commit: Option<String>,
    pub plugin_version: Option<String>,
    pub plugin_source: Option<String>,
    pub lc_numeric_active: bool,
    pub game_mode_installed: bool,
    pub game_mode_active: bool,
    pub game_mode_shortcut: Option<String>,
    pub auto_game_mode_active: bool,
    pub global_pause_active: bool,
    pub vram_used_mb: Option<u64>,
    pub vram_total_mb: Option<u64>,
    pub gpu_busy_percent: Option<u64>,
    pub gpu_vendor: Option<String>,
}

pub fn get_local_commit() -> Option<String> {
    let dir = repo_dir();
    if !dir.join(".git").exists() {
        return None;
    }
    run_cmd("git", &["-C", dir.to_str()?, "rev-parse", "--short=7", "HEAD"]).ok()
}

fn read_metadata_version(meta_path: &Path) -> Option<String> {
    let raw = fs::read_to_string(meta_path).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    val.pointer("/KPlugin/Version")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

pub fn get_installed_plugin_info() -> (Option<String>, Option<String>) {
    if let Ok(out) = run_cmd("pacman", &["-Q", "wallpaper-engine-kde-plugin"]) {
        if let Some(ver) = out.split_whitespace().nth(1) {
            return (Some(ver.to_string()), Some("system".to_string()));
        }
    }
    let sys_meta = Path::new("/usr/share/plasma/wallpapers")
        .join(WE_PLUGIN_ID)
        .join("metadata.json");
    if let Some(v) = read_metadata_version(&sys_meta) {
        return (Some(v), Some("system".to_string()));
    }
    let local_meta = home_dir()
        .join(".local/share/plasma/wallpapers")
        .join(WE_PLUGIN_ID)
        .join("metadata.json");
    if let Some(v) = read_metadata_version(&local_meta) {
        return (Some(v), Some("local".to_string()));
    }
    (None, None)
}

pub fn get_installed_plugin_version() -> Option<String> {
    get_installed_plugin_info().0
}

pub struct GpuMetrics {
    pub vram_used_mb: Option<u64>,
    pub vram_total_mb: Option<u64>,
    pub gpu_busy_percent: Option<u64>,
    pub gpu_vendor: Option<String>,
}

fn read_amd_sysfs_metrics() -> Option<GpuMetrics> {
    let drm = Path::new("/sys/class/drm");
    let entries = fs::read_dir(drm).ok()?;
    for entry in entries.flatten() {
        let dev = entry.path().join("device");
        let used_p = dev.join("mem_info_vram_used");
        if used_p.exists() {
            let used = fs::read_to_string(&used_p)
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .map(|b| b / 1024 / 1024);
            let total = fs::read_to_string(dev.join("mem_info_vram_total"))
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .map(|b| b / 1024 / 1024);
            let busy = fs::read_to_string(dev.join("gpu_busy_percent"))
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok());
            return Some(GpuMetrics {
                vram_used_mb: used,
                vram_total_mb: total,
                gpu_busy_percent: busy,
                gpu_vendor: Some("AMD".to_string()),
            });
        }
    }
    None
}

fn read_nvidia_smi_metrics() -> Option<GpuMetrics> {
    let out = run_cmd(
        "nvidia-smi",
        &[
            "--query-gpu=memory.used,memory.total,utilization.gpu",
            "--format=csv,noheader,nounits",
        ],
    )
    .ok()?;
    let first_line = out.lines().next()?;
    let parts: Vec<&str> = first_line.split(',').map(|s| s.trim()).collect();
    if parts.len() < 3 {
        return None;
    }
    let used = parts[0].parse::<u64>().ok();
    let total = parts[1].parse::<u64>().ok();
    let busy = parts[2].parse::<u64>().ok();
    Some(GpuMetrics {
        vram_used_mb: used,
        vram_total_mb: total,
        gpu_busy_percent: busy,
        gpu_vendor: Some("NVIDIA".to_string()),
    })
}

pub fn read_gpu_metrics() -> GpuMetrics {
    if let Some(m) = read_amd_sysfs_metrics() {
        return m;
    }
    if let Some(m) = read_nvidia_smi_metrics() {
        return m;
    }
    GpuMetrics {
        vram_used_mb: None,
        vram_total_mb: None,
        gpu_busy_percent: None,
        gpu_vendor: None,
    }
}

pub fn is_game_mode_active() -> bool {
    let script = format!(
        "var l=desktops();var we=false;for(var i=0;i<l.length;i++){{if(l[i].wallpaperPlugin==='{}'){{we=true;break;}}}}print(we?'we':'img');",
        WE_PLUGIN_ID
    );
    match run_cmd(
        "qdbus6",
        &[
            "org.kde.plasmashell",
            "/PlasmaShell",
            "org.kde.PlasmaShell.evaluateScript",
            &script,
        ],
    ) {
        Ok(s) => s.trim() == "img",
        Err(_) => false,
    }
}

pub fn is_global_pause_active() -> bool {
    let script = format!(
        "var l=desktops();var found=false;var allGlobal=true;\
         for(var i=0;i<l.length;i++){{\
           l[i].currentConfigGroup=['Wallpaper','{}','General'];\
           var v=l[i].readConfig('PauseFilterByScreen','true');\
           found=true;\
           if(String(v).toLowerCase()!=='false'){{allGlobal=false;}}\
         }}\
         print(found&&allGlobal?'true':'false');",
        WE_PLUGIN_ID
    );
    if let Ok(out) = run_cmd(
        "qdbus6",
        &[
            "org.kde.plasmashell",
            "/PlasmaShell",
            "org.kde.PlasmaShell.evaluateScript",
            &script,
        ],
    ) {
        return out.trim() == "true";
    }
    let rc_path = home_dir().join(".config/plasma-org.kde.plasma.desktop-appletsrc");
    fs::read_to_string(rc_path)
        .map(|s| s.contains("PauseFilterByScreen=false"))
        .unwrap_or(false)
}

pub fn get_game_mode_shortcut() -> Option<String> {
    let action = "['wallpaper-game-mode.desktop', '_launch', 'Alternar Modo Jogo (Wallpaper)', 'Alternar Modo Jogo (Wallpaper)']";
    if let Ok(out) = run_cmd(
        "gdbus",
        &[
            "call",
            "--session",
            "--dest",
            "org.kde.kglobalaccel",
            "--object-path",
            "/kglobalaccel",
            "--method",
            "org.kde.KGlobalAccel.shortcut",
            action,
        ],
    ) {
        // Output looks like "([100663330, 67108898, 100663335],)" or "([100663367],)"
        if out.contains("100663335") || out.contains("100663330") {
            return Some("Ctrl+Shift+'".to_string());
        }
        let digits: Vec<i32> = out
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse::<i32>().ok())
            .collect();
        if let Some(&first) = digits.first() {
            if let Some(lbl) = qt_keycode_to_label(first) {
                return Some(lbl);
            }
        }
    }
    None
}

pub fn is_auto_game_mode_active() -> bool {
    run_cmd("systemctl", &["--user", "is-active", "we-kde-autogame.service"])
        .map(|s| s.trim() == "active")
        .unwrap_or(false)
}

pub fn get_system_status_sync() -> SystemStatus {
    let home = home_dir();
    let rdir = repo_dir();
    let local_commit = get_local_commit();
    let (plugin_version, plugin_source) = get_installed_plugin_info();
    let lc_numeric_path =
        home.join(".config/systemd/user/plasma-plasmashell.service.d/lc_numeric.conf");
    let lc_numeric_active = fs::read_to_string(&lc_numeric_path)
        .map(|s| s.contains("LC_NUMERIC=C"))
        .unwrap_or(false);
    let game_mode_installed = home.join(".local/bin/wallpaper-game-mode.sh").exists();
    let game_mode_shortcut = if game_mode_installed {
        get_game_mode_shortcut().or_else(|| Some("Ctrl+Shift+'".to_string()))
    } else {
        None
    };
    let gpu = read_gpu_metrics();

    SystemStatus {
        app_version: APP_VERSION.to_string(),
        repo_dir: rdir.to_string_lossy().to_string(),
        repo_cloned: rdir.join(".git").exists(),
        local_commit,
        plugin_version,
        plugin_source,
        lc_numeric_active,
        game_mode_installed,
        game_mode_active: is_game_mode_active(),
        game_mode_shortcut,
        auto_game_mode_active: is_auto_game_mode_active(),
        global_pause_active: is_global_pause_active(),
        vram_used_mb: gpu.vram_used_mb,
        vram_total_mb: gpu.vram_total_mb,
        gpu_busy_percent: gpu.gpu_busy_percent,
        gpu_vendor: gpu.gpu_vendor,
    }
}

pub fn generate_diagnostics_sync() -> String {
    let status = get_system_status_sync();
    let distro = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("PRETTY_NAME="))
                .map(|l| l.trim_start_matches("PRETTY_NAME=").trim_matches('"').to_string())
        })
        .unwrap_or_else(|| "Unknown Linux".to_string());
    let kernel = run_cmd("uname", &["-r"]).unwrap_or_else(|_| "unknown".to_string());
    let plasma = run_cmd("plasmashell", &["--version"])
        .unwrap_or_else(|_| "unknown".to_string());
    let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".to_string());
    let locale = std::env::var("LANG").unwrap_or_else(|_| "unknown".to_string());

    let gpu_line = match (
        status.gpu_vendor.as_deref(),
        status.vram_used_mb,
        status.vram_total_mb,
        status.gpu_busy_percent,
    ) {
        (Some(vendor), Some(u), Some(t), Some(b)) => {
            format!("{} ({} MB / {} MB VRAM, {}% busy)", vendor, u, t, b)
        }
        (Some(vendor), Some(u), Some(t), None) => format!("{} ({} MB / {} MB VRAM)", vendor, u, t),
        _ => "Unknown / unsupported VRAM sysfs".to_string(),
    };

    let plugin_line = match (&status.plugin_version, &status.plugin_source) {
        (Some(v), Some(src)) => format!("{} ({})", v, src),
        (Some(v), None) => v.clone(),
        _ => "Not installed".to_string(),
    };

    format!(
        "### Wallpaper Engine KDE Helper — Diagnostics\n\
         - **App Version:** v{}\n\
         - **Distro:** {}\n\
         - **Kernel:** {}\n\
         - **Plasma:** {}\n\
         - **Session:** {}\n\
         - **Locale:** {}\n\
         - **GPU / VRAM:** {}\n\
         - **KDE Plugin:** {}\n\
         - **Local Repo:** {}\n\
         - **LC_NUMERIC=C Fix:** {}\n\
         - **Global Fullscreen Pause:** {}\n\
         - **Auto Game Mode:** {}\n\
         - **Game Mode:** {} (Active: {}, Shortcut: {})\n",
        status.app_version,
        distro,
        kernel,
        plasma,
        session,
        locale,
        gpu_line,
        plugin_line,
        status.local_commit.as_deref().unwrap_or("Not cloned"),
        if status.lc_numeric_active { "Enabled" } else { "Disabled" },
        if status.global_pause_active { "Enabled" } else { "Disabled" },
        if status.auto_game_mode_active { "Enabled" } else { "Disabled" },
        if status.game_mode_installed { "Installed" } else { "Not installed" },
        if status.game_mode_active { "Yes" } else { "No" },
        status.game_mode_shortcut.as_deref().unwrap_or("None"),
    )
}
