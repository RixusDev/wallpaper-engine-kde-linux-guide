const invoke = window.__TAURI__.core.invoke;

const REPO_URL = "https://github.com/RixusDev/wallpaper-engine-kde-linux-guide";
const AUTO_CHECK_MS = 15 * 60 * 1000;

const I18N = {
  pt: {
    subtitle: "Otimizador e Modo Jogo para KDE Plasma 6",
    check_updates: "Verificar",
    tab_home: "Início",
    tab_gamer: "Gamer",
    tab_updates: "Atualizações",
    tab_maintenance: "Manutenção",
    hero_ok_title: "Tudo certo",
    hero_ok_sub: "Plugin KDE ativo e pronto para jogar.",
    hero_setup_title: "Configuração pendente",
    hero_setup_sub: "Siga os passos abaixo para ativar tudo.",
    hero_gm_on_title: "Modo Jogo ativo",
    hero_gm_on_sub: "Wallpapers em imagem estática (VRAM liberada).",
    recovery_title: "Modo Jogo ficou ativo de uma sessão anterior",
    recovery_desc: "Nenhum jogo foi detectado rodando agora.",
    btn_restore_gm: "Restaurar Wallpapers",
    vk_crash_title: "⚠️ Falha Vulkan (VK_ERROR_DEVICE_LOST) detectada no Plasma",
    vk_crash_desc: "Uma cena animada pode estar derrubando sua GPU neste boot. Ative o Modo Seguro e teste outra cena ou um wallpaper de Vídeo.",
    btn_vk_safe_mode: "Modo Seguro (Imagem Estática)",
    home_updates_avail: "Há atualizações disponíveis",
    btn_view_updates: "Ver atualizações",
    onboarding_title: "Primeiros passos",
    onboarding_step1: "Instale o Plugin KDE na aba Atualizações.",
    onboarding_step2: "Instale o atalho do Modo Jogo na aba Manutenção.",
    btn_go: "Ir",
    card_vram_panel: "Monitor de GPU / VRAM",
    home_gm_title: "Modo Jogo",
    home_gm_desc: "Descarrega o Wallpaper Engine para devolver VRAM antes de jogar.",
    gm_locked_badge: "🔒 Controlado pelo Modo Automático",
    btn_home_gm_on: "Ativar Modo Jogo",
    btn_home_gm_off: "Desativar Modo Jogo",
    btn_open_gamer: "Abrir aba Gamer →",
    card_app: "Aplicativo",
    card_plugin: "Plugin KDE",
    card_repo: "Guia e scripts",
    sec_gamer: "Controles Gamer",
    act_auto_gm_title: "Modo Jogo Automático",
    act_auto_gm_desc: "Liga ao abrir jogos (Steam, Proton, Lutris, Heroic, Gamescope) e restaura ao fechar.",
    lbl_advanced: "Avançado (atraso e exceções)",
    lbl_restore_delay: "Atraso para restaurar:",
    lbl_exceptions: "Exceções (AppId ou processo):",
    btn_save_autogame: "Salvar",
    act_gm_toggle_title: "Modo Jogo Manual",
    act_gm_toggle_desc: "Troca instantaneamente entre Wallpaper Engine e imagem estática.",
    act_battery_title: "Modo Bateria (Notebooks)",
    act_battery_desc: "Desliga os wallpapers animados fora da tomada e restaura ao conectar o carregador.",
    act_gp_title: "Pausa Global em Tela Cheia",
    act_gp_desc: "Pausa todos os monitores quando qualquer janela maximiza ou entra em tela cheia.",
    tag_reloads_plasma: "Recarrega Plasma",
    act_preset_title: "Perfil de Otimização (FPS & MSAA)",
    act_preset_desc: "Em GPUs de 8 GB, 30 FPS + MSAA desligado reduz carga sem perder fluidez.",
    fps_scale_hint: "Baixo: 10 • Médio: 15 • Alto: 25 • Ultra: 30",
    lbl_msaa_off: "MSAA Desligado",
    btn_apply_preset: "Aplicar",
    act_bench_title: "Teste de Economia de VRAM",
    act_bench_desc: "Mediana de 3 leituras antes e depois do Modo Jogo (~3s, restaura sozinho).",
    btn_vram_bench: "Testar Economia",
    btn_vram_bench_running: "Medindo (~3s)...",
    btn_copy_bench: "Copiar resultado",
    btn_bench_copied: "Copiado ✓",
    bench_empty_msg: "Você ainda não mediu neste PC. Leva ~3 segundos e restaura seus wallpapers automaticamente.",
    bench_context: "É o espaço de VRAM que volta para o jogo quando o Modo Jogo liga.",
    bench_before: "Com Wallpaper Engine",
    bench_after: "Em Modo Jogo",
    bench_history_title: "Últimas medições",
    bench_lock_auto: "Desative o Modo Jogo Automático temporariamente para rodar o teste.",
    bench_lock_manual: "Desative o Modo Jogo primeiro para medir com o Wallpaper Engine ativo.",
    bench_lock_sensor: "Sensor de VRAM indisponível nesta GPU (requer AMD ou NVIDIA).",
    bench_lock_not_installed: "Instale o atalho do Modo Jogo na aba Manutenção para habilitar o teste.",
    hw_warn_title: "Confirmar configuração pesada",
    btn_hw_confirm: "Aplicar mesmo assim",
    risk_banner_title: "⚠️ Configuração de risco para o seu hardware",
    btn_apply_recommended: "Aplicar Recomendado",
    btn_risk_details: "Ver detalhes",
    btn_risk_details_hide: "Ocultar detalhes",
    risk_col_item: "Configuração",
    risk_col_current: "Como está no seu PC",
    risk_col_rec: "Recomendado",
    sec_updates: "Atualizações",
    btn_update_all: "Atualizar Tudo (Ordem Segura)",
    kconfig_warn_title: "Aviso de compatibilidade do Plugin KDE",
    kconfig_warn_desc: "Há atualização pendente do KDE Frameworks (kconfig). Rode 'sudo pacman -Syu' antes de atualizar o plugin.",
    act_repo_title: "Guia e scripts",
    act_repo_desc: "Scripts do Modo Jogo e documentação local.",
    btn_download_repo: "Baixar",
    btn_update_repo: "Atualizar",
    act_plugin_title: "Plugin KDE (Arch/CachyOS)",
    act_plugin_desc: "Pacote oficial do CaptSilver com limpeza de cópias antigas.",
    btn_install_plugin: "Instalar",
    btn_update_plugin: "Atualizar",
    act_app_title: "Aplicativo (WallOff)",
    act_app_desc: "Baixa a última versão com verificação SHA-256 obrigatória.",
    btn_update_app: "Atualizar App",
    app_uptodate_btn: "Atualizado ✓",
    sec_optional: "Configurações e Manutenção",
    act_lc_title: "Fix LC_NUMERIC=C",
    act_lc_desc: "Corrige chuva, fumaça e partículas aceleradas em idiomas com vírgula decimal (pt_BR, es, etc.).",
    btn_apply_fix: "Aplicar Fix",
    lc_applied_btn: "Aplicado ✓",
    act_gm_install_title: "Atalho Global do Modo Jogo",
    act_gm_install_desc: "Alterna o Modo Jogo pelo teclado sem abrir o aplicativo.",
    shortcut_current_lbl: "Atalho atual:",
    btn_change_shortcut: "Alterar Atalho",
    btn_recording_shortcut: "Pressione as teclas... (Esc cancela)",
    btn_reset_shortcut: "Padrão",
    btn_install_gm: "Instalar Atalho",
    gm_installed_btn: "Instalado ✓",
    act_tray_title: "Manter na Bandeja ao Fechar",
    act_tray_desc: "Quando ligado, o app continua rodando em segundo plano na bandeja do KDE ao fechar a janela. Quando desligado, encerra completamente (0 MB RAM).",
    act_cache_title: "Limpar Cache de Shaders",
    act_cache_desc: "Limpa ~/.cache/wescene-renderer e reinicia o plasmashell.",
    btn_clear_cache: "Limpar e Reiniciar",
    btn_home_clear_cache: "🧹 Limpar e Reiniciar",
    sec_tips: "Recomendações e Dicas",
    tips_badge: "Guia rápido",
    tip1_title: "🎮 GPUs de 8 GB e jogos pesados",
    tip1_desc: "Use 30 FPS + MSAA Desligado na aba Gamer e ative o Modo Jogo Automático para liberar VRAM ao abrir jogos.",
    tip2_title: "🖥️ Setup com 2 monitores",
    tip2_desc: "Ative a Pausa Global em Tela Cheia e evite duas cenas 4K pesadas ao mesmo tempo.",
    tip3_title: "🌍 Efeitos acelerados (pt_BR)",
    tip3_desc: "Se chuva, fumaça ou partículas ficarem rápidas demais, aplique o Fix LC_NUMERIC=C acima.",
    tip4_title: "🚀 Opções de inicialização (Steam)",
    tip4_desc: "Para ativar só em um jogo: ~/.local/bin/wallpaper-game-mode.sh on && %command%; ~/.local/bin/wallpaper-game-mode.sh off",
    log_title: "Log de Execução e Diagnóstico",
    btn_auto_logs: "Log do Automático",
    btn_copy_diag: "Copiar Diagnóstico",
    btn_diag_copied: "Copiado ✓",
    btn_clear_log: "Limpar",
    sec_uninstall: "Desinstalação",
    uninstall_safe_hint: "Wallpapers do Steam nunca são apagados",
    un_group_optional: "Itens opcionais",
    un_group_core: "Plugin principal do sistema",
    un_group_all: "Remoção completa do aplicativo",
    tag_optional: "Opcional",
    tag_core: "Principal",
    btn_remove: "Remover",
    un_repo_title: "Guia e scripts",
    un_repo_desc: "Remove apenas a cópia local em ~/.local/share.",
    un_lc_title: "Fix LC_NUMERIC=C",
    un_lc_desc: "Remove a correção de vírgula decimal do plasmashell.",
    un_gm_title: "Atalho Modo Jogo",
    un_gm_desc: "Remove o script e o atalho global no KDE.",
    un_plugin_title: "Plugin KDE (wallpaper-engine-kde-plugin)",
    un_plugin_desc: "Desinstala o plugin via pacman. Seus wallpapers do Steam continuam intactos.",
    btn_un_plugin: "Desinstalar Plugin",
    act_uninstall_all_title: "Desinstalar Tudo (Seguro)",
    act_uninstall_all_desc: "Remove este app, ícone, atalho, Modo Jogo (manual e automático), fix LC_NUMERIC=C, cache e cópia local.",
    btn_uninstall_all: "Desinstalar Tudo",
    footer_ai: "MIT • RixusDev • Feito com assistência de IA",
    modal_title: "Confirmar Desinstalação Segura",
    modal_body: "Isso vai remover o WallOff (binário, ícone e atalho), o Modo Jogo, o fix LC_NUMERIC=C, o cache de shaders e a cópia local do repositório. Seus wallpapers do Steam NÃO serão apagados.",
    btn_cancel: "Cancelar",
    btn_confirm_uninstall: "Sim, desinstalar tudo",
    not_installed: "Não instalado",
    not_cloned: "Não baixado",
    up_to_date: "Atualizado",
    update_avail: "Disponível",
    vram_unsupported: "Monitor de VRAM disponível para AMD/NVIDIA",
    last_check_prefix: "Última verificação",
  },
  en: {
    subtitle: "Optimizer & Game Mode for KDE Plasma 6",
    check_updates: "Check",
    tab_home: "Home",
    tab_gamer: "Gamer",
    tab_updates: "Updates",
    tab_maintenance: "Maintenance",
    hero_ok_title: "All set",
    hero_ok_sub: "KDE plugin active and ready for gaming.",
    hero_setup_title: "Setup incomplete",
    hero_setup_sub: "Follow the steps below to get started.",
    hero_gm_on_title: "Game Mode active",
    hero_gm_on_sub: "Static wallpapers enabled (VRAM freed).",
    recovery_title: "Game Mode remained active from a previous session",
    recovery_desc: "No running game was detected right now.",
    btn_restore_gm: "Restore Wallpapers",
    vk_crash_title: "⚠️ Vulkan crash (VK_ERROR_DEVICE_LOST) detected in Plasma",
    vk_crash_desc: "An animated Scene wallpaper may be crashing your GPU on this boot. Enable Safe Mode and try another scene or a Video wallpaper.",
    btn_vk_safe_mode: "Safe Mode (Static Image)",
    home_updates_avail: "Updates available",
    btn_view_updates: "View updates",
    onboarding_title: "Getting started",
    onboarding_step1: "Install the KDE Plugin in the Updates tab.",
    onboarding_step2: "Install the Game Mode shortcut in the Maintenance tab.",
    btn_go: "Go",
    card_vram_panel: "GPU / VRAM Monitor",
    home_gm_title: "Game Mode",
    home_gm_desc: "Unloads Wallpaper Engine to give VRAM back before gaming.",
    gm_locked_badge: "🔒 Managed by Auto Mode",
    btn_home_gm_on: "Enable Game Mode",
    btn_home_gm_off: "Disable Game Mode",
    btn_open_gamer: "Open Gamer tab →",
    card_app: "App",
    card_plugin: "KDE Plugin",
    card_repo: "Guide & scripts",
    sec_gamer: "Gamer Controls",
    act_auto_gm_title: "Automatic Game Mode",
    act_auto_gm_desc: "Enables when games launch (Steam, Proton, Lutris, Heroic, Gamescope) and restores on exit.",
    lbl_advanced: "Advanced (delay & exceptions)",
    lbl_restore_delay: "Restore delay:",
    lbl_exceptions: "Exceptions (AppId or process):",
    btn_save_autogame: "Save",
    act_gm_toggle_title: "Manual Game Mode",
    act_gm_toggle_desc: "Instantly toggles between Wallpaper Engine and your static image.",
    act_battery_title: "Battery Mode (Laptops)",
    act_battery_desc: "Switches to static wallpapers on battery and restores when plugged in.",
    act_gp_title: "Global Fullscreen Pause",
    act_gp_desc: "Pauses all monitors whenever any window is maximized or fullscreen.",
    tag_reloads_plasma: "Reloads Plasma",
    act_preset_title: "Optimization Preset (FPS & MSAA)",
    act_preset_desc: "On 8 GB GPUs, 30 FPS + MSAA Off lowers GPU load while staying smooth.",
    fps_scale_hint: "Low: 10 • Medium: 15 • High: 25 • Ultra High: 30",
    lbl_msaa_off: "MSAA Off",
    btn_apply_preset: "Apply",
    act_bench_title: "VRAM Savings Benchmark",
    act_bench_desc: "Median of 3 readings before and after Game Mode (~3s, auto-restores).",
    btn_vram_bench: "Run VRAM Test",
    btn_vram_bench_running: "Measuring (~3s)...",
    btn_copy_bench: "Copy result",
    btn_bench_copied: "Copied ✓",
    bench_empty_msg: "You haven't measured on this PC yet. Takes ~3 seconds and restores your wallpapers automatically.",
    bench_context: "That's the VRAM space returned to your game when Game Mode turns on.",
    bench_before: "With Wallpaper Engine",
    bench_after: "In Game Mode",
    bench_history_title: "Recent measurements",
    bench_lock_auto: "Temporarily disable Auto Game Mode to run the VRAM test.",
    bench_lock_manual: "Disable Game Mode first so the test can measure with Wallpaper Engine active.",
    bench_lock_sensor: "VRAM sensor unavailable on this GPU (requires AMD or NVIDIA).",
    bench_lock_not_installed: "Install the Game Mode shortcut in Maintenance to enable this test.",
    hw_warn_title: "Confirm heavy configuration",
    btn_hw_confirm: "Apply anyway",
    risk_banner_title: "⚠️ Risky configuration for your hardware",
    btn_apply_recommended: "Apply Recommended",
    btn_risk_details: "View details",
    btn_risk_details_hide: "Hide details",
    risk_col_item: "Setting",
    risk_col_current: "Your PC right now",
    risk_col_rec: "Recommended",
    sec_updates: "Updates",
    btn_update_all: "Update All (Safe Order)",
    kconfig_warn_title: "KDE Plugin Compatibility Warning",
    kconfig_warn_desc: "KDE Frameworks (kconfig) has a pending update. Run 'sudo pacman -Syu' before updating the plugin.",
    act_repo_title: "Guide & scripts",
    act_repo_desc: "Local Game Mode scripts and documentation.",
    btn_download_repo: "Download",
    btn_update_repo: "Update",
    act_plugin_title: "KDE Plugin (Arch/CachyOS)",
    act_plugin_desc: "Official CaptSilver package with stale local copy cleanup.",
    btn_install_plugin: "Install",
    btn_update_plugin: "Update",
    act_app_title: "Application (WallOff)",
    act_app_desc: "Downloads the latest release with mandatory SHA-256 verification.",
    btn_update_app: "Update App",
    app_uptodate_btn: "Up to date ✓",
    sec_optional: "Settings & Maintenance",
    act_lc_title: "LC_NUMERIC=C Fix",
    act_lc_desc: "Fixes sped-up rain, smoke, and particles on comma-decimal locales (pt_BR, es, de_DE).",
    btn_apply_fix: "Apply Fix",
    lc_applied_btn: "Applied ✓",
    act_gm_install_title: "Global Game Mode Shortcut",
    act_gm_install_desc: "Toggle Game Mode from your keyboard without opening the app.",
    shortcut_current_lbl: "Current shortcut:",
    btn_change_shortcut: "Change Shortcut",
    btn_recording_shortcut: "Press keys... (Esc cancels)",
    btn_reset_shortcut: "Default",
    btn_install_gm: "Install Shortcut",
    gm_installed_btn: "Installed ✓",
    act_tray_title: "Minimize to System Tray on Close",
    act_tray_desc: "When ON, the app stays running in the background in the KDE system tray when closed. When OFF, it exits completely (0 MB RAM).",
    act_cache_title: "Clear Shader Cache",
    act_cache_desc: "Clears ~/.cache/wescene-renderer and restarts plasmashell.",
    btn_clear_cache: "Clear & Restart",
    btn_home_clear_cache: "🧹 Clear & Restart",
    sec_tips: "Recommendations & Tips",
    tips_badge: "Quick guide",
    tip1_title: "🎮 8 GB GPUs & heavy games",
    tip1_desc: "Use 30 FPS + MSAA Off in the Gamer tab and enable Auto Game Mode to free VRAM when games launch.",
    tip2_title: "🖥️ Dual-monitor setups",
    tip2_desc: "Enable Global Fullscreen Pause and avoid two heavy 4K scenes simultaneously.",
    tip3_title: "🌍 Sped-up effects (comma locales)",
    tip3_desc: "If rain, smoke, or particles run too fast, apply the LC_NUMERIC=C Fix above.",
    tip4_title: "🚀 Steam Launch Options",
    tip4_desc: "For a single game: ~/.local/bin/wallpaper-game-mode.sh on && %command%; ~/.local/bin/wallpaper-game-mode.sh off",
    log_title: "Activity Log & Diagnostics",
    btn_auto_logs: "Auto Service Logs",
    btn_copy_diag: "Copy Diagnostics",
    btn_diag_copied: "Copied ✓",
    btn_clear_log: "Clear",
    sec_uninstall: "Uninstall",
    uninstall_safe_hint: "Steam wallpapers are never deleted",
    un_group_optional: "Optional items",
    un_group_core: "Core system plugin",
    un_group_all: "Complete app removal",
    tag_optional: "Optional",
    tag_core: "Core",
    btn_remove: "Remove",
    un_repo_title: "Guide & scripts",
    un_repo_desc: "Removes only the local clone in ~/.local/share.",
    un_lc_title: "LC_NUMERIC=C Fix",
    un_lc_desc: "Removes the comma-decimal locale fix from plasmashell.",
    un_gm_title: "Game Mode Shortcut",
    un_gm_desc: "Removes the toggle script and global KDE shortcut.",
    un_plugin_title: "KDE Plugin (wallpaper-engine-kde-plugin)",
    un_plugin_desc: "Uninstalls the plugin via pacman. Your Steam wallpapers remain untouched.",
    btn_un_plugin: "Uninstall Plugin",
    act_uninstall_all_title: "Uninstall Everything (Safe)",
    act_uninstall_all_desc: "Removes this app, icon, shortcut, Game Mode (manual & auto), LC_NUMERIC=C fix, cache, and local repo.",
    btn_uninstall_all: "Uninstall All",
    footer_ai: "MIT • RixusDev • Built with AI assistance",
    modal_title: "Confirm Safe Uninstall",
    modal_body: "This will remove WallOff (binary, icon, shortcut), Game Mode, LC_NUMERIC=C fix, shader cache, and the local repo clone. Your Steam wallpapers will NOT be deleted.",
    btn_cancel: "Cancel",
    btn_confirm_uninstall: "Yes, uninstall all",
    not_installed: "Not installed",
    not_cloned: "Not downloaded",
    up_to_date: "Up to date",
    update_avail: "Available",
    vram_unsupported: "VRAM monitor available on AMD/NVIDIA",
    last_check_prefix: "Last check",
  },
  es: {
    subtitle: "Optimizador y Modo Juego para KDE Plasma 6",
    check_updates: "Comprobar",
    tab_home: "Inicio",
    tab_gamer: "Gamer",
    tab_updates: "Actualizaciones",
    tab_maintenance: "Mantenimiento",
    hero_ok_title: "Todo listo",
    hero_ok_sub: "Plugin KDE activo y listo para jugar.",
    hero_setup_title: "Configuración pendiente",
    hero_setup_sub: "Sigue los pasos abajo para empezar.",
    hero_gm_on_title: "Modo Juego activo",
    hero_gm_on_sub: "Fondos estáticos activos (VRAM liberada).",
    recovery_title: "El Modo Juego quedó activo de una sesión anterior",
    recovery_desc: "No se detectó ningún juego ejecutándose ahora.",
    btn_restore_gm: "Restaurar Fondos",
    vk_crash_title: "⚠️ Fallo Vulkan (VK_ERROR_DEVICE_LOST) detectado en Plasma",
    vk_crash_desc: "Una escena animada puede estar bloqueando tu GPU en este arranque. Activa el Modo Seguro y prueba otra escena o un fondo de Vídeo.",
    btn_vk_safe_mode: "Modo Seguro (Imagen Estática)",
    home_updates_avail: "Hay actualizaciones disponibles",
    btn_view_updates: "Ver actualizaciones",
    onboarding_title: "Primeros pasos",
    onboarding_step1: "Instala el Plugin KDE en la pestaña Actualizaciones.",
    onboarding_step2: "Instala el atajo del Modo Juego en Mantenimiento.",
    btn_go: "Ir",
    card_vram_panel: "Monitor de GPU / VRAM",
    home_gm_title: "Modo Juego",
    home_gm_desc: "Descarga Wallpaper Engine para devolver VRAM antes de jugar.",
    gm_locked_badge: "🔒 Controlado por Modo Automático",
    btn_home_gm_on: "Activar Modo Juego",
    btn_home_gm_off: "Desactivar Modo Juego",
    btn_open_gamer: "Abrir pestaña Gamer →",
    card_app: "App",
    card_plugin: "Plugin KDE",
    card_repo: "Guía y scripts",
    sec_gamer: "Controles Gamer",
    act_auto_gm_title: "Modo Juego Automático",
    act_auto_gm_desc: "Se activa al abrir juegos (Steam, Proton, Lutris, Heroic, Gamescope) y restaura al cerrar.",
    lbl_advanced: "Avanzado (retraso y excepciones)",
    lbl_restore_delay: "Retraso para restaurar:",
    lbl_exceptions: "Excepciones (AppId o proceso):",
    btn_save_autogame: "Guardar",
    act_gm_toggle_title: "Modo Juego Manual",
    act_gm_toggle_desc: "Alterna al instante entre Wallpaper Engine y tu imagen estática.",
    act_battery_title: "Modo Batería (Portátiles)",
    act_battery_desc: "Cambia a fondo estático con batería y lo restaura al conectar el cargador.",
    act_gp_title: "Pausa Global en Pantalla Completa",
    act_gp_desc: "Pausa todos los monitores cuando cualquier ventana se maximiza o entra en pantalla completa.",
    tag_reloads_plasma: "Recarga Plasma",
    act_preset_title: "Perfil de Optimización (FPS y MSAA)",
    act_preset_desc: "En GPUs de 8 GB, 30 FPS + MSAA desactivado reduce carga manteniendo fluidez.",
    fps_scale_hint: "Bajo: 10 • Medio: 15 • Alto: 25 • Ultra: 30",
    lbl_msaa_off: "MSAA Desactivado",
    btn_apply_preset: "Aplicar",
    act_bench_title: "Prueba de Ahorro de VRAM",
    act_bench_desc: "Mediana de 3 lecturas antes y después del Modo Juego (~3s, restaura solo).",
    btn_vram_bench: "Probar Ahorro",
    btn_vram_bench_running: "Midiendo (~3s)...",
    btn_copy_bench: "Copiar resultado",
    btn_bench_copied: "Copiado ✓",
    bench_empty_msg: "Aún no has medido en este PC. Tarda ~3 segundos y restaura tus fondos automáticamente.",
    bench_context: "Es el espacio de VRAM que vuelve para tu juego cuando el Modo Juego se activa.",
    bench_before: "Con Wallpaper Engine",
    bench_after: "En Modo Juego",
    bench_history_title: "Últimas mediciones",
    bench_lock_auto: "Desactiva temporalmente el Modo Juego Automático para ejecutar la prueba.",
    bench_lock_manual: "Desactiva el Modo Juego primero para medir con Wallpaper Engine activo.",
    bench_lock_sensor: "Sensor de VRAM no disponible en esta GPU (requiere AMD o NVIDIA).",
    bench_lock_not_installed: "Instala el atajo del Modo Juego en Mantenimiento para habilitar la prueba.",
    hw_warn_title: "Confirmar configuración exigente",
    btn_hw_confirm: "Aplicar de todos modos",
    risk_banner_title: "⚠️ Configuración de riesgo para tu hardware",
    btn_apply_recommended: "Aplicar Recomendado",
    btn_risk_details: "Ver detalles",
    btn_risk_details_hide: "Ocultar detalles",
    risk_col_item: "Ajuste",
    risk_col_current: "Como está en tu PC",
    risk_col_rec: "Recomendado",
    sec_updates: "Actualizaciones",
    btn_update_all: "Actualizar Todo (Orden Seguro)",
    kconfig_warn_title: "Aviso de compatibilidad del Plugin KDE",
    kconfig_warn_desc: "Hay una actualización pendiente de KDE Frameworks (kconfig). Ejecuta 'sudo pacman -Syu' antes de actualizar el plugin.",
    act_repo_title: "Guía y scripts",
    act_repo_desc: "Scripts locales del Modo Juego y documentación.",
    btn_download_repo: "Descargar",
    btn_update_repo: "Actualizar",
    act_plugin_title: "Plugin KDE (Arch/CachyOS)",
    act_plugin_desc: "Paquete oficial de CaptSilver con limpieza de copias antiguas.",
    btn_install_plugin: "Instalar",
    btn_update_plugin: "Actualizar",
    act_app_title: "Aplicación (WallOff)",
    act_app_desc: "Descarga la última versión con verificación SHA-256 obligatoria.",
    btn_update_app: "Actualizar App",
    app_uptodate_btn: "Actualizado ✓",
    sec_optional: "Configuración y Mantenimiento",
    act_lc_title: "Fix LC_NUMERIC=C",
    act_lc_desc: "Corrige lluvia, humo y partículas aceleradas en idiomas con coma decimal (es, pt_BR, etc.).",
    btn_apply_fix: "Aplicar Fix",
    lc_applied_btn: "Aplicado ✓",
    act_gm_install_title: "Atajo Global del Modo Juego",
    act_gm_install_desc: "Alterna el Modo Juego desde el teclado sin abrir la aplicación.",
    shortcut_current_lbl: "Atajo actual:",
    btn_change_shortcut: "Cambiar Atajo",
    btn_recording_shortcut: "Pulsa las teclas... (Esc cancela)",
    btn_reset_shortcut: "Por defecto",
    btn_install_gm: "Instalar Atajo",
    gm_installed_btn: "Instalado ✓",
    act_tray_title: "Minimizar a la Bandeja al Cerrar",
    act_tray_desc: "Cuando está activado, la app sigue en segundo plano en la bandeja de KDE al cerrar la ventana. Cuando está desactivado, se cierra por completo (0 MB RAM).",
    act_cache_title: "Limpiar Caché de Shaders",
    act_cache_desc: "Limpia ~/.cache/wescene-renderer y reinicia plasmashell.",
    btn_clear_cache: "Limpiar y Reiniciar",
    btn_home_clear_cache: "🧹 Limpiar y Reiniciar",
    sec_tips: "Recomendaciones y Consejos",
    tips_badge: "Guía rápida",
    tip1_title: "🎮 GPUs de 8 GB y juegos exigentes",
    tip1_desc: "Usa 30 FPS + MSAA Desactivado en la pestaña Gamer y activa el Modo Juego Automático.",
    tip2_title: "🖥️ Configuración de 2 monitores",
    tip2_desc: "Activa la Pausa Global en Pantalla Completa y evita dos escenas 4K pesadas a la vez.",
    tip3_title: "🌍 Efectos acelerados (coma decimal)",
    tip3_desc: "Si la lluvia, humo o partículas van rápido, aplica el Fix LC_NUMERIC=C arriba.",
    tip4_title: "🚀 Opciones de lanzamiento (Steam)",
    tip4_desc: "Para un solo juego: ~/.local/bin/wallpaper-game-mode.sh on && %command%; ~/.local/bin/wallpaper-game-mode.sh off",
    log_title: "Registro de Actividad y Diagnóstico",
    btn_auto_logs: "Log del Automático",
    btn_copy_diag: "Copiar Diagnóstico",
    btn_diag_copied: "Copiado ✓",
    btn_clear_log: "Limpiar",
    sec_uninstall: "Desinstalación",
    uninstall_safe_hint: "Los fondos de Steam nunca se borran",
    un_group_optional: "Elementos opcionales",
    un_group_core: "Plugin principal del sistema",
    un_group_all: "Eliminación completa de la aplicación",
    tag_optional: "Opcional",
    tag_core: "Principal",
    btn_remove: "Eliminar",
    un_repo_title: "Guía y scripts",
    un_repo_desc: "Elimina solo la copia local en ~/.local/share.",
    un_lc_title: "Fix LC_NUMERIC=C",
    un_lc_desc: "Elimina la corrección de coma decimal de plasmashell.",
    un_gm_title: "Atajo Modo Juego",
    un_gm_desc: "Elimina el script y el atajo global en KDE.",
    un_plugin_title: "Plugin KDE (wallpaper-engine-kde-plugin)",
    un_plugin_desc: "Desinstala el plugin vía pacman. Tus fondos de Steam permanecen intactos.",
    btn_un_plugin: "Desinstalar Plugin",
    act_uninstall_all_title: "Desinstalar Todo (Seguro)",
    act_uninstall_all_desc: "Elimina esta app, icono, acceso directo, Modo Juego (manual y automático), fix LC_NUMERIC=C, caché y copia local.",
    btn_uninstall_all: "Desinstalar Todo",
    footer_ai: "MIT • RixusDev • Creado con asistencia de IA",
    modal_title: "Confirmar Desinstalación Segura",
    modal_body: "Esto eliminará WallOff (binario, icono y acceso directo), Modo Juego, fix LC_NUMERIC=C, caché de shaders y la copia local del repositorio. Tus fondos de Steam NO se borrarán.",
    btn_cancel: "Cancelar",
    btn_confirm_uninstall: "Sí, desinstalar todo",
    not_installed: "No instalado",
    not_cloned: "No descargado",
    up_to_date: "Actualizado",
    update_avail: "Disponible",
    vram_unsupported: "Monitor de VRAM disponible en AMD/NVIDIA",
    last_check_prefix: "Última comprobación",
  },
};

