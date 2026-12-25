use crate::common::{
    clamp_restore_delay, format_freed_mb, home_dir, is_safe_tmp_filename, median_u64, repo_dir,
    restart_plasmashell, run_cmd, shortcut_to_qt_keycodes, ActionResult, PLASMA_GET_DESKTOPS_JS,
    WE_PLUGIN_ID,
};
use crate::status::{is_game_mode_active, read_gpu_metrics};
use crate::update::update_repository_sync;
use serde::Serialize;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime};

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
        "{}var l=getAllDesktops();\
         for(var i=0;i<l.length;i++){{\
           l[i].currentConfigGroup=['Wallpaper','{}','General'];\
           l[i].writeConfig('PauseFilterByScreen', {});\
           {}\
           l[i].reloadConfig();\
         }}\
         print('ok');",
        PLASMA_GET_DESKTOPS_JS, WE_PLUGIN_ID, filter_bool, pause_mode_line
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
            thread::sleep(Duration::from_millis(500));
            let _ = restart_plasmashell();
            thread::sleep(Duration::from_millis(1200));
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

pub fn apply_gamer_preset_sync(fps: u32, msaa_off: bool) -> ActionResult {
    if !(5..=60).contains(&fps) {
        return ActionResult::err(
            "Valor de FPS inválido (use entre 5 e 60).",
            "Invalid FPS value (use between 5 and 60).",
            fps.to_string(),
        );
    }
    let msaa_mode = if msaa_off { 1 } else { 2 };

    // 1. Apply live via qdbus6 AND collect desktop containment IDs
    let script = format!(
        "{}var l=getAllDesktops();\
         var ids=[];\
         for(var i=0;i<l.length;i++){{\
           ids.push(l[i].id);\
           l[i].currentConfigGroup=['Wallpaper','{}','General'];\
           l[i].writeConfig('Fps', {});\
           l[i].writeConfig('MsaaMode', {});\
           l[i].reloadConfig();\
         }}\
         print(ids.join(','));",
        PLASMA_GET_DESKTOPS_JS, WE_PLUGIN_ID, fps, msaa_mode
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
        Ok(ids_out) => {
            // 2. Also persist explicitly via kwriteconfig6 so KDE Wallpaper Settings always reflects it
            let fps_str = fps.to_string();
            let msaa_str = msaa_mode.to_string();
            for id in ids_out
                .trim()
                .split(',')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
            {
                let _ = run_cmd(
                    "kwriteconfig6",
                    &[
                        "--file",
                        "plasma-org.kde.plasma.desktop-appletsrc",
                        "--group",
                        "Containments",
                        "--group",
                        id,
                        "--group",
                        "Wallpaper",
                        "--group",
                        WE_PLUGIN_ID,
                        "--group",
                        "General",
                        "--key",
                        "Fps",
                        &fps_str,
                    ],
                );
                let _ = run_cmd(
                    "kwriteconfig6",
                    &[
                        "--file",
                        "plasma-org.kde.plasma.desktop-appletsrc",
                        "--group",
                        "Containments",
                        "--group",
                        id,
                        "--group",
                        "Wallpaper",
                        "--group",
                        WE_PLUGIN_ID,
                        "--group",
                        "General",
                        "--key",
                        "MsaaMode",
                        &msaa_str,
                    ],
                );
            }

            thread::sleep(Duration::from_millis(400));
            let _ = restart_plasmashell();
            thread::sleep(Duration::from_millis(1200));
            ActionResult::ok(
                format!(
                    "Otimização Gamer aplicada (FPS={}, MSAA={}) e sincronizada nas configurações do KDE!",
                    fps,
                    if msaa_off { "Desligado" } else { "Ligado" }
                ),
                format!(
                    "Gamer optimization applied (FPS={}, MSAA={}) and synced to KDE Wallpaper Settings!",
                    fps,
                    if msaa_off { "Off" } else { "On" }
                ),
                format!("Fps={}, MsaaMode={} (containments: {})", fps, msaa_mode, ids_out.trim()),
            )
        }
        Err(e) => ActionResult::err(
            "Erro ao aplicar perfil de FPS/MSAA via qdbus6.",
            "Failed to apply FPS/MSAA preset via qdbus6.",
            e,
        ),
    }
}

