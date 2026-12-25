use crate::common::{home_dir, repo_dir, restart_plasmashell, run_cmd, ActionResult, WE_PLUGIN_ID};
use std::fs;

pub fn uninstall_repository_sync() -> ActionResult {
    let dir = repo_dir();
    if !dir.exists() {
        return ActionResult::ok(
            "Repositório local já não existe.",
            "Local repository does not exist.",
            String::new(),
        );
    }
    match fs::remove_dir_all(&dir) {
        Ok(_) => ActionResult::ok(
            "Repositório local removido com sucesso.",
            "Local repository removed successfully.",
            dir.to_string_lossy().to_string(),
        ),
        Err(e) => ActionResult::err(
            "Erro ao remover repositório local.",
            "Failed to remove local repository.",
            e.to_string(),
        ),
    }
}

pub fn uninstall_plugin_sync() -> ActionResult {
    let stale = home_dir().join(format!(".local/share/plasma/wallpapers/{}", WE_PLUGIN_ID));
    if stale.exists() {
        let _ = fs::remove_dir_all(&stale);
    }
    match run_cmd(
        "pkexec",
        &["pacman", "-Rns", "--noconfirm", "wallpaper-engine-kde-plugin"],
    ) {
        Ok(out) => {
            let _ = fs::remove_dir_all(home_dir().join(".cache/wescene-renderer"));
            let _ = restart_plasmashell();
            ActionResult::ok(
                "Plugin KDE desinstalado e Plasma reiniciado!",
                "KDE plugin uninstalled and Plasma restarted!",
                out,
            )
        }
        Err(e) => ActionResult::err(
            "Falha ao desinstalar o plugin via pacman.",
            "Failed to uninstall plugin via pacman.",
            e,
        ),
    }
}

pub fn remove_lc_numeric_fix_sync() -> ActionResult {
    let file = home_dir().join(".config/systemd/user/plasma-plasmashell.service.d/lc_numeric.conf");
    if file.exists() {
        if let Err(e) = fs::remove_file(&file) {
            return ActionResult::err(
                "Erro ao remover lc_numeric.conf.",
                "Failed to remove lc_numeric.conf.",
                e.to_string(),
            );
        }
    }
    let _ = run_cmd("systemctl", &["--user", "daemon-reload"]);
    match restart_plasmashell() {
        Ok(out) => ActionResult::ok(
            "Fix LC_NUMERIC=C removido e Plasma reiniciado!",
            "LC_NUMERIC=C fix removed and Plasma restarted!",
            out,
        ),
        Err(e) => ActionResult::err(
            "Arquivo removido, mas falhou ao reiniciar o Plasma.",
            "File removed, but failed to restart Plasma.",
            e,
        ),
    }
}

pub fn uninstall_game_mode_sync() -> ActionResult {
    let home = home_dir();
    let script = home.join(".local/bin/wallpaper-game-mode.sh");
    let desktop = home.join(".local/share/applications/wallpaper-game-mode.desktop");
    let state_file = home.join(".local/state/we-kde-helper/game-mode-state.txt");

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
    for p in [&script, &desktop, &state_file] {
        if p.exists() {
            let _ = fs::remove_file(p);
        }
    }
    let _ = run_cmd("kbuildsycoca6", &[]);

    ActionResult::ok(
        "Modo Jogo e atalho global removidos com sucesso!",
        "Game Mode and global shortcut removed successfully!",
        "Script, .desktop, state file, and global shortcut unregistered.",
    )
}

pub fn uninstall_all_safe_sync() -> ActionResult {
    let home = home_dir();
    let mut logs: Vec<String> = Vec::new();

    let gm = uninstall_game_mode_sync();
    logs.push(format!("[Game Mode] {}", gm.message));

    let _ = run_cmd("systemctl", &["--user", "disable", "--now", "we-kde-autogame.service"]);
    for p in [
        home.join(".config/systemd/user/we-kde-autogame.service"),
        home.join(".local/bin/we-kde-autogame.sh"),
    ] {
        if p.exists() {
            let _ = fs::remove_file(&p);
        }
    }
    for d in [
        home.join(".config/we-kde-helper"),
        home.join(".local/state/we-kde-helper"),
    ] {
        if d.exists() {
            let _ = fs::remove_dir_all(&d);
        }
    }
    let _ = run_cmd("systemctl", &["--user", "daemon-reload"]);
    logs.push("[Auto Game Mode] Service stopped and removed.".to_string());

    let lc_file = home.join(".config/systemd/user/plasma-plasmashell.service.d/lc_numeric.conf");
    if lc_file.exists() {
        let _ = fs::remove_file(&lc_file);
        let _ = run_cmd("systemctl", &["--user", "daemon-reload"]);
        logs.push("[LC_NUMERIC] Drop-in removed.".to_string());
    }

    let rdir = repo_dir();
    if rdir.exists() {
        let _ = fs::remove_dir_all(&rdir);
        logs.push("[Repository] Local clone removed.".to_string());
    }

    let cache = home.join(".cache/wescene-renderer");
    if cache.exists() {
        let _ = fs::remove_dir_all(&cache);
        logs.push("[Cache] ~/.cache/wescene-renderer cleared.".to_string());
    }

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
    let _ = run_cmd(
        "update-desktop-database",
        &[&home.join(".local/share/applications").to_string_lossy()],
    );
    let _ = run_cmd("kbuildsycoca6", &[]);
    let _ = restart_plasmashell();
    logs.push("[App] Binary, icon, and shortcut removed. Steam wallpapers preserved.".to_string());

    ActionResult::ok_restart(
        "Desinstalação segura concluída! Você já pode fechar esta janela.",
        "Safe uninstall completed! You can close this window now.",
        logs.join("\n"),
    )
}