function detectInitialLang() {
  try {
    const saved = localStorage.getItem("we_kde_lang");
    if (saved === "pt" || saved === "en" || saved === "es") return saved;
  } catch (_) {}
  const nav = (navigator.language || "en").toLowerCase();
  if (nav.startsWith("pt")) return "pt";
  if (nav.startsWith("es")) return "es";
  return "en";
}

let lang = detectInitialLang();
let lastStatus = null;
let lastUpdates = null;
let lastCheckTime = null;
let lastBench = null;
let lastKnownGmActive = false;
let isBusy = false;
let isRecordingShortcut = false;
let selectedFps = 30;
let autogameInputsHydrated = false;

function t(key) {
  return (I18N[lang] && I18N[lang][key]) || I18N.en[key] || key;
}

function actionMsg(res) {
  if (!res) return "";
  return lang === "pt" ? res.message : (res.message_en || res.message);
}

/* Tab Switching */
function switchTab(tabId) {
  document.querySelectorAll(".tab-btn").forEach((b) => {
    const active = b.dataset.tab === tabId;
    b.classList.toggle("active", active);
    b.setAttribute("aria-selected", active ? "true" : "false");
  });
  document.querySelectorAll(".tab-panel").forEach((p) => {
    p.classList.toggle("active", p.id === `tab-${tabId}`);
  });
}

