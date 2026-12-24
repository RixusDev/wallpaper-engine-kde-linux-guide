#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const REPO_OWNER: &str = "RixusDev";
const REPO_NAME: &str = "wallpaper-engine-kde-linux-guide";
const REPO_URL: &str = "https://github.com/RixusDev/wallpaper-engine-kde-linux-guide.git";
const REPO_WEB_URL: &str = "https://github.com/RixusDev/wallpaper-engine-kde-linux-guide";
const PLUGIN_REPO: &str = "CaptSilver/wallpaper-engine-kde-plugin";
const WE_PLUGIN_ID: &str = "com.github.captsilver.wallpaperEngineKde";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Serialize)]
struct SystemStatus {
    app_version: String,
    repo_dir: String,
    repo_cloned: bool,
    local_commit: Option<String>,
    plugin_version: Option<String>,
    lc_numeric_active: bool,
    game_mode_installed: bool,
    game_mode_active: bool,
    vram_used_mb: Option<u64>,
    vram_total_mb: Option<u64>,
    gpu_busy_percent: Option<u64>,
}

#[derive(Serialize)]
struct UpdateStatus {
    app_version: String,
    latest_app_tag: Option<String>,
    app_update_available: bool,
    app_download_url: Option<String>,
    app_release_notes: Option<String>,
    local_commit: Option<String>,
    remote_commit: Option<String>,
    remote_commit_message: Option<String>,
    remote_commit_date: Option<String>,
    repo_update_available: bool,
    installed_plugin_version: Option<String>,
    latest_plugin_tag: Option<String>,
    plugin_update_available: bool,
    error: Option<String>,
}

#[derive(Serialize)]
struct ActionResult {
    ok: bool,
    message: String,
    output: String,
    needs_restart: bool,
}

fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

fn repo_dir() -> PathBuf {
    home_dir().join(".local/share").join(REPO_NAME)
}

