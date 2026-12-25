use crate::common::{
    home_dir, repo_dir, restart_plasmashell, run_cmd, shortcut_to_qt_keycodes, ActionResult,
    WE_PLUGIN_ID,
};
use crate::update::update_repository_sync;
use std::fs;
use std::process::Command;

const GAME_MODE_SCRIPT: &str = include_str!("../../../scripts/wallpaper-game-mode.sh");
const AUTO_GAME_SCRIPT: &str = include_str!("../../../scripts/we-kde-autogame.sh");

pub fn set_global_pause_sync(enable: bool) -> ActionResult {
    let filter_bool = if enable { "false" } else { "true" };
    let pause_mode_line = if enable {
        "l[i].writeConfig('PauseMode', 2);"
    } else {
        ""
    };
    let script = format!(
        "var l=desktops();\
         for(var i=0;i<l.length;i++){{\
           l[i].currentConfigGroup=['Wallpaper','{}','General'];\
           l[i].writeConfig('PauseFilterByScreen', {});\
           {}\
           l[i].reloadConfig();\
         }}\
         print('ok');",
        WE_PLUGIN_ID, filter_bool, pause_mode_line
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
        Ok(_) => {
            let _ = restart_plasmashell();
            if enable {
                ActionResult::ok(
                    "Pausa global ativada e Plasma recarregado! Qualquer janela maximizada/tela cheia agora pausa todos os monitores.",
                    "Global fullscreen pause enabled and Plasma reloaded! Any maximized/fullscreen window now pauses all monitors.",
                    format!("PauseFilterByScreen={} applied.", filter_bool),
                )
            } else {
                ActionResult::ok(
                    "Pausa global desativada e Plasma recarregado! Cada monitor agora pausa de forma independente.",
                    "Global fullscreen pause disabled and Plasma reloaded! Each monitor now pauses independently.",
                    format!("PauseFilterByScreen={} applied.", filter_bool),
                )
            }
        }
        Err(e) => ActionResult::err(
            "Erro ao alterar configuração de pausa global via qdbus6.",
            "Failed to change global pause setting via qdbus6.",
            e,
        ),
    }
}

pub fn apply_lc_numeric_fix_sync() -> ActionResult {
    let dir = home_dir().join(".config/systemd/user/plasma-plasmashell.service.d");
    if let Err(e) = fs::create_dir_all(&dir) {
        return ActionResult::err(
            "Erro ao criar diretório systemd do usuário.",
            "Failed to create user systemd drop-in directory.",
            e.to_string(),
        );
    }
    let file = dir.join("lc_numeric.conf");
    if let Err(e) = fs::write(&file, "[Service]\nEnvironment=LC_NUMERIC=C\n") {
        return ActionResult::err(
            "Erro ao gravar lc_numeric.conf.",
            "Failed to write lc_numeric.conf.",
            e.to_string(),
        );
    }
    let _ = run_cmd("systemctl", &["--user", "daemon-reload"]);
    match restart_plasmashell() {
        Ok(out) => ActionResult::ok(
            "Fix LC_NUMERIC=C aplicado e Plasma reiniciado!",
            "LC_NUMERIC=C fix applied and Plasma restarted!",
            out,
        ),
        Err(e) => ActionResult::err(
            "Arquivo criado, mas falhou ao reiniciar o Plasma.",
            "File created, but failed to restart Plasma.",
            e,
        ),
    }
}

pub fn install_game_mode_sync() -> ActionResult {
    let dir = repo_dir();
    if !dir.join("scripts/install-game-mode.sh").exists() {
        let upd = update_repository_sync();
        if !upd.ok {
            return upd;
        }
    }
    let installer = dir.join("scripts/install-game-mode.sh");
    match run_cmd("bash", &[&installer.to_string_lossy()]) {
        Ok(out) => ActionResult::ok(
            "Modo Jogo instalado com atalho Ctrl+Shift+'!",
            "Game Mode installed with Ctrl+Shift+' shortcut!",
            out,
        ),
        Err(e) => ActionResult::err(
            "Erro ao instalar o Modo Jogo.",
            "Failed to install Game Mode.",
            e,
        ),
    }
}