document.querySelectorAll(".tab-btn").forEach((btn) => {
  btn.addEventListener("click", () => switchTab(btn.dataset.tab));
});
document.querySelectorAll("[data-goto-tab]").forEach((btn) => {
  btn.addEventListener("click", () => switchTab(btn.dataset.gotoTab));
});
document.getElementById("btn-go-updates").addEventListener("click", () => switchTab("updates"));

/* Benchmark History (localStorage) */
function loadBenchHistory() {
  try {
    return JSON.parse(localStorage.getItem("we_kde_bench_history") || "[]");
  } catch (_) {
    return [];
  }
}

function saveBenchHistory(entry) {
  const list = loadBenchHistory();
  list.unshift(entry);
  try {
    localStorage.setItem("we_kde_bench_history", JSON.stringify(list.slice(0, 5)));
  } catch (_) {}
}

function fmtGb(mb, decimals = 2) {
  return `${(mb / 1024).toFixed(decimals)} GB`;
}

function fmtMbWithGb(mb) {
  return `${mb} MB (${fmtGb(mb, 2)})`;
}

function snapFpsValue(raw) {
  const snaps = [10, 15, 24, 25, 30, 60];
  for (const s of snaps) {
    if (Math.abs(raw - s) <= 1) return s;
  }
  return raw;
}