pub fn save_autogame_settings_sync(
    exceptions: Vec<String>,
    restore_delay_sec: u32,
) -> ActionResult {
    let cfg_dir = home_dir().join(".config/we-kde-helper");
    if let Err(e) = fs::create_dir_all(&cfg_dir) {
        return ActionResult::err(
            "Erro ao criar diretório ~/.config/we-kde-helper.",
            "Failed to create ~/.config/we-kde-helper directory.",
            e.to_string(),
        );
    }

    let delay = clamp_restore_delay(restore_delay_sec);
    let cleaned: Vec<String> = exceptions
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.contains('\n'))
        .collect();

    let ignore_content = if cleaned.is_empty() {
        "# Process names or Steam AppIds ignored by Auto Game Mode (431960 is always ignored)\n"
            .to_string()
    } else {
        format!(
            "# Process names or Steam AppIds ignored by Auto Game Mode (431960 is always ignored)\n{}\n",
            cleaned.join("\n")
        )
    };

    if let Err(e) = fs::write(cfg_dir.join("autogame-ignore.txt"), ignore_content) {
        return ActionResult::err(
            "Erro ao salvar lista de exceções.",
            "Failed to save exceptions list.",
            e.to_string(),
        );
    }
    if let Err(e) = fs::write(cfg_dir.join("autogame-delay.txt"), format!("{}\n", delay)) {
        return ActionResult::err(
            "Erro ao salvar atraso de restauração.",
            "Failed to save restore delay.",
            e.to_string(),
        );
    }

    ActionResult::ok(
        format!(
            "Preferências do Modo Automático salvas (atraso: {}s, exceções: {}).",
            delay,
            cleaned.len()
        ),
        format!(
            "Auto Game Mode settings saved (delay: {}s, exceptions: {}).",
            delay,
            cleaned.len()
        ),
        format!("delay={}s | exceptions={}", delay, cleaned.join(", ")),
    )
}

pub fn restore_game_mode_sync() -> ActionResult {
    let script = home_dir().join(".local/bin/wallpaper-game-mode.sh");
    if !script.exists() {
        return ActionResult::err(
            "Script do Modo Jogo não encontrado.",
            "Game Mode script not found.",
            String::new(),
        );
    }
    match run_cmd("bash", &[&script.to_string_lossy(), "off"]) {
        Ok(out) => ActionResult::ok(
            "Wallpapers restaurados com sucesso!",
            "Wallpapers restored successfully!",
            out,
        ),
        Err(e) => ActionResult::err(
            "Erro ao restaurar wallpapers.",
            "Failed to restore wallpapers.",
            e,
        ),
    }
}

pub fn enable_safe_mode_sync() -> ActionResult {
    let bin_dir = home_dir().join(".local/bin");
    let script = bin_dir.join("wallpaper-game-mode.sh");
    if !script.exists() {
        if let Err(e) = fs::create_dir_all(&bin_dir) {
            return ActionResult::err(
                "Erro ao criar ~/.local/bin.",
                "Failed to create ~/.local/bin.",
                e.to_string(),
            );
        }
        if let Err(e) = fs::write(&script, GAME_MODE_SCRIPT) {
            return ActionResult::err(
                "Erro ao gravar wallpaper-game-mode.sh.",
                "Failed to write wallpaper-game-mode.sh.",
                e.to_string(),
            );
        }
        let _ = run_cmd("chmod", &["+x", &script.to_string_lossy()]);
    }
    match run_cmd("bash", &[&script.to_string_lossy(), "on"]) {
        Ok(out) => ActionResult::ok(
            "Modo Seguro ativado! Seus monitores foram trocados para imagem estática. Troque a cena problemática ou use um wallpaper de Vídeo antes de reativar.",
            "Safe Mode enabled! Your monitors were switched to a static image. Switch to another scene or a Video wallpaper before re-enabling.",
            out,
        ),
        Err(e) => ActionResult::err(
            "Erro ao ativar o Modo Seguro (imagem estática).",
            "Failed to enable Safe Mode (static image).",
            e,
        ),
    }
}