pub fn set_game_mode_shortcut_sync(shortcut: String) -> ActionResult {
    let script_path = home_dir().join(".local/bin/wallpaper-game-mode.sh");
    if !script_path.exists() {
        return ActionResult::err(
            "Instale o Atalho Global do Modo Jogo antes de personalizar as teclas.",
            "Install the Game Mode global shortcut before customizing keys.",
            String::new(),
        );
    }

    let keycodes = match shortcut_to_qt_keycodes(&shortcut) {
        Ok(codes) => codes,
        Err(e) => {
            return ActionResult::err(
                format!("Atalho inválido: {}", e),
                format!("Invalid shortcut: {}", e),
                shortcut,
            );
        }
    };

    let action = "['wallpaper-game-mode.desktop', '_launch', 'Alternar Modo Jogo (Wallpaper)', 'Alternar Modo Jogo (Wallpaper)']";
    let codes_str = format!(
        "[{}]",
        keycodes
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );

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
            "org.kde.KGlobalAccel.doRegister",
            action,
        ],
    );

    match run_cmd(
        "gdbus",
        &[
            "call",
            "--session",
            "--dest",
            "org.kde.kglobalaccel",
            "--object-path",
            "/kglobalaccel",
            "--method",
            "org.kde.KGlobalAccel.setShortcut",
            action,
            &codes_str,
            "6",
        ],
    ) {
        Ok(out) => {
            let display = if shortcut.eq_ignore_ascii_case("default") {
                "Ctrl+Shift+'"
            } else {
                shortcut.as_str()
            };
            ActionResult::ok(
                format!("Atalho do Modo Jogo alterado para {}!", display),
                format!("Game Mode shortcut updated to {}!", display),
                out,
            )
        }
        Err(e) => ActionResult::err(
            "Erro ao registrar novo atalho no kglobalaccel.",
            "Failed to register new shortcut in kglobalaccel.",
            e,
        ),
    }
}