function renderBenchVisual(res) {
  if (!res || !res.ok) return;
  lastBench = res;
  document.getElementById("bench-empty").classList.add("hidden");
  document.getElementById("bench-result").classList.remove("hidden");
  document.getElementById("btn-copy-bench").classList.remove("hidden");

  const unitWord = lang === "pt" ? "liberados" : lang === "es" ? "liberados" : "freed";
  document.getElementById("bench-hero-value").textContent = `${res.saved_mb} MB ${unitWord} (${fmtGb(res.saved_mb, 2)})`;

  const subEl = document.getElementById("bench-hero-sub");
  if (res.pct_of_total_gpu !== null && res.pct_of_total_gpu !== undefined && res.total_mb) {
    const totalGb = (res.total_mb / 1024).toFixed(0);
    subEl.textContent =
      lang === "pt"
        ? `${res.pct_of_total_gpu}% da sua GPU de ${totalGb} GB`
        : lang === "es"
          ? `${res.pct_of_total_gpu}% de tu GPU de ${totalGb} GB`
          : `${res.pct_of_total_gpu}% of your ${totalGb} GB GPU`;
  } else {
    subEl.textContent = "";
  }

  document.getElementById("bench-val-before").textContent = fmtMbWithGb(res.before_mb);
  document.getElementById("bench-val-after").textContent = fmtMbWithGb(res.after_mb);

  const maxVal = Math.max(res.before_mb, res.after_mb, 1);
  const afterPct = Math.round((res.after_mb / maxVal) * 100);
  const freedPct = Math.max(0, 100 - afterPct);
  document.getElementById("bench-bar-before").style.width = "100%";
  document.getElementById("bench-bar-after").style.width = `${afterPct}%`;
  document.getElementById("bench-bar-freed").style.width = `${freedPct}%`;

  const hist = loadBenchHistory();
  const histBox = document.getElementById("bench-history-box");
  const histList = document.getElementById("bench-history-list");
  if (hist.length > 0) {
    histBox.classList.remove("hidden");
    histList.innerHTML = "";
    hist.forEach((h) => {
      const li = document.createElement("li");
      li.textContent = `${h.at}: ${h.before_mb} MB → ${h.after_mb} MB (-${h.saved_mb} MB)`;
      histList.appendChild(li);
    });
  } else {
    histBox.classList.add("hidden");
  }
}

function updateFooterAutoCheck() {
  const el = document.getElementById("footer-auto-check");
  el.textContent = lastCheckTime
    ? `${t("last_check_prefix")}: ${lastCheckTime} • auto 15 min`
    : "Auto-check: 15 min";
}

function getPendingUpdatesList() {
  if (!lastUpdates) return [];
  const items = [];
  if (lastUpdates.repo_update_available) items.push("repo");
  if (lastUpdates.plugin_update_available) items.push("plugin");
  if (lastUpdates.app_update_available) items.push("app");
  return items;
}

