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
const ICON_PNG: &[u8] = include_bytes!("../icons/icon.png");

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

fn github_latest_release_tag(repo: &str) -> Result<String, String> {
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

fn git_remote_main_sha() -> Result<String, String> {
    let out = run_cmd("git", &["ls-remote", REPO_URL, "refs/heads/main"])?;
    let sha = out
        .split_whitespace()
        .next()
        .ok_or_else(|| "Empty git ls-remote output".to_string())?;
    Ok(sha.chars().take(7).collect())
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

    // 1. Check repository latest commit via git ls-remote (no GitHub API rate limit)
    let remote_commit = match git_remote_main_sha() {
        Ok(sha) => Some(sha),
        Err(e) => {
            errors.push(format!("Repo check: {}", e));
            None
        }
    };

    let repo_update_available = match (&local_commit, &remote_commit) {
        (Some(loc), Some(rem)) => loc != rem,
        (None, Some(_)) => true,
        _ => false,
    };

    // 2. Check latest App GitHub Release via redirect URL (no GitHub API rate limit)
    let app_repo = format!("{}/{}", REPO_OWNER, REPO_NAME);
    let latest_app_tag = github_latest_release_tag(&app_repo).ok();
    let app_download_url = latest_app_tag.as_ref().map(|tag| {
        format!(
            "https://github.com/{}/{}/releases/download/{}/we-kde-helper",
            REPO_OWNER, REPO_NAME, tag
        )
    });

    let app_update_available = latest_app_tag
        .as_deref()
        .map(|tag| is_newer_version(tag, APP_VERSION))
        .unwrap_or(false);

    // 3. Check latest CaptSilver KDE Plugin release via redirect URL (no API rate limit)
    let latest_plugin_tag = match github_latest_release_tag(PLUGIN_REPO) {
        Ok(tag) => Some(tag),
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
        app_release_notes: None,
        local_commit,
        remote_commit,
        remote_commit_message: None,
        remote_commit_date: None,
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
    let bin_path = home_dir().join(".local/bin/we-kde-helper");
    let tmp_path = home_dir().join(".local/bin/we-kde-helper.new");
    let app_repo = format!("{}/{}", REPO_OWNER, REPO_NAME);

    if let Ok(tag) = github_latest_release_tag(&app_repo) {
        let url = format!(
            "https://github.com/{}/{}/releases/download/{}/we-kde-helper",
            REPO_OWNER, REPO_NAME, tag
        );
        if let Some(parent) = bin_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let tmp_str = tmp_path.to_string_lossy().to_string();
        if run_cmd("curl", &["-fL", "-o", &tmp_str, &url]).is_ok() {
            // Verify SHA-256 checksum if SHA256SUMS.txt is published in the release
            let sums_url = format!(
                "https://github.com/{}/{}/releases/download/{}/SHA256SUMS.txt",
                REPO_OWNER, REPO_NAME, tag
            );
            if let Ok(sums_body) = run_cmd("curl", &["-fsSL", "--max-time", "12", &sums_url]) {
                let expected = sums_body.lines().find_map(|line| {
                    let mut parts = line.split_whitespace();
                    let hash = parts.next()?;
                    let name = parts.next()?;
                    if name == "we-kde-helper" {
                        Some(hash.to_lowercase())
                    } else {
                        None
                    }
                });
                if let Some(exp) = expected {
                    if let Ok(actual_out) = run_cmd("sha256sum", &[&tmp_str]) {
                        let actual = actual_out
                            .split_whitespace()
                            .next()
                            .unwrap_or("")
                            .to_lowercase();
                        if !actual.is_empty() && actual != exp {
                            let _ = fs::remove_file(&tmp_path);
                            return ActionResult {
                                ok: false,
                                message: "Falha na verificação SHA-256 do novo binário. Atualização abortada por segurança.".to_string(),
                                output: format!("Esperado: {}\nObtido: {}", exp, actual),
                                needs_restart: false,
                            };
                        }
                    }
                }
            }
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
                message: format!(
                    "Aplicativo atualizado para {}! Feche e abra novamente para usar a nova versão.",
                    tag
                ),
                output: format!("Baixado de {}", url),
                needs_restart: true,
            };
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
    let tmp_pkg = "/tmp/wallpaper-engine-kde-plugin-latest.pkg.tar.zst";
    let mut downloaded = false;

    // 1. Try direct deterministic download via redirect tag (zero GitHub API rate limit)
    if let Ok(tag) = github_latest_release_tag(PLUGIN_REPO) {
        let ver = tag.trim_start_matches('v');
        let direct_url = format!(
            "https://github.com/{}/releases/download/{}/wallpaper-engine-kde-plugin-{}-1-x86_64.pkg.tar.zst",
            PLUGIN_REPO, tag, ver
        );
        if run_cmd("curl", &["-fL", "-o", tmp_pkg, &direct_url]).is_ok() {
            downloaded = true;
        }
    }

    // 2. Fallback to GitHub API if asset naming ever changes
    if !downloaded {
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

        if let Err(e) = run_cmd("curl", &["-fL", "-o", tmp_pkg, &pkg_url]) {
            return ActionResult {
                ok: false,
                message: "Erro ao baixar o pacote do plugin.".to_string(),
                output: e,
                needs_restart: false,
            };
        }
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
fn uninstall_repository() -> ActionResult {
    let dir = repo_dir();
    if !dir.exists() {
        return ActionResult {
            ok: true,
            message: "Repositório local já não existe.".to_string(),
            output: String::new(),
            needs_restart: false,
        };
    }
    match fs::remove_dir_all(&dir) {
        Ok(_) => ActionResult {
            ok: true,
            message: "Repositório local removido com sucesso.".to_string(),
            output: dir.to_string_lossy().to_string(),
            needs_restart: false,
        },
        Err(e) => ActionResult {
            ok: false,
            message: "Erro ao remover repositório local.".to_string(),
            output: e.to_string(),
            needs_restart: false,
        },
    }
}

#[tauri::command]
fn uninstall_plugin() -> ActionResult {
    let stale = home_dir().join(format!(".local/share/plasma/wallpapers/{}", WE_PLUGIN_ID));
    if stale.exists() {
        let _ = fs::remove_dir_all(&stale);
    }
    match run_cmd("pkexec", &["pacman", "-Rns", "--noconfirm", "wallpaper-engine-kde-plugin"]) {
        Ok(out) => {
            let _ = fs::remove_dir_all(home_dir().join(".cache/wescene-renderer"));
            let _ = run_cmd("systemctl", &["--user", "restart", "plasma-plasmashell.service"]);
            ActionResult {
                ok: true,
                message: "Plugin KDE desinstalado e Plasma reiniciado!".to_string(),
                output: out,
                needs_restart: false,
            }
        }
        Err(e) => ActionResult {
            ok: false,
            message: "Falha ao desinstalar o plugin via pacman.".to_string(),
            output: e,
            needs_restart: false,
        },
    }
}

#[tauri::command]
fn remove_lc_numeric_fix() -> ActionResult {
    let file = home_dir().join(".config/systemd/user/plasma-plasmashell.service.d/lc_numeric.conf");
    if file.exists() {
        if let Err(e) = fs::remove_file(&file) {
            return ActionResult {
                ok: false,
                message: "Erro ao remover lc_numeric.conf.".to_string(),
                output: e.to_string(),
                needs_restart: false,
            };
        }
    }
    let _ = run_cmd("systemctl", &["--user", "daemon-reload"]);
    match run_cmd("systemctl", &["--user", "restart", "plasma-plasmashell.service"]) {
        Ok(out) => ActionResult {
            ok: true,
            message: "Fix LC_NUMERIC=C removido e Plasma reiniciado!".to_string(),
            output: out,
            needs_restart: false,
        },
        Err(e) => ActionResult {
            ok: false,
            message: "Arquivo removido, mas falhou ao reiniciar o Plasma.".to_string(),
            output: e,
            needs_restart: false,
        },
    }
}

#[tauri::command]
fn uninstall_game_mode() -> ActionResult {
    let home = home_dir();
    let script = home.join(".local/bin/wallpaper-game-mode.sh");
    let desktop = home.join(".local/share/applications/wallpaper-game-mode.desktop");

    let _ = run_cmd(
        "gdbus",
        &[
            "call",
            "--session",
            "--dest",
            "org.kde.kglobalaccel",
            "--object-path",
            "/kglobalaccel",
            "--method",
            "org.kde.KGlobalAccel.unregister",
            "wallpaper-game-mode.desktop",
            "_launch",
        ],
    );
    if script.exists() {
        let _ = fs::remove_file(&script);
    }
    if desktop.exists() {
        let _ = fs::remove_file(&desktop);
    }
    let _ = run_cmd("kbuildsycoca6", &[]);

    ActionResult {
        ok: true,
        message: "Modo Jogo e atalho global removidos com sucesso!".to_string(),
        output: "Script, .desktop e atalho global desregistrados.".to_string(),
        needs_restart: false,
    }
}

#[tauri::command]
fn uninstall_all_safe() -> ActionResult {
    let home = home_dir();
    let mut logs: Vec<String> = Vec::new();

    // 1. Remove Game Mode + global shortcut
    let gm = uninstall_game_mode();
    logs.push(format!("[Modo Jogo] {}", gm.message));

    // 2. Remove LC_NUMERIC=C drop-in
    let lc_file = home.join(".config/systemd/user/plasma-plasmashell.service.d/lc_numeric.conf");
    if lc_file.exists() {
        let _ = fs::remove_file(&lc_file);
        let _ = run_cmd("systemctl", &["--user", "daemon-reload"]);
        logs.push("[LC_NUMERIC] Drop-in removido.".to_string());
    }

    // 3. Remove local repo clone
    let rdir = repo_dir();
    if rdir.exists() {
        let _ = fs::remove_dir_all(&rdir);
        logs.push("[Repositório] Cópia local removida.".to_string());
    }

    // 4. Remove shader cache
    let cache = home.join(".cache/wescene-renderer");
    if cache.exists() {
        let _ = fs::remove_dir_all(&cache);
        logs.push("[Cache] ~/.cache/wescene-renderer limpo.".to_string());
    }

    // 5. Remove this app's desktop entry, icons, and binary (safe on Linux while running)
    for p in [
        home.join(".local/share/applications/we-kde-helper.desktop"),
        home.join(".local/share/icons/hicolor/256x256/apps/we-kde-helper.png"),
        home.join(".local/share/pixmaps/we-kde-helper.png"),
        home.join(".local/bin/we-kde-helper"),
    ] {
        if p.exists() {
            let _ = fs::remove_file(&p);
        }
    }
    let _ = run_cmd("update-desktop-database", &[&home.join(".local/share/applications").to_string_lossy()]);
    let _ = run_cmd("kbuildsycoca6", &[]);
    let _ = run_cmd("systemctl", &["--user", "restart", "plasma-plasmashell.service"]);
    logs.push("[App] Binário, ícone e atalho removidos. Wallpapers do Steam preservados.".to_string());

    ActionResult {
        ok: true,
        message: "Desinstalação segura concluída! Você já pode fechar esta janela.".to_string(),
        output: logs.join("\n"),
        needs_restart: true,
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

fn ensure_desktop_shortcut() {
    let home = home_dir();
    let app_dir = home.join(".local/share/applications");
    let desktop_path = app_dir.join("we-kde-helper.desktop");
    if desktop_path.exists() {
        return;
    }

    let icon_dir = home.join(".local/share/icons/hicolor/256x256/apps");
    let pix_dir = home.join(".local/share/pixmaps");
    let icon_path = icon_dir.join("we-kde-helper.png");

    let _ = fs::create_dir_all(&app_dir);
    let _ = fs::create_dir_all(&icon_dir);
    let _ = fs::create_dir_all(&pix_dir);
    let _ = fs::write(&icon_path, ICON_PNG);
    let _ = fs::write(pix_dir.join("we-kde-helper.png"), ICON_PNG);

    let exec_path = env::var("APPIMAGE")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| env::current_exe().ok().map(|p| p.to_string_lossy().to_string()))
        .unwrap_or_else(|| home.join(".local/bin/we-kde-helper").to_string_lossy().to_string());

    let desktop_content = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Wallpaper Engine KDE Helper\n\
         GenericName=Wallpaper Engine KDE Manager\n\
         Comment=Install, optimize, and update Wallpaper Engine on KDE Plasma 6\n\
         Exec={}\n\
         Icon={}\n\
         Terminal=false\n\
         Categories=Utility;Settings;System;\n\
         Keywords=wallpaper;kde;plasma;vram;game mode;\n\
         StartupWMClass=we-kde-helper\n",
        exec_path,
        icon_path.to_string_lossy()
    );
    let _ = fs::write(&desktop_path, desktop_content);
    let _ = run_cmd("update-desktop-database", &[&app_dir.to_string_lossy()]);
    let _ = run_cmd("kbuildsycoca6", &[]);
}

fn main() {
    ensure_desktop_shortcut();
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_system_status,
            check_updates,
            update_repository,
            update_app,
            install_or_update_plugin,
            uninstall_plugin,
            uninstall_repository,
            apply_lc_numeric_fix,
            remove_lc_numeric_fix,
            install_game_mode,
            uninstall_game_mode,
            toggle_game_mode,
            clear_cache_and_restart,
            uninstall_all_safe,
            open_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WE KDE Helper");
}