pub fn set_battery_mode_sync(enable: bool) -> ActionResult {
    let cfg_dir = home_dir().join(".config/we-kde-helper");
    if let Err(e) = fs::create_dir_all(&cfg_dir) {
        return ActionResult::err(
            "Erro ao criar ~/.config/we-kde-helper.",
            "Failed to create ~/.config/we-kde-helper.",
            e.to_string(),
        );
    }
    let val = if enable { "1\n" } else { "0\n" };
    if let Err(e) = fs::write(cfg_dir.join("battery-mode.txt"), val) {
        return ActionResult::err(
            "Erro ao salvar configuração do Modo Bateria.",
            "Failed to save Battery Mode setting.",
            e.to_string(),
        );
    }
    if enable {
        let active = run_cmd("systemctl", &["--user", "is-active", "we-kde-autogame.service"])
            .map(|s| s.trim() == "active")
            .unwrap_or(false);
        if !active {
            let start = set_auto_game_mode_sync(true);
            if !start.ok {
                return start;
            }
        }
        ActionResult::ok(
            "Modo Bateria ativado! Fora da tomada, os wallpapers serão pausados automaticamente.",
            "Battery Mode enabled! When unplugged, wallpapers will switch to static automatically.",
            "battery-mode=1",
        )
    } else {
        ActionResult::ok(
            "Modo Bateria desativado.",
            "Battery Mode disabled.",
            "battery-mode=0",
        )
    }
}

pub fn set_minimize_to_tray_sync(enable: bool) -> ActionResult {
    let cfg_dir = home_dir().join(".config/we-kde-helper");
    if let Err(e) = fs::create_dir_all(&cfg_dir) {
        return ActionResult::err(
            "Erro ao criar ~/.config/we-kde-helper.",
            "Failed to create ~/.config/we-kde-helper.",
            e.to_string(),
        );
    }
    let val = if enable { "1\n" } else { "0\n" };
    if let Err(e) = fs::write(cfg_dir.join("minimize-to-tray.txt"), val) {
        return ActionResult::err(
            "Erro ao salvar preferência da bandeja.",
            "Failed to save tray preference.",
            e.to_string(),
        );
    }
    if enable {
        ActionResult::ok(
            "Manter na bandeja ao fechar ativado! Ao clicar no X, o app fica no ícone da bandeja.",
            "Minimize to tray enabled! Closing the window hides it to the system tray.",
            "minimize-to-tray=1",
        )
    } else {
        ActionResult::ok(
            "Manter na bandeja desativado. Ao fechar a janela, o aplicativo encerra completamente (0 MB RAM).",
            "Minimize to tray disabled. Closing the window fully exits the app (0 MB RAM).",
            "minimize-to-tray=0",
        )
    }
}

#[derive(Serialize)]
pub struct VramBenchmarkResult {
    pub ok: bool,
    pub before_mb: u64,
    pub after_mb: u64,
    pub saved_mb: u64,
    pub total_mb: Option<u64>,
    pub pct_of_total_gpu: Option<f64>,
    pub message: String,
    pub message_en: String,
}

struct RestoreWallpapersGuard {
    script: PathBuf,
    armed: bool,
}

impl Drop for RestoreWallpapersGuard {
    fn drop(&mut self) {
        if self.armed {
            let _ = run_cmd("bash", &[&self.script.to_string_lossy(), "off"]);
        }
    }
}

fn sample_vram_median(samples: usize, gap_ms: u64) -> Option<(u64, Option<u64>)> {
    let mut readings = Vec::with_capacity(samples);
    let mut total_mb = None;
    for i in 0..samples {
        let gpu = read_gpu_metrics();
        if total_mb.is_none() {
            total_mb = gpu.vram_total_mb;
        }
        if let Some(used) = gpu.vram_used_mb {
            readings.push(used);
        }
        if i + 1 < samples {
            thread::sleep(Duration::from_millis(gap_ms));
        }
    }
    median_u64(&readings).map(|m| (m, total_mb))
}