function getRecommendedProfile(st) {
  if (!st) return null;
  const totalMb = st.vram_total_mb;
  const monitors = st.monitor_count || 1;
  // >= 12 GB VRAM: plenty of headroom, no warning
  if (totalMb !== null && totalMb >= 11500) {
    return { maxFps: 60, recFps: 30, requireMsaaOff: false, totalMb, monitors, vendor: st.gpu_vendor || "GPU" };
  }
  // <= 6 GB VRAM or iGPU
  if (totalMb === null || totalMb <= 6500) {
    return { maxFps: 25, recFps: 25, requireMsaaOff: true, totalMb, monitors, vendor: st.gpu_vendor || "GPU" };
  }
  // 8 GB VRAM
  return { maxFps: 30, recFps: 30, requireMsaaOff: true, totalMb, monitors, vendor: st.gpu_vendor || "GPU" };
}

function renderAppliedRiskBanner() {
  const box = document.getElementById("preset-risk-bar");
  if (!lastStatus || !lastStatus.plugin_version) {
    box.classList.add("hidden");
    return;
  }
  const rec = getRecommendedProfile(lastStatus);
  if (!rec) {
    box.classList.add("hidden");
    return;
  }

  const curFps = lastStatus.wallpaper_fps;
  const curMsaaOff = lastStatus.wallpaper_msaa_off;
  const fpsTooHigh = curFps !== null && curFps !== undefined && curFps > rec.maxFps;
  const msaaRisky = rec.requireMsaaOff && curMsaaOff === false;

  if (!fpsTooHigh && !msaaRisky) {
    box.classList.add("hidden");
    return;
  }

  box.classList.remove("hidden");
  const vramLabel = rec.totalMb ? `${(rec.totalMb / 1024).toFixed(1)} GB VRAM` : "iGPU / VRAM ≤ 4 GB";
  const monWord = rec.monitors === 1 ? "monitor" : (lang === "en" ? "monitors" : "monitores");
  document.getElementById("risk-banner-sub").textContent = `${rec.vendor} • ${vramLabel} • ${rec.monitors} ${monWord}`;

  const tbody = document.getElementById("risk-details-body");
  tbody.innerHTML = "";

  const addRow = (name, curVal, recVal, isBad) => {
    const tr = document.createElement("tr");
    const td1 = document.createElement("td");
    td1.textContent = name;
    const td2 = document.createElement("td");
    td2.textContent = curVal;
    td2.className = isBad ? "risk-val-bad" : "risk-val-ok";
    const td3 = document.createElement("td");
    td3.textContent = recVal;
    td3.className = "risk-val-ok";
    tr.append(td1, td2, td3);
    tbody.appendChild(tr);
  };

  const msaaOnTxt = lang === "pt" ? "Ligado" : lang === "es" ? "Activado" : "On";
  const msaaOffTxt = lang === "pt" ? "Desligado" : lang === "es" ? "Desactivado" : "Off";

  if (curFps !== null && curFps !== undefined) {
    addRow("FPS", `${curFps} FPS`, `≤ ${rec.recFps} FPS`, fpsTooHigh);
  }
  if (curMsaaOff !== null && curMsaaOff !== undefined) {
    addRow("MSAA", curMsaaOff ? msaaOffTxt : msaaOnTxt, rec.requireMsaaOff ? msaaOffTxt : msaaOnTxt, msaaRisky);
  }
}

function applySmartUI() {
  if (isBusy) return;

  const repoCloned = lastStatus ? lastStatus.repo_cloned : false;
  const repoNeedsUpdate = lastUpdates ? lastUpdates.repo_update_available : false;
  const pluginInstalled = lastStatus ? Boolean(lastStatus.plugin_version) : false;
  const pluginNeedsUpdate = lastUpdates ? lastUpdates.plugin_update_available : false;
  const appNeedsUpdate = lastUpdates ? lastUpdates.app_update_available : false;
  const gmInstalled = lastStatus ? lastStatus.game_mode_installed : false;
  const gmActive =
    lastStatus && lastStatus.game_mode_active !== null && lastStatus.game_mode_active !== undefined
      ? Boolean(lastStatus.game_mode_active)
      : lastKnownGmActive;
  const autoGmActive = lastStatus ? Boolean(lastStatus.auto_game_mode_active) : false;
  const gpActive = lastStatus ? lastStatus.global_pause_active : false;
  const batActive = lastStatus ? Boolean(lastStatus.battery_mode_active) : false;
  const trayActive = lastStatus ? Boolean(lastStatus.minimize_to_tray) : false;
  const lcActive = lastStatus ? lastStatus.lc_numeric_active : false;

  // Home Hero Status
  const heroDot = document.getElementById("hero-status-dot");
  const heroTitle = document.getElementById("hero-status-title");
  const heroSub = document.getElementById("hero-status-sub");
  if (!pluginInstalled || !gmInstalled) {
    heroDot.className = "status-dot warn";
    heroTitle.textContent = t("hero_setup_title");
    heroSub.textContent = t("hero_setup_sub");
  } else if (gmActive) {
    heroDot.className = "status-dot ok";
    heroTitle.textContent = t("hero_gm_on_title");
    heroSub.textContent = t("hero_gm_on_sub");
  } else {
    heroDot.className = "status-dot ok";
    heroTitle.textContent = t("hero_ok_title");
    heroSub.textContent = t("hero_ok_sub");
  }

  // Guided Onboarding
  const onboarding = document.getElementById("home-onboarding");
  const needOnboarding = lastStatus && (!pluginInstalled || !gmInstalled);
  onboarding.classList.toggle("hidden", !needOnboarding);
  document.getElementById("step-plugin").classList.toggle("hidden", pluginInstalled);
  document.getElementById("step-gm").classList.toggle("hidden", gmInstalled);

  // Home Quick Game Mode Button (single source of truth with Gamer tab)
  const btnHomeGm = document.getElementById("btn-home-gm");
  btnHomeGm.disabled = !gmInstalled || autoGmActive;
  btnHomeGm.classList.toggle("active-on", gmActive);
  btnHomeGm.textContent = gmActive ? t("btn_home_gm_off") : t("btn_home_gm_on");
  document.getElementById("home-gm-locked-msg").classList.toggle("hidden", !autoGmActive);

  // Updates tab badge + Home update alert
  const pending = getPendingUpdatesList();
  const badgeUpd = document.getElementById("badge-updates");
  const homeUpdAlert = document.getElementById("home-updates-alert");
  if (pending.length > 0) {
    badgeUpd.classList.remove("hidden");
    badgeUpd.textContent = String(pending.length);
    homeUpdAlert.classList.remove("hidden");
    const names = pending.map((k) =>
      k === "repo" ? t("act_repo_title") : k === "plugin" ? t("card_plugin") : t("card_app")
    );
    document.getElementById("home-updates-detail").textContent = names.join(" • ");
  } else {
    badgeUpd.classList.add("hidden");
    homeUpdAlert.classList.add("hidden");
  }

  const btnUpdateAll = document.getElementById("btn-update-all");
  btnUpdateAll.classList.toggle("hidden", pending.length < 2);
  btnUpdateAll.disabled = pending.length < 2;

  // Updates Tab Buttons + Status Badges (Status BEFORE Action)
  const stRepo = document.getElementById("st-badge-repo");
  const btnRepo = document.getElementById("btn-sync-repo");
  const btnUnRepo = document.getElementById("btn-uninstall-repo");
  if (!repoCloned) {
    stRepo.className = "status-pill";
    stRepo.textContent = t("not_cloned");
    btnRepo.disabled = false;
    btnRepo.className = "btn btn-primary";
    btnRepo.textContent = t("btn_download_repo");
    btnUnRepo.disabled = true;
  } else if (repoNeedsUpdate) {
    stRepo.className = "status-pill avail";
    stRepo.textContent = t("update_avail");
    btnRepo.disabled = false;
    btnRepo.className = "btn btn-primary";
    btnRepo.textContent = t("btn_update_repo");
    btnUnRepo.disabled = false;
  } else {
    stRepo.className = "status-pill ok";
    stRepo.textContent = t("up_to_date");
    btnRepo.disabled = true;
    btnRepo.className = "btn btn-uptodate";
    btnRepo.textContent = t("app_uptodate_btn");
    btnUnRepo.disabled = false;
  }

  const stPlugin = document.getElementById("st-badge-plugin");
  const btnPlugin = document.getElementById("btn-install-plugin");
  const btnUnPlugin = document.getElementById("btn-uninstall-plugin");
  if (!pluginInstalled) {
    stPlugin.className = "status-pill";
    stPlugin.textContent = t("not_installed");
    btnPlugin.disabled = false;
    btnPlugin.className = "btn btn-primary";
    btnPlugin.textContent = t("btn_install_plugin");
    btnUnPlugin.disabled = true;
  } else if (pluginNeedsUpdate) {
    stPlugin.className = "status-pill avail";
    stPlugin.textContent = lastUpdates.latest_plugin_tag || t("update_avail");
    btnPlugin.disabled = false;
    btnPlugin.className = "btn btn-primary";
    btnPlugin.textContent = t("btn_update_plugin");
    btnUnPlugin.disabled = false;
  } else {
    stPlugin.className = "status-pill ok";
    stPlugin.textContent = t("up_to_date");
    btnPlugin.disabled = true;
    btnPlugin.className = "btn btn-uptodate";
    btnPlugin.textContent = t("app_uptodate_btn");
    btnUnPlugin.disabled = false;
  }

  const stApp = document.getElementById("st-badge-app");
  const btnApp = document.getElementById("btn-sync-app");
  if (appNeedsUpdate) {
    stApp.className = "status-pill avail";
    stApp.textContent = lastUpdates.latest_app_tag || t("update_avail");
    btnApp.disabled = false;
    btnApp.className = "btn btn-accent";
    btnApp.textContent = t("btn_update_app");
  } else {
    stApp.className = "status-pill ok";
    stApp.textContent = t("up_to_date");
    btnApp.disabled = true;
    btnApp.className = "btn btn-uptodate";
    btnApp.textContent = t("app_uptodate_btn");
  }

  // Gamer Switches
  const setSwitch = (swId, lblId, val, disabled = false) => {
    const sw = document.getElementById(swId);
    const lbl = document.getElementById(lblId);
    sw.disabled = disabled;
    sw.setAttribute("aria-checked", val ? "true" : "false");
    lbl.textContent = val ? "ON" : "OFF";
    lbl.className = `switch-state ${val ? "on" : ""}`;
  };

  setSwitch("switch-auto-gm", "lbl-switch-auto-gm", autoGmActive, false);
  setSwitch("switch-gm", "lbl-switch-gm", gmActive, !gmInstalled || autoGmActive);
  document.getElementById("row-gm-manual").classList.toggle("toggle-locked", autoGmActive);
  document.getElementById("gm-lock-badge").classList.toggle("hidden", !autoGmActive);
  setSwitch("switch-battery", "lbl-switch-battery", batActive, false);
  setSwitch("switch-gp", "lbl-switch-gp", gpActive, false);
  setSwitch("switch-tray", "lbl-switch-tray", trayActive, false);

  // VRAM Benchmark button lock + clear reason notice
  const btnBench = document.getElementById("btn-vram-bench");
  const lockNote = document.getElementById("bench-lock-note");
  const hasVramSensor = lastStatus && lastStatus.vram_used_mb !== null;
  let benchReason = "";
  if (!gmInstalled) {
    benchReason = t("bench_lock_not_installed");
  } else if (autoGmActive) {
    benchReason = t("bench_lock_auto");
  } else if (gmActive) {
    benchReason = t("bench_lock_manual");
  } else if (lastStatus && !hasVramSensor) {
    benchReason = t("bench_lock_sensor");
  }
  btnBench.disabled = Boolean(benchReason) || !lastStatus;
  if (benchReason) {
    lockNote.textContent = `ℹ️ ${benchReason}`;
    lockNote.classList.remove("hidden");
  } else {
    lockNote.classList.add("hidden");
  }

  // Maintenance Buttons
  const btnLc = document.getElementById("btn-lc-fix");
  const btnLcRem = document.getElementById("btn-lc-remove");
  btnLc.disabled = lcActive;
  btnLc.className = lcActive ? "btn btn-uptodate" : "btn btn-secondary";
  btnLc.textContent = lcActive ? t("lc_applied_btn") : t("btn_apply_fix");
  btnLcRem.disabled = !lcActive;

  const btnGm = document.getElementById("btn-install-gm");
  const btnUnGm = document.getElementById("btn-uninstall-gm");
  const btnChangeSc = document.getElementById("btn-change-shortcut");
  const btnResetSc = document.getElementById("btn-reset-shortcut");
  const kbdSc = document.getElementById("gm-shortcut-kbd");
  btnGm.disabled = gmInstalled;
  btnGm.className = gmInstalled ? "btn btn-uptodate" : "btn btn-secondary";
  btnGm.textContent = gmInstalled ? t("gm_installed_btn") : t("btn_install_gm");
  btnUnGm.disabled = !gmInstalled;
  btnChangeSc.disabled = !gmInstalled;
  btnResetSc.disabled = !gmInstalled;
  kbdSc.textContent = gmInstalled ? ((lastStatus && lastStatus.game_mode_shortcut) || "Ctrl+Shift+'") : "—";

  renderAppliedRiskBanner();
  updateFooterAutoCheck();
}

