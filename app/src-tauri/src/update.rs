use crate::common::{
    curl_json, git_remote_main_sha, github_latest_release_tag, home_dir, is_newer_version,
    parse_sha256_for_asset, repo_dir, restart_plasmashell, run_cmd, ActionResult, APP_VERSION,
    PLUGIN_REPO, REPO_NAME, REPO_OWNER, REPO_URL, REPO_WEB_URL, WE_PLUGIN_ID,
};
use crate::status::{get_installed_plugin_version, get_local_commit};
use serde::Serialize;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
pub struct UpdateStatus {
    pub app_version: String,
    pub latest_app_tag: Option<String>,
    pub app_update_available: bool,
    pub app_download_url: Option<String>,
    pub app_release_notes: Option<String>,
    pub local_commit: Option<String>,
    pub remote_commit: Option<String>,
    pub remote_commit_message: Option<String>,
    pub remote_commit_date: Option<String>,
    pub repo_update_available: bool,
    pub installed_plugin_version: Option<String>,
    pub latest_plugin_tag: Option<String>,
    pub plugin_update_available: bool,
    pub error: Option<String>,
}

pub fn check_updates_sync() -> UpdateStatus {
    let local_commit = get_local_commit();
    let installed_plugin_version = get_installed_plugin_version();
    let mut errors: Vec<String> = Vec::new();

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

pub fn update_repository_sync() -> ActionResult {
    let dir = repo_dir();
    let dir_str = dir.to_string_lossy().to_string();

    let res = if dir.join(".git").exists() {
        // Protect user edits: refuse to overwrite dirty working tree
        if let Ok(porcelain) = run_cmd("git", &["-C", &dir_str, "status", "--porcelain"]) {
            if !porcelain.trim().is_empty() {
                return ActionResult::err(
                    "Há alterações locais no repositório. Salve ou reverta antes de atualizar para evitar perda de dados.",
                    "Local changes detected in the repository. Save or revert them before updating to avoid data loss.",
                    porcelain,
                );
            }
        }
        run_cmd("git", &["-C", &dir_str, "pull", "--ff-only", "origin", "main"])
    } else {
        if let Some(parent) = dir.parent() {
            let _ = fs::create_dir_all(parent);
        }
        run_cmd("git", &["clone", "--depth=1", REPO_URL, &dir_str])
    };

    match res {
        Ok(out) => {
            let src_script = dir.join("scripts/wallpaper-game-mode.sh");
            let dst_script = home_dir().join(".local/bin/wallpaper-game-mode.sh");
            if src_script.exists() && dst_script.exists() {
                let _ = fs::copy(&src_script, &dst_script);
            }
            ActionResult::ok(
                "Repositório atualizado com sucesso!",
                "Repository updated successfully!",
                out,
            )
        }
        Err(e) => ActionResult::err(
            "Falha ao atualizar o repositório (fast-forward não foi possível ou erro de rede).",
            "Failed to update repository (fast-forward failed or network error).",
            e,
        ),
    }
}

fn verify_sha256_strict(file_path: &Path, sums_body: &str, asset_name: &str) -> Result<String, String> {
    let expected = parse_sha256_for_asset(sums_body, asset_name)
        .ok_or_else(|| format!("Checksum for '{}' not found in SHA256SUMS.txt", asset_name))?;
    let file_str = file_path.to_string_lossy().to_string();
    let actual_out = run_cmd("sha256sum", &[&file_str])
        .map_err(|e| format!("sha256sum failed: {}", e))?;
    let actual = actual_out
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_lowercase();
    if actual.len() != 64 || actual != expected {
        return Err(format!("Expected: {}\nActual: {}", expected, actual));
    }
    Ok(actual)
}

pub fn update_app_sync() -> ActionResult {
    let appimage_env = env::var("APPIMAGE").ok().filter(|s| !s.is_empty());
    let (target_path, is_appimage) = match &appimage_env {
        Some(p) => (PathBuf::from(p), true),
        None => (home_dir().join(".local/bin/we-kde-helper"), false),
    };
    let tmp_path = target_path.with_extension("new");
    let app_repo = format!("{}/{}", REPO_OWNER, REPO_NAME);

    let tag = match github_latest_release_tag(&app_repo) {
        Ok(t) => t,
        Err(e) => {
            return ActionResult::err(
                "Não foi possível consultar a última Release no GitHub.",
                "Could not check the latest GitHub Release.",
                e,
            );
        }
    };

    // Always download SHA256SUMS.txt first (fail-closed)
    let sums_url = format!(
        "https://github.com/{}/{}/releases/download/{}/SHA256SUMS.txt",
        REPO_OWNER, REPO_NAME, tag
    );
    let sums_body = match run_cmd("curl", &["-fsSL", "--max-time", "12", &sums_url]) {
        Ok(b) => b,
        Err(e) => {
            return ActionResult::err(
                "Não foi possível baixar SHA256SUMS.txt da release. Atualização abortada por segurança.",
                "Failed to download SHA256SUMS.txt for this release. Update aborted for security.",
                e,
            );
        }
    };

    // Pick asset name: if running from AppImage, locate the .AppImage entry in SHA256SUMS.txt
    let asset_name = if is_appimage {
        match sums_body.lines().find_map(|line| {
            let name = line.split_whitespace().nth(1)?.trim_start_matches('*');
            if name.ends_with(".AppImage") {
                Some(name.to_string())
            } else {
                None
            }
        }) {
            Some(name) => name,
            None => {
                return ActionResult::err(
                    "Nenhum arquivo .AppImage encontrado em SHA256SUMS.txt desta release.",
                    "No .AppImage asset found in SHA256SUMS.txt for this release.",
                    sums_body,
                );
            }
        }
    } else {
        "we-kde-helper".to_string()
    };

    let url = format!(
        "https://github.com/{}/{}/releases/download/{}/{}",
        REPO_OWNER, REPO_NAME, tag, asset_name
    );

    if let Some(parent) = target_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp_str = tmp_path.to_string_lossy().to_string();
    if let Err(e) = run_cmd("curl", &["-fL", "-o", &tmp_str, &url]) {
        let _ = fs::remove_file(&tmp_path);
        return ActionResult::err(
            "Falha ao baixar o binário da release.",
            "Failed to download release binary.",
            e,
        );
    }

    // Strict fail-closed SHA-256 verification
    let verified_hash = match verify_sha256_strict(&tmp_path, &sums_body, &asset_name) {
        Ok(h) => h,
        Err(e) => {
            let _ = fs::remove_file(&tmp_path);
            return ActionResult::err(
                "Falha na verificação obrigatória de SHA-256. Atualização abortada e arquivo temporário removido.",
                "Mandatory SHA-256 verification failed. Update aborted and temporary file removed.",
                e,
            );
        }
    };

    let _ = run_cmd("chmod", &["+x", &tmp_str]);
    if let Err(e) = fs::rename(&tmp_path, &target_path) {
        let _ = fs::remove_file(&tmp_path);
        return ActionResult::err(
            "Erro ao substituir o executável do aplicativo.",
            "Failed to replace application executable.",
            e.to_string(),
        );
    }

    ActionResult::ok_restart(
        format!(
            "Aplicativo atualizado para {} (SHA-256 verificado)! Feche e abra novamente.",
            tag
        ),
        format!(
            "App updated to {} (SHA-256 verified)! Close and reopen to use the new version.",
            tag
        ),
        format!(
            "Asset: {}\nTarget: {}\nSHA-256: {}",
            asset_name,
            target_path.to_string_lossy(),
            verified_hash
        ),
    )
}

pub fn install_or_update_plugin_sync() -> ActionResult {
    if let Some(pending) = crate::status::check_kconfig_update_warning() {
        return ActionResult::err(
            "Aviso de compatibilidade: há atualização pendente do KDE Frameworks (kconfig). Rode 'sudo pacman -Syu' antes de atualizar o plugin para evitar tela de configurações em branco.",
            "Compatibility warning: KDE Frameworks (kconfig) has a pending update. Run 'sudo pacman -Syu' before updating the plugin to avoid a blank settings screen.",
            pending,
        );
    }

    let tmp_pkg = "/tmp/wallpaper-engine-kde-plugin-latest.pkg.tar.zst";
    let mut downloaded = false;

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

    if !downloaded {
        let url = format!("https://api.github.com/repos/{}/releases/latest", PLUGIN_REPO);
        let val = match curl_json(&url) {
            Ok(v) => v,
            Err(e) => {
                return ActionResult::err(
                    "Falha ao consultar releases do CaptSilver.",
                    "Failed to query CaptSilver releases.",
                    e,
                );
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
            return ActionResult::err(
                "Pacote .pkg.tar.zst não encontrado na última release.",
                "Package .pkg.tar.zst not found in the latest release.",
                format!("{}/releases", REPO_WEB_URL),
            );
        };

        if let Err(e) = run_cmd("curl", &["-fL", "-o", tmp_pkg, &pkg_url]) {
            return ActionResult::err(
                "Erro ao baixar o pacote do plugin.",
                "Failed to download plugin package.",
                e,
            );
        }
    }

    let stale = home_dir().join(format!(".local/share/plasma/wallpapers/{}", WE_PLUGIN_ID));
    if stale.exists() {
        let _ = fs::remove_dir_all(&stale);
    }

    match run_cmd("pkexec", &["pacman", "-U", "--noconfirm", tmp_pkg]) {
        Ok(out) => {
            let _ = fs::remove_dir_all(home_dir().join(".cache/wescene-renderer"));
            let _ = restart_plasmashell();
            ActionResult::ok(
                "Plugin atualizado/instalado e Plasma reiniciado!",
                "KDE plugin installed/updated and Plasma restarted!",
                out,
            )
        }
        Err(e) => ActionResult::err(
            "Falha ao instalar via pacman (verifique se está no Arch/CachyOS atualizado com pacman -Syu).",
            "Failed to install via pacman (ensure you are on up-to-date Arch/CachyOS with pacman -Syu).",
            e,
        ),
    }
}