pub fn set_auto_game_mode_sync(enable: bool) -> ActionResult {
    let home = home_dir();
    let bin_dir = home.join(".local/bin");
    let systemd_dir = home.join(".config/systemd/user");
    let gm_script = bin_dir.join("wallpaper-game-mode.sh");
    let auto_script = bin_dir.join("we-kde-autogame.sh");
    let service_file = systemd_dir.join("we-kde-autogame.service");

    if enable {
        if let Err(e) = fs::create_dir_all(&bin_dir) {
            return ActionResult::err(
                "Erro ao criar ~/.local/bin.",
                "Failed to create ~/.local/bin.",
                e.to_string(),
            );
        }
        if let Err(e) = fs::create_dir_all(&systemd_dir) {
            return ActionResult::err(
                "Erro ao criar diretório systemd do usuário.",
                "Failed to create user systemd directory.",
                e.to_string(),
            );
        }

        // Ensure both scripts are installed and executable
        if let Err(e) = fs::write(&gm_script, GAME_MODE_SCRIPT) {
            return ActionResult::err(
                "Erro ao gravar wallpaper-game-mode.sh.",
                "Failed to write wallpaper-game-mode.sh.",
                e.to_string(),
            );
        }
        if let Err(e) = fs::write(&auto_script, AUTO_GAME_SCRIPT) {
            return ActionResult::err(
                "Erro ao gravar we-kde-autogame.sh.",
                "Failed to write we-kde-autogame.sh.",
                e.to_string(),
            );
        }
        let _ = run_cmd("chmod", &["+x", &gm_script.to_string_lossy(), &auto_script.to_string_lossy()]);

        let unit = "[Unit]\n\
                    Description=Wallpaper Engine KDE Auto Game Mode Watcher\n\
                    After=plasma-plasmashell.service\n\
                    \n\
                    [Service]\n\
                    Type=simple\n\
                    ExecStart=%h/.local/bin/we-kde-autogame.sh\n\
                    Restart=on-failure\n\
                    RestartSec=5\n\
                    \n\
                    [Install]\n\
                    WantedBy=default.target\n";
        if let Err(e) = fs::write(&service_file, unit) {
            return ActionResult::err(
                "Erro ao gravar serviço systemd we-kde-autogame.service.",
                "Failed to write we-kde-autogame.service.",
                e.to_string(),
            );
        }

        let _ = run_cmd("systemctl", &["--user", "daemon-reload"]);
        match run_cmd("systemctl", &["--user", "enable", "--now", "we-kde-autogame.service"]) {
            Ok(out) => ActionResult::ok(
                "Modo Jogo Automático ativado! O serviço vai alternar automaticamente ao abrir/fechar jogos (controle manual bloqueado).",
                "Auto Game Mode enabled! The background service will toggle automatically when games start/exit (manual control locked).",
                out,
            ),
            Err(e) => ActionResult::err(
                "Falha ao ativar serviço we-kde-autogame.service.",
                "Failed to enable we-kde-autogame.service.",
                e,
            ),
        }
    } else {
        match run_cmd("systemctl", &["--user", "disable", "--now", "we-kde-autogame.service"]) {
            Ok(out) => ActionResult::ok(
                "Modo Jogo Automático desativado! O controle manual foi desbloqueado.",
                "Auto Game Mode disabled! Manual control is now unlocked.",
                out,
            ),
            Err(e) => {
                // If unit did not exist, treat as disabled
                if !service_file.exists() {
                    ActionResult::ok(
                        "Modo Jogo Automático já está desativado.",
                        "Auto Game Mode is already disabled.",
                        String::new(),
                    )
                } else {
                    ActionResult::err(
                        "Falha ao desativar serviço we-kde-autogame.service.",
                        "Failed to disable we-kde-autogame.service.",
                        e,
                    )
                }
            }
        }
    }
}

pub fn toggle_game_mode_sync() -> ActionResult {
    let script = home_dir().join(".local/bin/wallpaper-game-mode.sh");
    if !script.exists() {
        return ActionResult::err(
            "Modo Jogo ainda não está instalado. Clique em 'Instalar Atalho' primeiro.",
            "Game Mode is not installed yet. Click 'Install Shortcut' first.",
            String::new(),
        );
    }
    match run_cmd("bash", &[&script.to_string_lossy()]) {
        Ok(out) => ActionResult::ok("Modo Jogo alternado!", "Game Mode toggled!", out),
        Err(e) => ActionResult::err(
            "Erro ao alternar o Modo Jogo.",
            "Failed to toggle Game Mode.",
            e,
        ),
    }
}

pub fn clear_cache_and_restart_sync() -> ActionResult {
    let cache = home_dir().join(".cache/wescene-renderer");
    let _ = fs::remove_dir_all(&cache);
    match restart_plasmashell() {
        Ok(out) => ActionResult::ok(
            "Cache limpo e plasmashell reiniciado!",
            "Shader cache cleared and plasmashell restarted!",
            out,
        ),
        Err(e) => ActionResult::err(
            "Falha ao reiniciar o plasmashell.",
            "Failed to restart plasmashell.",
            e,
        ),
    }
}

pub fn open_url_sync(url: String) -> ActionResult {
    if !url.starts_with("https://github.com/") {
        return ActionResult::err("URL não permitida.", "URL not allowed.", url);
    }
    match Command::new("xdg-open").arg(&url).spawn() {
        Ok(_) => ActionResult::ok("Link aberto no navegador.", "Link opened in browser.", url),
        Err(e) => ActionResult::err(
            "Erro ao abrir navegador.",
            "Failed to open browser.",
            e.to_string(),
        ),
    }
}