function applyLang() {
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll(".lang-seg-btn").forEach((b) => {
    b.classList.toggle("active", b.dataset.lang === lang);
  });
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    el.textContent = t(key);
  });
  const homeCacheBtn = document.getElementById("btn-home-clear-cache");
  if (homeCacheBtn) homeCacheBtn.title = t("act_cache_desc");
  if (lastBench) renderBenchVisual(lastBench);
  applySmartUI();
}

function appendLog(line, openOnError = false) {
  const box = document.getElementById("log-output");
  const stamp = new Date().toLocaleTimeString();
  if (box.textContent === "Pronto." || box.textContent === "Ready.") {
    box.textContent = `[${stamp}] ${line}`;
  } else {
    box.textContent += `\n[${stamp}] ${line}`;
  }
  box.scrollTop = box.scrollHeight;
  if (openOnError) {
    document.getElementById("log-details").open = true;
  }
}

function setBusy(busy) {
  isBusy = busy;
  document.querySelectorAll("button").forEach((b) => {
    if (
      b.id !== "btn-clear-log" &&
      !b.classList.contains("lang-seg-btn") &&
      !b.classList.contains("tab-btn") &&
      !b.closest("dialog")
    ) {
      b.disabled = busy;
    }
  });
  if (!busy) applySmartUI();
}

async function refreshStatus() {
  try {
    const st = await invoke("get_system_status");
    lastStatus = st;

    document.getElementById("val-app").textContent = `v${st.app_version}`;
    document.getElementById("val-plugin").textContent = st.plugin_version ? `v${st.plugin_version}` : t("not_installed");
    document.getElementById("val-repo").textContent = st.repo_cloned ? t("up_to_date") : t("not_cloned");

    // VRAM Monitor (MB primary + GB in parentheses for easy reading & comparison)
    if (st.vram_used_mb !== null && st.vram_total_mb !== null && st.vram_total_mb > 0) {
      document.getElementById("val-vram").textContent =
        `${st.vram_used_mb} MB / ${st.vram_total_mb} MB (${fmtGb(st.vram_used_mb, 2)} / ${fmtGb(st.vram_total_mb, 1)})`;
      const pctVram = Math.min(100, Math.round((st.vram_used_mb / st.vram_total_mb) * 100));
      const vendor = st.gpu_vendor ? `${st.gpu_vendor} • ` : "";
      const pctGpu = st.gpu_busy_percent !== null ? ` • GPU ${st.gpu_busy_percent}%` : "";
      document.getElementById("sub-vram").textContent = `${vendor}${pctVram}% VRAM${pctGpu}`;
      document.getElementById("vram-bar-fill").style.width = `${pctVram}%`;
    } else {
      document.getElementById("val-vram").textContent = "N/A";
      document.getElementById("sub-vram").textContent = t("vram_unsupported");
      document.getElementById("vram-bar-fill").style.width = "0%";
    }

    // Unified ON=green / OFF=neutral pills (both Home and Gamer)
    const setPill = (id, on, text) => {
      const el = document.getElementById(id);
      if (!el) return;
      el.className = `pill ${on ? "ok" : ""}`;
      el.textContent = text;
    };

    if (st.game_mode_active !== null && st.game_mode_active !== undefined) {
      lastKnownGmActive = Boolean(st.game_mode_active);
    }
    const gmOn = st.game_mode_installed && lastKnownGmActive;
    const gmText = gmOn
      ? (lang === "en" ? "Game Mode: ON" : "Modo Jogo: ON")
      : (lang === "en" ? "Game Mode: OFF" : "Modo Jogo: OFF");
    const autoText = st.auto_game_mode_active ? "Auto: ON" : "Auto: OFF";
    const gpText = st.global_pause_active
      ? (lang === "en" ? "Global Pause: ON" : "Pausa Global: ON")
      : (lang === "en" ? "Global Pause: OFF" : "Pausa Global: OFF");

    setPill("pill-auto-gm", st.auto_game_mode_active, autoText);
    setPill("home-pill-auto", st.auto_game_mode_active, autoText);
    setPill("pill-gm", gmOn, gmText);
    setPill("home-pill-gm", gmOn, gmText);
    setPill("pill-gp", st.global_pause_active, gpText);
    setPill("home-pill-gp", st.global_pause_active, gpText);
    setPill("pill-lc", st.lc_numeric_active, st.lc_numeric_active ? "LC_NUMERIC=C ✓" : "LC_NUMERIC=C: OFF");

    // Alerts
    document.getElementById("banner-recovery").classList.toggle("hidden", !st.stale_game_mode_recovery);
    document.getElementById("banner-vk-crash").classList.toggle("hidden", !st.vulkan_device_lost_detected || gmOn);
    document.getElementById("banner-kconfig").classList.toggle("hidden", !st.kconfig_update_warning);
    if (st.kconfig_update_warning) {
      document.getElementById("kconfig-warn-detail").textContent =
        `${t("kconfig_warn_desc")} (${st.kconfig_update_warning})`;
    }

    // Home last saved VRAM chip (green only when Game Mode is active; neutral history label when OFF)
    const heroSaved = document.getElementById("hero-saved-chip");
    if (st.last_vram_saved_mb) {
      heroSaved.classList.remove("hidden");
      heroSaved.classList.toggle("active", gmOn);
      if (gmOn) {
        heroSaved.textContent =
          lang === "pt"
            ? `Economizando ~${st.last_vram_saved_mb} MB`
            : lang === "es"
              ? `Ahorrando ~${st.last_vram_saved_mb} MB`
              : `Saving ~${st.last_vram_saved_mb} MB`;
      } else {
        heroSaved.textContent =
          lang === "pt"
            ? `Último teste: ~${st.last_vram_saved_mb} MB`
            : lang === "es"
              ? `Última prueba: ~${st.last_vram_saved_mb} MB`
              : `Last test: ~${st.last_vram_saved_mb} MB`;
      }
      heroSaved.title = st.last_vram_saved_at
        ? `${st.last_vram_saved_mb} MB (${st.last_vram_saved_at})`
        : `${st.last_vram_saved_mb} MB`;
    } else {
      heroSaved.classList.add("hidden");
    }

    // Hydrate saved inputs once
    if (!autogameInputsHydrated) {
      autogameInputsHydrated = true;
      const selDelay = document.getElementById("sel-restore-delay");
      const delayVal = String(st.autogame_restore_delay_sec ?? 5);
      if ([...selDelay.options].some((o) => o.value === delayVal)) selDelay.value = delayVal;
      document.getElementById("inp-exceptions").value = (st.autogame_exceptions || []).join(", ");
      if (st.wallpaper_fps && st.wallpaper_fps >= 5 && st.wallpaper_fps <= 60) {
        selectedFps = st.wallpaper_fps;
        document.getElementById("slider-fps").value = String(selectedFps);
        document.getElementById("val-fps-slider").textContent = `${selectedFps} FPS`;
      }
      if (st.wallpaper_msaa_off !== null && st.wallpaper_msaa_off !== undefined) {
        document.getElementById("chk-msaa-off").checked = Boolean(st.wallpaper_msaa_off);
      }
    }

    applySmartUI();
  } catch (err) {
    appendLog(`Error: ${err}`, true);
  }
}

