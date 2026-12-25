use crate::common::{home_dir, run_cmd};
use std::env;
use std::fs;
use std::path::Path;

const ICON_PNG: &[u8] = include_bytes!("../icons/icon.png");

fn needs_desktop_rewrite(desktop_path: &Path, expected_exec: &str) -> bool {
    let Ok(content) = fs::read_to_string(desktop_path) else {
        return true;
    };
    let Some(exec_line) = content.lines().find(|l| l.starts_with("Exec=")) else {
        return true;
    };
    let val = exec_line.trim_start_matches("Exec=").trim();
    // Rewrite if unquoted, old app name, or if the referenced binary no longer exists
    if !content.contains("Name=WallOff") {
        return true;
    }
    if !val.starts_with('"') || !val.ends_with('"') {
        return true;
    }
    let unquoted = val.trim_matches('"');
    !Path::new(unquoted).exists() && Path::new(expected_exec).exists()
}

pub fn ensure_desktop_shortcut() {
    let home = home_dir();
    let app_dir = home.join(".local/share/applications");
    let desktop_path = app_dir.join("we-kde-helper.desktop");

    let exec_path = env::var("APPIMAGE")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| env::current_exe().ok().map(|p| p.to_string_lossy().to_string()))
        .unwrap_or_else(|| {
            home.join(".local/bin/we-kde-helper")
                .to_string_lossy()
                .to_string()
        });

    let icon_dir = home.join(".local/share/icons/hicolor/256x256/apps");
    let pix_dir = home.join(".local/share/pixmaps");
    let icon_path = icon_dir.join("we-kde-helper.png");

    if desktop_path.exists() && icon_path.exists() && !needs_desktop_rewrite(&desktop_path, &exec_path) {
        return;
    }

    let _ = fs::create_dir_all(&app_dir);
    let _ = fs::create_dir_all(&icon_dir);
    let _ = fs::create_dir_all(&pix_dir);
    let _ = fs::write(&icon_path, ICON_PNG);
    let _ = fs::write(pix_dir.join("we-kde-helper.png"), ICON_PNG);

    let desktop_content = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=WallOff\n\
         GenericName=Wallpaper Engine KDE Optimizer\n\
         Comment=Optimizer and Game Mode for Wallpaper Engine on KDE Plasma 6\n\
         Exec=\"{}\"\n\
         Icon={}\n\
         Terminal=false\n\
         Categories=Utility;Settings;System;\n\
         Keywords=walloff;wallpaper;kde;plasma;vram;game mode;\n\
         StartupWMClass=we-kde-helper\n",
        exec_path,
        icon_path.to_string_lossy()
    );
    let _ = fs::write(&desktop_path, desktop_content);
    let _ = run_cmd("update-desktop-database", &[&app_dir.to_string_lossy()]);
    let _ = run_cmd("kbuildsycoca6", &[]);
}