pub fn run_vram_benchmark_sync() -> VramBenchmarkResult {
    let err = |pt: &str, en: &str| VramBenchmarkResult {
        ok: false,
        before_mb: 0,
        after_mb: 0,
        saved_mb: 0,
        total_mb: None,
        pct_of_total_gpu: None,
        message: pt.to_string(),
        message_en: en.to_string(),
    };

    let script = home_dir().join(".local/bin/wallpaper-game-mode.sh");
    if !script.exists() {
        return err(
            "Instale o Modo Jogo antes de rodar o teste de VRAM.",
            "Install Game Mode before running the VRAM benchmark.",
        );
    }
    if is_game_mode_active() == Some(true) {
        return err(
            "Desative o Modo Jogo antes de rodar o teste para medir com o Wallpaper Engine ativo.",
            "Disable Game Mode first so the test can measure with Wallpaper Engine active.",
        );
    }

    let Some((before_mb, total_mb)) = sample_vram_median(3, 200) else {
        return err(
            "Sensor de VRAM indisponível nesta GPU (requer AMD sysfs ou nvidia-smi).",
            "VRAM sensor unavailable on this GPU (requires AMD sysfs or nvidia-smi).",
        );
    };

    if run_cmd("bash", &[&script.to_string_lossy(), "on"]).is_err() {
        return err(
            "Falha ao ativar o Modo Jogo temporariamente durante o teste.",
            "Failed to temporarily enable Game Mode during benchmark.",
        );
    }

    // RAII guard ensures wallpapers are ALWAYS restored even if sampling fails
    let mut guard = RestoreWallpapersGuard {
        script: script.clone(),
        armed: true,
    };

    thread::sleep(Duration::from_millis(1800));
    let after_sample = sample_vram_median(3, 200);

    // Explicitly restore wallpapers right away
    let _ = run_cmd("bash", &[&script.to_string_lossy(), "off"]);
    guard.armed = false;

    let Some((after_mb, total_after)) = after_sample else {
        return err(
            "Falha ao ler a VRAM durante o Modo Jogo (seus wallpapers foram restaurados).",
            "Failed to read VRAM during Game Mode (your wallpapers were restored).",
        );
    };

    let total = total_mb.or(total_after);
    let saved_mb = before_mb.saturating_sub(after_mb);
    let pct_of_total_gpu = total
        .filter(|&t| t > 0)
        .map(|t| ((saved_mb as f64 / t as f64) * 1000.0).round() / 10.0);

    if saved_mb >= 10 {
        let state_dir = home_dir().join(".local/state/we-kde-helper");
        let _ = fs::create_dir_all(&state_dir);
        let stamp = run_cmd("date", &["+%Y-%m-%d %H:%M"]).unwrap_or_default();
        let _ = fs::write(
            state_dir.join("last-vram-saved.txt"),
            format!("{}|{}\n", saved_mb, stamp),
        );
    }

    VramBenchmarkResult {
        ok: true,
        before_mb,
        after_mb,
        saved_mb,
        total_mb: total,
        pct_of_total_gpu,
        message: format!(
            "Teste concluído! Antes: {} MB → Modo Jogo: {} MB (Economia: {} MB).",
            before_mb, after_mb, saved_mb
        ),
        message_en: format!(
            "Benchmark complete! Before: {} MB → Game Mode: {} MB (Saved: {} MB).",
            before_mb, after_mb, saved_mb
        ),
    }
}