async function refreshUpdates(silent = false) {
  if (!silent) appendLog("Checking GitHub for updates...");
  try {
    const u = await invoke("check_updates");
    lastUpdates = u;
    lastCheckTime = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
    applySmartUI();
    if (u.error) appendLog(`Warning: ${u.error}`);
  } catch (err) {
    appendLog(`Update check error: ${err}`, true);
  }
}

async function runAction(cmdName, label, args = undefined) {
  setBusy(true);
  appendLog(`${label}...`);
  try {
    const res = args !== undefined ? await invoke(cmdName, args) : await invoke(cmdName);
    appendLog(`${res.ok ? "✓" : "✗"} ${actionMsg(res)}`, !res.ok);
    if (res.output) appendLog(res.output);
  } catch (err) {
    appendLog(`✗ ${err}`, true);
  } finally {
    setBusy(false);
    await refreshStatus();
    if (
      ["update_repository", "uninstall_repository", "update_app", "install_or_update_plugin", "uninstall_plugin"].includes(
        cmdName
      )
    ) {
      await refreshUpdates(true);
    }
  }
}

async function runUpdateAllSafe() {
  const pending = getPendingUpdatesList();
  if (pending.length === 0) return;
  setBusy(true);
  try {
    if (pending.includes("repo")) {
      const r1 = await invoke("update_repository");
      appendLog(`${r1.ok ? "✓" : "✗"} ${actionMsg(r1)}`, !r1.ok);
      if (!r1.ok) throw new Error(actionMsg(r1));
    }
    if (pending.includes("plugin")) {
      const r2 = await invoke("install_or_update_plugin");
      appendLog(`${r2.ok ? "✓" : "✗"} ${actionMsg(r2)}`, !r2.ok);
      if (!r2.ok) throw new Error(actionMsg(r2));
    }
    if (pending.includes("app")) {
      const r3 = await invoke("update_app");
      appendLog(`${r3.ok ? "✓" : "✗"} ${actionMsg(r3)}`, !r3.ok);
      if (!r3.ok) throw new Error(actionMsg(r3));
    }
  } catch (err) {
    appendLog(`✗ ${err}`, true);
  } finally {
    setBusy(false);
    await refreshStatus();
    await refreshUpdates(true);
  }
}

/* Event Bindings */
document.querySelectorAll(".lang-seg-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    const next = btn.dataset.lang;
    if (next === "pt" || next === "en" || next === "es") {
      lang = next;
      try { localStorage.setItem("we_kde_lang", lang); } catch (_) {}
      applyLang();
      refreshStatus();
    }
  });
});

document.getElementById("btn-open-repo").addEventListener("click", () => invoke("open_url", { url: REPO_URL }));
document.getElementById("btn-check-updates").addEventListener("click", async () => {
  setBusy(true);
  await refreshStatus();
  await refreshUpdates(false);
  setBusy(false);
});

document.getElementById("btn-home-gm").addEventListener("click", () =>
  runAction("toggle_game_mode", t("home_gm_title"))
);
document.getElementById("btn-restore-gm").addEventListener("click", () =>
  runAction("restore_game_mode", t("btn_restore_gm"))
);
document.getElementById("btn-vk-safe-mode").addEventListener("click", () =>
  runAction("enable_safe_mode", t("btn_vk_safe_mode"))
);

document.getElementById("btn-update-all").addEventListener("click", runUpdateAllSafe);
document.getElementById("btn-sync-repo").addEventListener("click", () =>
  runAction("update_repository", t("act_repo_title"))
);
document.getElementById("btn-sync-app").addEventListener("click", () =>
  runAction("update_app", t("btn_update_app"))
);
document.getElementById("btn-install-plugin").addEventListener("click", () =>
  runAction("install_or_update_plugin", t("act_plugin_title"))
);

document.getElementById("switch-auto-gm").addEventListener("click", () =>
  runAction("set_auto_game_mode", t("act_auto_gm_title"), {
    enable: !(lastStatus && lastStatus.auto_game_mode_active),
  })
);
document.getElementById("switch-gm").addEventListener("click", () =>
  runAction("toggle_game_mode", t("act_gm_toggle_title"))
);
document.getElementById("switch-battery").addEventListener("click", () =>
  runAction("set_battery_mode", t("act_battery_title"), {
    enable: !(lastStatus && lastStatus.battery_mode_active),
  })
);
document.getElementById("switch-gp").addEventListener("click", () =>
  runAction("set_global_pause", t("act_gp_title"), {
    enable: !(lastStatus && lastStatus.global_pause_active),
  })
);
document.getElementById("switch-tray").addEventListener("click", () =>
  runAction("set_minimize_to_tray", t("act_tray_title"), {
    enable: !(lastStatus && lastStatus.minimize_to_tray),
  })
);

document.getElementById("btn-save-autogame").addEventListener("click", () => {
  const delay = Number(document.getElementById("sel-restore-delay").value) || 5;
  const raw = document.getElementById("inp-exceptions").value || "";
  const exceptions = raw.split(/[,\n]+/).map((s) => s.trim()).filter(Boolean);
  runAction("save_autogame_settings", t("btn_save_autogame"), { exceptions, restoreDelaySec: delay });
});

document.getElementById("slider-fps").addEventListener("input", (e) => {
  const snapped = snapFpsValue(Number(e.target.value) || 30);
  e.target.value = String(snapped);
  selectedFps = snapped;
  document.getElementById("val-fps-slider").textContent = `${selectedFps} FPS`;
});

let pendingPresetApply = null;

function evaluateHardwareRisk(fps, msaaOff) {
  if (!lastStatus) return null;
  const totalMb = lastStatus.vram_total_mb; // null on Intel/unknown iGPU
  const monitors = lastStatus.monitor_count || 1;
  const vendor = lastStatus.gpu_vendor || "GPU";
  const isHeavySetting = fps > 30 || !msaaOff;
  if (!isHeavySetting) return null;

  // High-VRAM GPUs (>= 12 GB) never get warned
  if (totalMb !== null && totalMb >= 11500) return null;

  const isLowVram = totalMb === null || totalMb <= 6500; // <= 6 GB or iGPU
  const isMidVramHeavy =
    totalMb !== null &&
    totalMb <= 8500 &&
    monitors >= 2 &&
    ((fps > 30 && !msaaOff) || fps >= 45);

  if (!isLowVram && !isMidVramHeavy) return null;

  const vramLabel = totalMb ? `${(totalMb / 1024).toFixed(1)} GB VRAM` : "iGPU / VRAM ≤ 4 GB";
  const monWord = monitors === 1 ? "monitor" : (lang === "en" ? "monitors" : "monitores");
  const summary = `${vendor} • ${vramLabel} • ${monitors} ${monWord}`;
  const settingStr = `${fps} FPS${msaaOff ? "" : " + MSAA ON"}`;

  let body;
  if (lang === "pt") {
    body = `Você escolheu ${settingStr}. No seu hardware (${vramLabel}, ${monitors} ${monWord}), essa configuração pode aumentar bastante o uso de VRAM ou causar travamentos/quedas do Plasma em cenas pesadas. Recomendamos até 30 FPS com MSAA desligado. Deseja aplicar mesmo assim?`;
  } else if (lang === "es") {
    body = `Elegiste ${settingStr}. En tu hardware (${vramLabel}, ${monitors} ${monWord}), esta configuración puede aumentar mucho el uso de VRAM o causar inestabilidad en Plasma con escenas pesadas. Recomendamos hasta 30 FPS con MSAA desactivado. ¿Aplicar de todos modos?`;
  } else {
    body = `You selected ${settingStr}. On your hardware (${vramLabel}, ${monitors} ${monWord}), this can significantly increase VRAM usage or cause Plasma instability on heavy scenes. We recommend up to 30 FPS with MSAA Off. Apply anyway?`;
  }
  return { summary, body };
}

const hwWarnDialog = document.getElementById("hw-warn-dialog");
document.getElementById("btn-hw-cancel").addEventListener("click", () => {
  pendingPresetApply = null;
  hwWarnDialog.close();
});
document.getElementById("btn-hw-confirm").addEventListener("click", () => {
  hwWarnDialog.close();
  if (pendingPresetApply) {
    const { fps, msaaOff } = pendingPresetApply;
    pendingPresetApply = null;
    runAction("apply_gamer_preset", t("btn_apply_preset"), { fps, msaaOff });
  }
});