fn run_cmd(program: &str, args: &[&str]) -> Result<String, String> {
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

fn curl_json(url: &str) -> Result<serde_json::Value, String> {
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

fn get_local_commit() -> Option<String> {
    let dir = repo_dir();
    if !dir.join(".git").exists() {
        return None;
    }
    run_cmd("git", &["-C", dir.to_str()?, "rev-parse", "--short=7", "HEAD"]).ok()
}

fn get_installed_plugin_version() -> Option<String> {
    if let Ok(out) = run_cmd("pacman", &["-Q", "wallpaper-engine-kde-plugin"]) {
        if let Some(ver) = out.split_whitespace().nth(1) {
            return Some(ver.to_string());
        }
    }
    let meta_path = format!(
        "/usr/share/plasma/wallpapers/{}/metadata.json",
        WE_PLUGIN_ID
    );
    if let Ok(raw) = fs::read_to_string(meta_path) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(v) = val.pointer("/KPlugin/Version").and_then(|v| v.as_str()) {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn parse_version_tuple(s: &str) -> Vec<u32> {
    let clean = s.trim_start_matches('v').split('-').next().unwrap_or("");
    clean
        .split('.')
        .filter_map(|p| p.parse::<u32>().ok())
        .collect()
}

fn is_newer_version(remote: &str, local: &str) -> bool {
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

fn read_drm_metrics() -> (Option<u64>, Option<u64>, Option<u64>) {
    let drm = Path::new("/sys/class/drm");
    let Ok(entries) = fs::read_dir(drm) else {
        return (None, None, None);
    };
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
            return (used, total, busy);
        }
    }
    (None, None, None)
}

fn is_game_mode_active() -> bool {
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

#[tauri::command]
fn get_system_status() -> SystemStatus {
    let home = home_dir();
    let rdir = repo_dir();
    let local_commit = get_local_commit();
    let lc_numeric_path =
        home.join(".config/systemd/user/plasma-plasmashell.service.d/lc_numeric.conf");
    let lc_numeric_active = fs::read_to_string(&lc_numeric_path)
        .map(|s| s.contains("LC_NUMERIC=C"))
        .unwrap_or(false);
    let game_mode_installed = home.join(".local/bin/wallpaper-game-mode.sh").exists();
    let (vram_used_mb, vram_total_mb, gpu_busy_percent) = read_drm_metrics();

    SystemStatus {
        app_version: APP_VERSION.to_string(),
        repo_dir: rdir.to_string_lossy().to_string(),
        repo_cloned: rdir.join(".git").exists(),
        local_commit,
        plugin_version: get_installed_plugin_version(),
        lc_numeric_active,
        game_mode_installed,
        game_mode_active: is_game_mode_active(),
        vram_used_mb,
        vram_total_mb,
        gpu_busy_percent,
    }
}

#[tauri::command]
fn check_updates() -> UpdateStatus {
    let local_commit = get_local_commit();
    let installed_plugin_version = get_installed_plugin_version();
    let mut errors: Vec<String> = Vec::new();

    // 1. Check repository latest commit on GitHub main
    let commit_url = format!(
        "https://api.github.com/repos/{}/{}/commits/main",
        REPO_OWNER, REPO_NAME
    );
    let (remote_commit, remote_commit_message, remote_commit_date) = match curl_json(&commit_url) {
        Ok(val) => {
            let sha = val
                .get("sha")
                .and_then(|v| v.as_str())
                .map(|s| s.chars().take(7).collect::<String>());
            let msg = val
                .pointer("/commit/message")
                .and_then(|v| v.as_str())
                .map(|s| s.lines().next().unwrap_or("").to_string());
            let date = val
                .pointer("/commit/committer/date")
                .and_then(|v| v.as_str())
                .map(|s| s.chars().take(10).collect::<String>());
            (sha, msg, date)
        }
        Err(e) => {
            errors.push(format!("Repo check: {}", e));
            (None, None, None)
        }
    };

    let repo_update_available = match (&local_commit, &remote_commit) {
        (Some(loc), Some(rem)) => loc != rem,
        (None, Some(_)) => true,
        _ => false,
    };

    // 2. Check latest App GitHub Release
    let rel_url = format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        REPO_OWNER, REPO_NAME
    );
    let (latest_app_tag, app_download_url, app_release_notes) = match curl_json(&rel_url) {
        Ok(val) => {
            let tag = val
                .get("tag_name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let body = val
                .get("body")
                .and_then(|v| v.as_str())
                .map(|s| s.chars().take(300).collect::<String>());
            let dl = val
                .get("assets")
                .and_then(|a| a.as_array())
                .and_then(|arr| {
                    arr.iter().find_map(|item| {
                        let name = item.get("name")?.as_str()?;
                        if name == "we-kde-helper"
                            || name.ends_with(".AppImage")
                            || name.contains("we-kde-helper-linux")
                        {
                            item.get("browser_download_url")
                                .and_then(|u| u.as_str())
                                .map(|s| s.to_string())
                        } else {
                            None
                        }
                    })
                });
            (tag, dl, body)
        }
        Err(_) => (None, None, None), // No release published yet is not a fatal error
    };

    let app_update_available = latest_app_tag
        .as_deref()
        .map(|tag| is_newer_version(tag, APP_VERSION))
        .unwrap_or(false);

    // 3. Check latest CaptSilver KDE Plugin release
    let plugin_url = format!("https://api.github.com/repos/{}/releases/latest", PLUGIN_REPO);
    let latest_plugin_tag = match curl_json(&plugin_url) {
        Ok(val) => val
            .get("tag_name")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        Err(e) => {
            errors.push(format!("Plugin check: {}", e));
            None
        }
    };

    let plugin_update_available = match (&latest_plugin_tag, &installed_plugin_version) {
        (Some(rem), Some(loc)) => is_newer_version(rem, loc),
        (Some(_), None) => true,
        _ => false,
    };

    UpdateStatus {
        app_version: APP_VERSION.to_string(),
        latest_app_tag,
        app_update_available,
        app_download_url,
        app_release_notes,
        local_commit,
        remote_commit,
        remote_commit_message,
        remote_commit_date,
        repo_update_available,
        installed_plugin_version,
        latest_plugin_tag,
        plugin_update_available,
        error: if errors.is_empty() {
            None
        } else {
            Some(errors.join(" | "))
        },
    }
}

#[tauri::command]
fn update_repository() -> ActionResult {
    let dir = repo_dir();
    let dir_str = dir.to_string_lossy().to_string();

    let res = if dir.join(".git").exists() {
        run_cmd("git", &["-C", &dir_str, "fetch", "origin", "main"])
            .and_then(|_| run_cmd("git", &["-C", &dir_str, "reset", "--hard", "origin/main"]))
    } else {
        if let Some(parent) = dir.parent() {
            let _ = fs::create_dir_all(parent);
        }
        run_cmd("git", &["clone", "--depth=1", REPO_URL, &dir_str])
    };

    match res {
        Ok(out) => {
            // Refresh installed Game Mode script if already present
            let src_script = dir.join("scripts/wallpaper-game-mode.sh");
            let dst_script = home_dir().join(".local/bin/wallpaper-game-mode.sh");
            if src_script.exists() && dst_script.exists() {
                let _ = fs::copy(&src_script, &dst_script);
            }
            ActionResult {
                ok: true,
                message: "Repositório atualizado com sucesso!".to_string(),
                output: out,
                needs_restart: false,
            }
        }
        Err(e) => ActionResult {
            ok: false,
            message: "Falha ao atualizar o repositório.".to_string(),
            output: e,
            needs_restart: false,
        },
    }
}

#[tauri::command]
fn update_app() -> ActionResult {
    let rel_url = format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        REPO_OWNER, REPO_NAME
    );

    let bin_path = home_dir().join(".local/bin/we-kde-helper");
    let tmp_path = home_dir().join(".local/bin/we-kde-helper.new");

    if let Ok(val) = curl_json(&rel_url) {
        let dl_url = val
            .get("assets")
            .and_then(|a| a.as_array())
            .and_then(|arr| {
                arr.iter().find_map(|item| {
                    let name = item.get("name")?.as_str()?;
                    if name == "we-kde-helper"
                        || name.ends_with(".AppImage")
                        || name.contains("we-kde-helper-linux")
                    {
                        item.get("browser_download_url")
                            .and_then(|u| u.as_str())
                            .map(|s| s.to_string())
                    } else {
                        None
                    }
                })
            });

        if let Some(url) = dl_url {
            if let Some(parent) = bin_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let tmp_str = tmp_path.to_string_lossy().to_string();
            match run_cmd("curl", &["-fL", "-o", &tmp_str, &url]) {
                Ok(_) => {
                    let _ = run_cmd("chmod", &["+x", &tmp_str]);
                    if let Err(e) = fs::rename(&tmp_path, &bin_path) {
                        return ActionResult {
                            ok: false,
                            message: "Erro ao substituir o binário do aplicativo.".to_string(),
                            output: e.to_string(),
                            needs_restart: false,
                        };
                    }
                    return ActionResult {
                        ok: true,
                        message: "Aplicativo atualizado! Feche e abra novamente para usar a nova versão.".to_string(),
                        output: format!("Baixado de {}", url),
                        needs_restart: true,
                    };
                }
                Err(e) => {
                    return ActionResult {
                        ok: false,
                        message: "Erro ao baixar nova versão do aplicativo.".to_string(),
                        output: e,
                        needs_restart: false,
                    };
                }
            }
        }
    }

    // Fallback: rebuild from local repo if cargo is installed
    let upd = update_repository();
    if !upd.ok {
        return upd;
    }
    let manifest = repo_dir().join("app/src-tauri/Cargo.toml");
    if manifest.exists() {
        let manifest_str = manifest.to_string_lossy().to_string();
        match run_cmd(
            "cargo",
            &["build", "--release", "--manifest-path", &manifest_str],
        ) {
            Ok(out) => {
                let built = repo_dir().join("app/src-tauri/target/release/we-kde-helper");
                if built.exists() {
                    let _ = fs::create_dir_all(bin_path.parent().unwrap());
                    let _ = fs::copy(&built, &tmp_path);
                    let _ = run_cmd("chmod", &["+x", &tmp_path.to_string_lossy()]);
                    let _ = fs::rename(&tmp_path, &bin_path);
                }
                return ActionResult {
                    ok: true,
                    message: "Aplicativo recompilado e atualizado! Reinicie o app.".to_string(),
                    output: out,
                    needs_restart: true,
                };
            }
            Err(e) => {
                return ActionResult {
                    ok: false,
                    message: "Nenhuma release pré-compilada encontrada e falha ao compilar com cargo.".to_string(),
                    output: e,
                    needs_restart: false,
                };
            }
        }
    }

    ActionResult {
        ok: false,
        message: "Nenhuma atualização de binário disponível ainda no GitHub Releases.".to_string(),
        output: format!("{}/releases", REPO_WEB_URL),
        needs_restart: false,
    }
}

#[tauri::command]
fn install_or_update_plugin() -> ActionResult {
    let url = format!("https://api.github.com/repos/{}/releases/latest", PLUGIN_REPO);
    let val = match curl_json(&url) {
        Ok(v) => v,
        Err(e) => {
            return ActionResult {
                ok: false,
                message: "Falha ao consultar releases do CaptSilver.".to_string(),
                output: e,
                needs_restart: false,
            };
        }
    };

    let pkg_url = val
        .get("assets")
        .and_then(|a| a.as_array())
        .and_then(|arr| {
            arr.iter().find_map(|item| {
                let name = item.get("name")?.as_str()?;
                if name.ends_with(".pkg.tar.zst") {
                    item.get("browser_download_url")
                        .and_then(|u| u.as_str())
                        .map(|s| s.to_string())
                } else {
                    None
                }
            })
        });

    let Some(pkg_url) = pkg_url else {
        return ActionResult {
            ok: false,
            message: "Pacote .pkg.tar.zst não encontrado na última release.".to_string(),
            output: url,
            needs_restart: false,
        };
    };

    let tmp_pkg = "/tmp/wallpaper-engine-kde-plugin-latest.pkg.tar.zst";
    if let Err(e) = run_cmd("curl", &["-fL", "-o", tmp_pkg, &pkg_url]) {
        return ActionResult {
            ok: false,
            message: "Erro ao baixar o pacote do plugin.".to_string(),
            output: e,
            needs_restart: false,
        };
    }

    // Remove stale ~/.local copy that can shadow /usr/share and cause blank config screen
    let stale = home_dir().join(format!(".local/share/plasma/wallpapers/{}", WE_PLUGIN_ID));
    if stale.exists() {
        let _ = fs::remove_dir_all(&stale);
    }

    match run_cmd("pkexec", &["pacman", "-U", "--noconfirm", tmp_pkg]) {
        Ok(out) => {
            let _ = fs::remove_dir_all(home_dir().join(".cache/wescene-renderer"));
            let _ = run_cmd("systemctl", &["--user", "restart", "plasma-plasmashell.service"]);
            ActionResult {
                ok: true,
                message: "Plugin atualizado/instalado e Plasma reiniciado!".to_string(),
                output: out,
                needs_restart: false,
            }
        }
        Err(e) => ActionResult {
            ok: false,
            message: "Falha ao instalar via pacman (verifique se está no Arch/CachyOS atualizado com pacman -Syu).".to_string(),
            output: e,
            needs_restart: false,
        },
    }
}

#[tauri::command]
fn apply_lc_numeric_fix() -> ActionResult {
    let dir = home_dir().join(".config/systemd/user/plasma-plasmashell.service.d");
    if let Err(e) = fs::create_dir_all(&dir) {
        return ActionResult {
            ok: false,
            message: "Erro ao criar diretório systemd do usuário.".to_string(),
            output: e.to_string(),
            needs_restart: false,
        };
    }
    let file = dir.join("lc_numeric.conf");
    if let Err(e) = fs::write(&file, "[Service]\nEnvironment=LC_NUMERIC=C\n") {
        return ActionResult {
            ok: false,
            message: "Erro ao gravar lc_numeric.conf.".to_string(),
            output: e.to_string(),
            needs_restart: false,
        };
    }
    let _ = run_cmd("systemctl", &["--user", "daemon-reload"]);
    match run_cmd("systemctl", &["--user", "restart", "plasma-plasmashell.service"]) {
        Ok(out) => ActionResult {
            ok: true,
            message: "Fix LC_NUMERIC=C aplicado e Plasma reiniciado!".to_string(),
            output: out,
            needs_restart: false,
        },
        Err(e) => ActionResult {
            ok: false,
            message: "Arquivo criado, mas falhou ao reiniciar o Plasma.".to_string(),
            output: e,
            needs_restart: false,
        },
    }
}

#[tauri::command]
fn install_game_mode() -> ActionResult {
    let dir = repo_dir();
    if !dir.join("scripts/install-game-mode.sh").exists() {
        let upd = update_repository();
        if !upd.ok {
            return upd;
        }
    }
    let installer = dir.join("scripts/install-game-mode.sh");
    match run_cmd("bash", &[&installer.to_string_lossy()]) {
        Ok(out) => ActionResult {
            ok: true,
            message: "Modo Jogo instalado com atalho Ctrl+Shift+'!".to_string(),
            output: out,
            needs_restart: false,
        },
        Err(e) => ActionResult {
            ok: false,
            message: "Erro ao instalar o Modo Jogo.".to_string(),
            output: e,
            needs_restart: false,
        },
    }
}

#[tauri::command]
fn toggle_game_mode() -> ActionResult {
    let script = home_dir().join(".local/bin/wallpaper-game-mode.sh");
    if !script.exists() {
        return ActionResult {
            ok: false,
            message: "Modo Jogo ainda não está instalado. Clique em 'Instalar Modo Jogo' primeiro.".to_string(),
            output: String::new(),
            needs_restart: false,
        };
    }
    match run_cmd("bash", &[&script.to_string_lossy()]) {
        Ok(out) => ActionResult {
            ok: true,
            message: "Modo Jogo alternado!".to_string(),
            output: out,
            needs_restart: false,
        },
        Err(e) => ActionResult {
            ok: false,
            message: "Erro ao alternar o Modo Jogo.".to_string(),
            output: e,
            needs_restart: false,
        },
    }
}

#[tauri::command]
fn clear_cache_and_restart() -> ActionResult {
    let cache = home_dir().join(".cache/wescene-renderer");
    let _ = fs::remove_dir_all(&cache);
    match run_cmd("systemctl", &["--user", "restart", "plasma-plasmashell.service"]) {
        Ok(out) => ActionResult {
            ok: true,
            message: "Cache limpo e plasmashell reiniciado!".to_string(),
            output: out,
            needs_restart: false,
        },
        Err(e) => ActionResult {
            ok: false,
            message: "Falha ao reiniciar o plasmashell.".to_string(),
            output: e,
            needs_restart: false,
        },
    }
}

#[tauri::command]
fn open_url(url: String) -> ActionResult {
    if !url.starts_with("https://github.com/") {
        return ActionResult {
            ok: false,
            message: "URL não permitida.".to_string(),
            output: url,
            needs_restart: false,
        };
    }
    match Command::new("xdg-open").arg(&url).spawn() {
        Ok(_) => ActionResult {
            ok: true,
            message: "Link aberto no navegador.".to_string(),
            output: url,
            needs_restart: false,
        },
        Err(e) => ActionResult {
            ok: false,
            message: "Erro ao abrir navegador.".to_string(),
            output: e.to_string(),
            needs_restart: false,
        },
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_system_status,
            check_updates,
            update_repository,
            update_app,
            install_or_update_plugin,
            apply_lc_numeric_fix,
            install_game_mode,
            toggle_game_mode,
            clear_cache_and_restart,
            open_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WE KDE Helper");
}