pub fn get_autogame_logs_sync() -> ActionResult {
    match run_cmd(
        "journalctl",
        &[
            "--user",
            "-u",
            "we-kde-autogame.service",
            "-n",
            "30",
            "--no-pager",
            "-o",
            "short-iso",
        ],
    ) {
        Ok(out) => {
            if out.trim().is_empty() {
                ActionResult::ok(
                    "Nenhum log recente do serviço we-kde-autogame.service.",
                    "No recent logs for we-kde-autogame.service.",
                    String::new(),
                )
            } else {
                ActionResult::ok(
                    "Logs recentes do serviço Modo Jogo Automático:",
                    "Recent Auto Game Mode service logs:",
                    out,
                )
            }
        }
        Err(e) => ActionResult::err(
            "Não foi possível ler os logs do systemd (journalctl).",
            "Failed to read systemd logs (journalctl).",
            e,
        ),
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

fn dir_size_bytes(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.file_type().is_symlink() {
        return 0;
    }
    if meta.is_file() {
        return meta.len();
    }
    if meta.is_dir() {
        let Ok(entries) = fs::read_dir(path) else {
            return 0;
        };
        return entries
            .flatten()
            .map(|e| dir_size_bytes(&e.path()))
            .sum();
    }
    0
}

fn remove_dir_contents_safe(dir: &Path) -> (u64, usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return (0, 0);
    };
    let mut freed: u64 = 0;
    let mut count: usize = 0;
    for entry in entries.flatten() {
        let p = entry.path();
        let Ok(meta) = fs::symlink_metadata(&p) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        let sz = dir_size_bytes(&p);
        let removed = if meta.is_dir() {
            fs::remove_dir_all(&p).is_ok()
        } else if meta.is_file() {
            fs::remove_file(&p).is_ok()
        } else {
            false
        };
        if removed {
            freed = freed.saturating_add(sz);
            count += 1;
        }
    }
    (freed, count)
}

fn current_uid() -> Option<u32> {
    fs::metadata(home_dir()).ok().map(|m| m.uid())
}

fn clean_safe_cache_internal() -> (u64, usize, Vec<String>) {
    let cache_root = home_dir().join(".cache");
    let targets = [
        "wescene-renderer",
        "qmlcache",
        "thumbnails",
        "mesa_shader_cache",
        "mesa_shader_cache_db",
        "nvidia/GLCache",
    ];
    let mut freed: u64 = 0;
    let mut items: usize = 0;
    let mut cleaned_names = Vec::new();

    for rel in targets {
        let dir = cache_root.join(rel);
        if dir.is_dir() {
            let (b, c) = remove_dir_contents_safe(&dir);
            if c > 0 {
                freed = freed.saturating_add(b);
                items += c;
                cleaned_names.push(format!("~/.cache/{} ({})", rel, format_freed_mb(b)));
            }
        }
    }
    (freed, items, cleaned_names)
}

fn clean_safe_temp_internal() -> (u64, usize, Vec<String>) {
    let mut freed: u64 = 0;
    let mut items: usize = 0;
    let mut details = Vec::new();

    // 1. Known WallOff / plugin leftover files
    let known_files = [
        PathBuf::from("/tmp/wallpaper-engine-kde-plugin-latest.pkg.tar.zst"),
        home_dir().join(".local/bin/we-kde-helper.new"),
    ];
    for p in known_files {
        if let Ok(meta) = fs::symlink_metadata(&p) {
            if meta.is_file() {
                let sz = meta.len();
                if fs::remove_file(&p).is_ok() {
                    freed = freed.saturating_add(sz);
                    items += 1;
                    details.push(p.to_string_lossy().to_string());
                }
            }
        }
    }

    // 2. Stale user-owned safe regular files in /tmp (> 24h old, never sockets/hidden/session files)
    if let (Some(uid), Ok(entries)) = (current_uid(), fs::read_dir("/tmp")) {
        let now = SystemTime::now();
        let min_age = Duration::from_secs(24 * 60 * 60);
        let mut stale_count = 0usize;
        let mut stale_bytes = 0u64;

        for entry in entries.flatten() {
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if !is_safe_tmp_filename(&name) {
                continue;
            }
            let Ok(meta) = fs::symlink_metadata(&p) else {
                continue;
            };
            if !meta.is_file() || meta.uid() != uid {
                continue;
            }
            let is_walloff_tmp =
                name.starts_with("we-kde-helper") || name.starts_with("walloff");
            let is_old = meta
                .modified()
                .ok()
                .and_then(|m| now.duration_since(m).ok())
                .map(|age| age >= min_age)
                .unwrap_or(false);
            if !is_walloff_tmp && !is_old {
                continue;
            }
            let sz = meta.len();
            if fs::remove_file(&p).is_ok() {
                freed = freed.saturating_add(sz);
                items += 1;
                stale_count += 1;
                stale_bytes = stale_bytes.saturating_add(sz);
            }
        }
        if stale_count > 0 {
            details.push(format!(
                "/tmp: {} arquivo(s) ({})",
                stale_count,
                format_freed_mb(stale_bytes)
            ));
        }
    }

    (freed, items, details)
}

pub fn clear_safe_cache_sync() -> ActionResult {
    let (freed, items, details) = clean_safe_cache_internal();
    let mb = format_freed_mb(freed);
    if items == 0 {
        return ActionResult::ok(
            "Nenhum arquivo de cache para limpar (tudo já está limpo).",
            "No cache files to clean (already clean).",
            String::new(),
        );
    }
    ActionResult::ok(
        format!("Cache limpo com segurança! {} liberados ({} itens).", mb, items),
        format!("Cache safely cleared! {} freed ({} items).", mb, items),
        details.join("\n"),
    )
}

pub fn clear_safe_temp_sync() -> ActionResult {
    let (freed, items, details) = clean_safe_temp_internal();
    let mb = format_freed_mb(freed);
    if items == 0 {
        return ActionResult::ok(
            "Nenhum arquivo temporário seguro para remover no momento.",
            "No safe temporary files to remove right now.",
            String::new(),
        );
    }
    ActionResult::ok(
        format!(
            "Arquivos temporários limpos com segurança! {} liberados ({} arquivos).",
            mb, items
        ),
        format!(
            "Temporary files safely cleared! {} freed ({} files).",
            mb, items
        ),
        details.join("\n"),
    )
}

pub fn clear_cache_and_temp_sync() -> ActionResult {
    let (c_freed, c_items, mut details) = clean_safe_cache_internal();
    let (t_freed, t_items, t_details) = clean_safe_temp_internal();
    details.extend(t_details);
    let total_freed = c_freed.saturating_add(t_freed);
    let total_items = c_items + t_items;
    let mb = format_freed_mb(total_freed);
    if total_items == 0 {
        return ActionResult::ok(
            "Cache e arquivos temporários já estão limpos!",
            "Cache and temporary files are already clean!",
            String::new(),
        );
    }
    ActionResult::ok(
        format!(
            "Cache e temporários limpos com segurança! {} liberados ({} itens).",
            mb, total_items
        ),
        format!(
            "Cache and temporary files safely cleared! {} freed ({} items).",
            mb, total_items
        ),
        details.join("\n"),
    )
}

pub fn clear_gamer_cache_sync() -> ActionResult {
    let mut freed: u64 = 0;
    let mut items: usize = 0;
    let mut details = Vec::new();

    // 1. Wallpaper Engine shader cache
    let we_cache = home_dir().join(".cache/wescene-renderer");
    if we_cache.is_dir() {
        let (b, c) = remove_dir_contents_safe(&we_cache);
        if c > 0 {
            freed = freed.saturating_add(b);
            items += c;
            details.push(format!("~/.cache/wescene-renderer ({})", format_freed_mb(b)));
        }
    }

    // 2. Last VRAM benchmark / session saved measurement (never touches active game-mode-state.txt or settings)
    let last_vram = home_dir().join(".local/state/we-kde-helper/last-vram-saved.txt");
    if let Ok(meta) = fs::symlink_metadata(&last_vram) {
        if meta.is_file() {
            let sz = meta.len();
            if fs::remove_file(&last_vram).is_ok() {
                freed = freed.saturating_add(sz);
                items += 1;
                details.push("~/.local/state/we-kde-helper/last-vram-saved.txt".to_string());
            }
        }
    }

    // 3. Any WallOff temp files in /tmp
    if let (Some(uid), Ok(entries)) = (current_uid(), fs::read_dir("/tmp")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !(name.starts_with("we-kde-helper") || name.starts_with("walloff")) {
                continue;
            }
            let p = entry.path();
            if let Ok(meta) = fs::symlink_metadata(&p) {
                if meta.is_file() && meta.uid() == uid {
                    let sz = meta.len();
                    if fs::remove_file(&p).is_ok() {
                        freed = freed.saturating_add(sz);
                        items += 1;
                        details.push(p.to_string_lossy().to_string());
                    }
                }
            }
        }
    }

    let mb = format_freed_mb(freed);
    ActionResult::ok(
        format!(
            "Cache e dados temporários da aba Gamer limpos ({} liberados, {} itens + histórico de testes zerado).",
            mb, items
        ),
        format!(
            "Gamer tab cache & test temporary data cleared ({} freed, {} items + benchmark history cleared).",
            mb, items
        ),
        details.join("\n"),
    )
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