document.getElementById("btn-apply-preset").addEventListener("click", () => {
  const msaaOff = document.getElementById("chk-msaa-off").checked;
  const risk = evaluateHardwareRisk(selectedFps, msaaOff);
  if (risk) {
    pendingPresetApply = { fps: selectedFps, msaaOff };
    document.getElementById("hw-warn-summary").textContent = risk.summary;
    document.getElementById("hw-warn-body").textContent = risk.body;
    hwWarnDialog.showModal();
    return;
  }
  runAction("apply_gamer_preset", t("btn_apply_preset"), { fps: selectedFps, msaaOff });
});

document.getElementById("btn-apply-recommended").addEventListener("click", () => {
  const rec = getRecommendedProfile(lastStatus);
  if (!rec) return;
  selectedFps = rec.recFps;
  document.getElementById("slider-fps").value = String(rec.recFps);
  document.getElementById("val-fps-slider").textContent = `${rec.recFps} FPS`;
  document.getElementById("chk-msaa-off").checked = true;
  runAction("apply_gamer_preset", t("btn_apply_recommended"), { fps: rec.recFps, msaaOff: true });
});

document.getElementById("btn-risk-details").addEventListener("click", () => {
  const panel = document.getElementById("risk-details-panel");
  const btn = document.getElementById("btn-risk-details");
  const willOpen = panel.classList.contains("hidden");
  panel.classList.toggle("hidden", !willOpen);
  btn.textContent = willOpen ? t("btn_risk_details_hide") : t("btn_risk_details");
});

/* Visual VRAM Benchmark with step progress & Copy Result */
document.getElementById("btn-vram-bench").addEventListener("click", async () => {
  const btn = document.getElementById("btn-vram-bench");
  const prog = document.getElementById("bench-progress");
  const progFill = document.getElementById("bench-progress-fill");
  const stepLbl = document.getElementById("bench-step-label");

  const steps =
    lang === "pt"
      ? ["Medindo com wallpaper…", "Ligando Modo Jogo…", "Medindo VRAM em Modo Jogo…", "Restaurando wallpapers…"]
      : lang === "es"
        ? ["Midiendo con fondo…", "Activando Modo Juego…", "Midiendo en Modo Juego…", "Restaurando fondos…"]
        : ["Measuring with wallpaper…", "Enabling Game Mode…", "Measuring in Game Mode…", "Restoring wallpapers…"];

  setBusy(true);
  btn.textContent = t("btn_vram_bench_running");
  document.getElementById("bench-empty").classList.add("hidden");
  prog.classList.remove("hidden");
  stepLbl.textContent = steps[0];
  progFill.style.width = "18%";

  const t1 = setTimeout(() => { stepLbl.textContent = steps[1]; progFill.style.width = "45%"; }, 600);
  const t2 = setTimeout(() => { stepLbl.textContent = steps[2]; progFill.style.width = "75%"; }, 1400);
  const t3 = setTimeout(() => { stepLbl.textContent = steps[3]; progFill.style.width = "92%"; }, 2300);

  try {
    const res = await invoke("run_vram_benchmark");
    progFill.style.width = "100%";
    appendLog(`${res.ok ? "✓" : "✗"} ${actionMsg(res)}`, !res.ok);
    if (res.ok) {
      saveBenchHistory({
        at: new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }),
        before_mb: res.before_mb,
        after_mb: res.after_mb,
        saved_mb: res.saved_mb,
      });
      renderBenchVisual(res);
    }
  } catch (err) {
    appendLog(`✗ ${err}`, true);
  } finally {
    clearTimeout(t1);
    clearTimeout(t2);
    clearTimeout(t3);
    prog.classList.add("hidden");
    btn.textContent = t("btn_vram_bench");
    setBusy(false);
    await refreshStatus();
  }
});

document.getElementById("btn-copy-bench").addEventListener("click", async () => {
  if (!lastBench) return;
  const btn = document.getElementById("btn-copy-bench");
  const gpuTxt = lastStatus && lastStatus.gpu_vendor ? lastStatus.gpu_vendor : "GPU";
  const totalGb = lastBench.total_mb ? ` (${(lastBench.total_mb / 1024).toFixed(0)} GB)` : "";
  const pctTxt = lastBench.pct_of_total_gpu !== null ? ` (${lastBench.pct_of_total_gpu}% of total VRAM)` : "";
  const text =
    `WallOff — VRAM Savings Benchmark (median of 3 readings)\n` +
    `- GPU: ${gpuTxt}${totalGb}\n` +
    `- With Wallpaper Engine: ${lastBench.before_mb} MB\n` +
    `- In Game Mode: ${lastBench.after_mb} MB\n` +
    `- Freed: ${lastBench.saved_mb} MB${pctTxt}`;
  try {
    await navigator.clipboard.writeText(text);
    btn.textContent = t("btn_bench_copied");
    setTimeout(() => { btn.textContent = t("btn_copy_bench"); }, 2000);
  } catch (err) {
    appendLog(`✗ ${err}`, true);
  }
});

/* Maintenance & Uninstall Bindings */
document.getElementById("btn-lc-fix").addEventListener("click", () => runAction("apply_lc_numeric_fix", t("btn_apply_fix")));
document.getElementById("btn-lc-remove").addEventListener("click", () => runAction("remove_lc_numeric_fix", t("un_lc_title")));
document.getElementById("btn-install-gm").addEventListener("click", () => runAction("install_game_mode", t("btn_install_gm")));
document.getElementById("btn-uninstall-gm").addEventListener("click", () => runAction("uninstall_game_mode", t("un_gm_title")));
document.getElementById("btn-uninstall-repo").addEventListener("click", () => runAction("uninstall_repository", t("un_repo_title")));
document.getElementById("btn-uninstall-plugin").addEventListener("click", () => runAction("uninstall_plugin", t("btn_un_plugin")));
document.getElementById("btn-clear-cache").addEventListener("click", () => runAction("clear_cache_and_restart", t("btn_clear_cache")));
document.getElementById("btn-home-clear-cache").addEventListener("click", () => runAction("clear_cache_and_restart", t("btn_clear_cache")));

document.getElementById("btn-auto-logs").addEventListener("click", () => {
  document.getElementById("log-details").open = true;
  runAction("get_autogame_logs", t("btn_auto_logs"));
});

document.getElementById("btn-copy-diag").addEventListener("click", async () => {
  const btn = document.getElementById("btn-copy-diag");
  try {
    const report = await invoke("generate_diagnostics");
    await navigator.clipboard.writeText(report);
    btn.textContent = t("btn_diag_copied");
    setTimeout(() => { btn.textContent = t("btn_copy_diag"); }, 2000);
  } catch (err) {
    appendLog(`✗ ${err}`, true);
  }
});

document.getElementById("btn-clear-log").addEventListener("click", () => {
  document.getElementById("log-output").textContent = lang === "pt" ? "Pronto." : "Ready.";
});

/* Shortcut Recorder */
function stopShortcutRecording() {
  isRecordingShortcut = false;
  const btn = document.getElementById("btn-change-shortcut");
  btn.classList.remove("btn-recording");
  btn.textContent = t("btn_change_shortcut");
}

function keyEventToShortcut(e) {
  const ignore = new Set(["Control", "Shift", "Alt", "Meta", "AltGraph", "CapsLock", "NumLock"]);
  if (ignore.has(e.key)) return null;
  const parts = [];
  if (e.ctrlKey) parts.push("Ctrl");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  if (e.metaKey) parts.push("Meta");
  let mainKey = e.key === " " ? "Space" : e.key.length === 1 ? e.key.toUpperCase() : e.key;
  const isFn = /^F([1-9]|1[0-2])$/i.test(mainKey) || mainKey === "Pause";
  if (parts.length === 0 && !isFn) return null;
  parts.push(mainKey);
  return parts.join("+");
}

document.getElementById("btn-change-shortcut").addEventListener("click", () => {
  if (isRecordingShortcut) { stopShortcutRecording(); return; }
  isRecordingShortcut = true;
  const btn = document.getElementById("btn-change-shortcut");
  btn.classList.add("btn-recording");
  btn.textContent = t("btn_recording_shortcut");
});

window.addEventListener("keydown", (e) => {
  if (!isRecordingShortcut) return;
  e.preventDefault();
  e.stopPropagation();
  if (e.key === "Escape") { stopShortcutRecording(); return; }
  const combo = keyEventToShortcut(e);
  if (!combo) return;
  stopShortcutRecording();
  runAction("set_game_mode_shortcut", t("btn_change_shortcut"), { shortcut: combo });
}, true);

document.getElementById("btn-reset-shortcut").addEventListener("click", () => {
  stopShortcutRecording();
  runAction("set_game_mode_shortcut", t("btn_reset_shortcut"), { shortcut: "default" });
});

/* Uninstall All Modal */
const confirmDialog = document.getElementById("confirm-dialog");
document.getElementById("btn-uninstall-all").addEventListener("click", () => confirmDialog.showModal());
document.getElementById("btn-modal-cancel").addEventListener("click", () => confirmDialog.close());
document.getElementById("btn-modal-confirm").addEventListener("click", () => {
  confirmDialog.close();
  runAction("uninstall_all_safe", t("btn_uninstall_all"));
});

/* Init */
applyLang();
refreshStatus().then(() => refreshUpdates(false));
setInterval(() => {
  if (!isBusy) refreshStatus();
}, 4000);
setInterval(() => refreshUpdates(true), AUTO_CHECK_MS);
