const invoke = window.__TAURI__.core.invoke;

const REPO_URL = "https://github.com/RixusDev/wallpaper-engine-kde-linux-guide";
const AUTO_CHECK_MS = 15 * 60 * 1000; // 15 minutes

const I18N = {
  pt: {
    lang_current: "🇧🇷 Português",
    lang_switch_label: "Trocar",
    lang_switch_to: "🇺🇸 English",
    subtitle: "Instalador, otimizador e atualizador para KDE Plasma 6",
    check_updates: "Verificar atualizações",
    card_app: "Versão do App",
    card_plugin: "Plugin KDE",
    card_repo: "Repositório Local",
    card_vram_panel: "Monitor de GPU / VRAM",
    checking: "Verificando...",
    multi_update_title: "Múltiplas atualizações disponíveis!",
    btn_update_all: "Atualizar Tudo (Ordem Segura)",
    repo_update_title: "Atualização disponível no repositório Git!",
    app_update_title: "Nova versão do aplicativo disponível!",
    btn_download_repo: "Baixar Repositório",
    btn_update_repo: "Atualizar Repositório",
    btn_update_app: "Atualizar Aplicativo",
    btn_install_plugin: "Instalar Plugin",
    btn_update_plugin: "Atualizar Plugin",
    sec_updates: "Atualizações",
    sec_toggles: "Controles (Ativar / Desativar)",
    sec_optional: "Recursos Opcionais e Manutenção",
    sec_uninstall: "Desinstalação",
    uninstall_safe_hint: "Wallpapers do Steam nunca são apagados",
    act_repo_title: "Repositório Local (Guia + Scripts)",
    act_repo_desc: "Clona ou sincroniza os scripts em ~/.local/share/wallpaper-engine-kde-linux-guide.",
    act_plugin_title: "Plugin KDE (Arch/CachyOS)",
    act_plugin_desc: "Baixa o pacote mais recente do CaptSilver, remove cópias antigas em ~/.local e reinicia o Plasma.",
    act_app_title: "Aplicativo (Wallpaper Engine KDE Helper)",
    act_app_desc: "Baixa a última versão compilada do GitHub Releases com verificação SHA-256.",
    act_auto_gm_title: "Modo Jogo Automático (Ao abrir jogos)",
    act_auto_gm_desc: "Detecta jogos (Steam, Proton, Lutris, Heroic, Gamescope) em segundo plano e ativa/desativa o Modo Jogo sozinho. Bloqueia o controle manual enquanto ligado.",
    gm_locked_badge: "🔒 Controlado pelo Modo Automático",
    act_gm_toggle_title: "Modo Jogo (Liberar VRAM Agora)",
    act_gm_toggle_desc: "Alterna instantaneamente entre Wallpaper Engine e sua imagem estática sem reiniciar o Plasma.",
    act_gp_title: "Pausa Global em Tela Cheia (Multi-monitor)",
    act_gp_desc: "Quando ligado, qualquer janela maximizada ou em tela cheia pausa os wallpapers de todos os monitores (recarrega o Plasma ao alterar).",
    act_lc_title: "Fix LC_NUMERIC=C (Idiomas com vírgula decimal)",
    act_lc_desc: "Corrige efeitos acelerados em sistemas em Português (pt_BR) e outros idiomas com vírgula decimal.",
    btn_apply_fix: "Aplicar Fix",
    act_gm_install_title: "Atalho Global do Modo Jogo",
    act_gm_install_desc: "Instala o script por monitor via qdbus6 e registra o atalho global no KDE Plasma 6.",
    shortcut_current_lbl: "Atalho atual:",
    btn_change_shortcut: "Alterar Atalho",
    btn_recording_shortcut: "Pressione as teclas... (Esc cancela)",
    btn_reset_shortcut: "Padrão",
    btn_install_gm: "Instalar Atalho",
    act_cache_title: "Limpar Cache de Shaders e Reiniciar Plasma",
    act_cache_desc: "Limpa ~/.cache/wescene-renderer e reinicia o plasma-plasmashell.service.",
    btn_clear_cache: "Limpar e Reiniciar",
    btn_un_repo: "Remover Repositório Local",
    btn_un_plugin: "Desinstalar Plugin KDE",
    btn_un_lc: "Remover Fix LC_NUMERIC=C",
    btn_un_gm: "Remover Atalho Modo Jogo",
    act_uninstall_all_title: "Desinstalar Tudo (Seguro)",
    act_uninstall_all_desc: "Remove este app, ícone, atalho do menu, Modo Jogo, fix LC_NUMERIC=C, cache e o repositório local.",
    btn_uninstall_all: "Desinstalar Tudo",
    log_title: "Log de Execução",
    btn_copy_diag: "Copiar Diagnóstico",
    btn_diag_copied: "Diagnóstico copiado ✓",
    btn_clear_log: "Limpar",
    vram_unsupported: "Monitor de VRAM disponível para AMD/NVIDIA",
    footer_ai: "MIT • RixusDev • Feito com assistência de IA",
    not_installed: "Não instalado",
    not_cloned: "Não baixado",
    up_to_date: "Atualizado",
    update_avail: "Atualização disponível",
    repo_uptodate_btn: "Baixado e atualizado ✓",
    app_uptodate_btn: "Aplicativo atualizado ✓",
    plugin_uptodate_btn: "Instalado e atualizado ✓",
    lc_applied_btn: "Aplicado ✓",
    gm_installed_btn: "Instalado ✓",
    modal_title: "Confirmar Desinstalação Segura",
    modal_body: "Isso vai remover o Wallpaper Engine KDE Helper (binário, ícone e atalho), o Modo Jogo, o fix LC_NUMERIC=C, o cache de shaders e a cópia local do repositório. Seus wallpapers do Steam NÃO serão apagados.",
    btn_cancel: "Cancelar",
    btn_confirm_uninstall: "Sim, desinstalar tudo",
    last_check_prefix: "Última verificação",
  },
  en: {
    lang_current: "🇺🇸 English",
    lang_switch_label: "Switch",
    lang_switch_to: "🇧🇷 Português",
    subtitle: "Installer, optimizer, and updater for KDE Plasma 6",
    check_updates: "Check updates",
    card_app: "App Version",
    card_plugin: "KDE Plugin",
    card_repo: "Local Repository",
    card_vram_panel: "GPU / VRAM Monitor",
    checking: "Checking...",
    multi_update_title: "Multiple updates available!",
    btn_update_all: "Update All (Safe Order)",
    repo_update_title: "Git repository update available!",
    app_update_title: "New application version available!",
    btn_download_repo: "Download Repository",
    btn_update_repo: "Update Repository",
    btn_update_app: "Update App",
    btn_install_plugin: "Install Plugin",
    btn_update_plugin: "Update Plugin",
    sec_updates: "Updates",
    sec_toggles: "Controls (Enable / Disable)",
    sec_optional: "Optional Features & Maintenance",
    sec_uninstall: "Uninstall",
    uninstall_safe_hint: "Steam wallpapers are never deleted",
    act_repo_title: "Local Repository (Guide + Scripts)",
    act_repo_desc: "Clones or syncs the scripts into ~/.local/share/wallpaper-engine-kde-linux-guide.",
    act_plugin_title: "KDE Plugin (Arch/CachyOS)",
    act_plugin_desc: "Downloads the latest CaptSilver package, removes stale ~/.local copies, and restarts Plasma.",
    act_app_title: "Application (Wallpaper Engine KDE Helper)",
    act_app_desc: "Downloads the latest prebuilt release from GitHub Releases with SHA-256 verification.",
    act_auto_gm_title: "Automatic Game Mode (When games launch)",
    act_auto_gm_desc: "Detects games (Steam, Proton, Lutris, Heroic, Gamescope) in the background and toggles Game Mode automatically. Locks manual control while enabled.",
    gm_locked_badge: "🔒 Managed by Auto Mode",
    act_gm_toggle_title: "Game Mode (Free VRAM Now)",
    act_gm_toggle_desc: "Instantly switches between Wallpaper Engine and your static image without restarting Plasma.",
    act_gp_title: "Global Fullscreen Pause (Multi-monitor)",
    act_gp_desc: "When ON, any maximized or fullscreen window pauses wallpapers on all monitors (reloads Plasma on change).",
    act_lc_title: "LC_NUMERIC=C Fix (Comma-decimal locales)",
    act_lc_desc: "Fixes sped-up effects on Portuguese (pt_BR) and other comma-decimal locales.",
    btn_apply_fix: "Apply Fix",
    act_gm_install_title: "Game Mode Global Shortcut",
    act_gm_install_desc: "Installs the per-monitor qdbus6 toggle script and registers the global shortcut in KDE Plasma 6.",
    shortcut_current_lbl: "Current shortcut:",
    btn_change_shortcut: "Change Shortcut",
    btn_recording_shortcut: "Press keys... (Esc cancels)",
    btn_reset_shortcut: "Default",
    btn_install_gm: "Install Shortcut",
    act_cache_title: "Clear Shader Cache & Restart Plasma",
    act_cache_desc: "Clears ~/.cache/wescene-renderer and restarts plasma-plasmashell.service.",
    btn_clear_cache: "Clear & Restart",
    btn_un_repo: "Remove Local Repository",
    btn_un_plugin: "Uninstall KDE Plugin",
    btn_un_lc: "Remove LC_NUMERIC=C Fix",
    btn_un_gm: "Remove Game Mode Shortcut",
    act_uninstall_all_title: "Uninstall Everything (Safe)",
    act_uninstall_all_desc: "Removes this app, icon, menu shortcut, Game Mode, LC_NUMERIC=C fix, cache, and local repo.",
    btn_uninstall_all: "Uninstall All",
    log_title: "Activity Log",
    btn_copy_diag: "Copy Diagnostics",
    btn_diag_copied: "Diagnostics copied ✓",
    btn_clear_log: "Clear",
    vram_unsupported: "VRAM monitor available on AMD/NVIDIA",
    footer_ai: "MIT • RixusDev • Built with AI assistance",
    not_installed: "Not installed",
    not_cloned: "Not downloaded",
    up_to_date: "Up to date",
    update_avail: "Update available",
    repo_uptodate_btn: "Downloaded & up to date ✓",
    app_uptodate_btn: "App up to date ✓",
    plugin_uptodate_btn: "Installed & up to date ✓",
    lc_applied_btn: "Applied ✓",
    gm_installed_btn: "Installed ✓",
    modal_title: "Confirm Safe Uninstall",
    modal_body: "This will remove Wallpaper Engine KDE Helper (binary, icon, shortcut), Game Mode, LC_NUMERIC=C fix, shader cache, and the local repo clone. Your Steam wallpapers will NOT be deleted.",
    btn_cancel: "Cancel",
    btn_confirm_uninstall: "Yes, uninstall all",
    last_check_prefix: "Last check",
  },
};

function detectInitialLang() {
  try {
    const saved = localStorage.getItem("we_kde_lang");
    if (saved === "pt" || saved === "en") return saved;
  } catch (_) {}
  const nav = (navigator.language || "en").toLowerCase();
  return nav.startsWith("pt") ? "pt" : "en";
}

let lang = detectInitialLang();
let lastStatus = null;
let lastUpdates = null;
let lastCheckTime = null;
let isBusy = false;
let isRecordingShortcut = false;

function actionMsg(res) {
  if (!res) return "";
  return lang === "en" && res.message_en ? res.message_en : res.message;
}

function t(key) {
  return (I18N[lang] && I18N[lang][key]) || key;
}

function updateFooterAutoCheck() {
  const el = document.getElementById("footer-auto-check");
  if (lastCheckTime) {
    el.textContent = `${t("last_check_prefix")}: ${lastCheckTime} • auto 15 min`;
  } else {
    el.textContent = "Auto-check: 15 min";
  }
}

function getPendingUpdatesList() {
  if (!lastUpdates) return [];
  const items = [];
  if (lastUpdates.repo_update_available) items.push("repo");
  if (lastUpdates.plugin_update_available) items.push("plugin");
  if (lastUpdates.app_update_available) items.push("app");
  return items;
}

function applySmartUI() {
  if (isBusy) return;

  // 1. Repository button
  const btnRepo = document.getElementById("btn-sync-repo");
  const btnUnRepo = document.getElementById("btn-uninstall-repo");
  const repoCloned = lastStatus ? lastStatus.repo_cloned : false;
  const repoNeedsUpdate = lastUpdates ? lastUpdates.repo_update_available : false;

  if (!repoCloned) {
    btnRepo.disabled = false;
    btnRepo.className = "btn btn-primary";
    btnRepo.textContent = t("btn_download_repo");
    btnUnRepo.disabled = true;
  } else if (repoNeedsUpdate) {
    btnRepo.disabled = false;
    btnRepo.className = "btn btn-primary";
    btnRepo.textContent = t("btn_update_repo");
    btnUnRepo.disabled = false;
  } else {
    btnRepo.disabled = true;
    btnRepo.className = "btn btn-uptodate";
    btnRepo.textContent = t("repo_uptodate_btn");
    btnUnRepo.disabled = false;
  }

  // 2. App button
  const btnApp = document.getElementById("btn-sync-app");
  const appNeedsUpdate = lastUpdates ? lastUpdates.app_update_available : false;
  if (appNeedsUpdate) {
    btnApp.disabled = false;
    btnApp.className = "btn btn-accent";
    btnApp.textContent = t("btn_update_app");
  } else if (lastUpdates) {
    btnApp.disabled = true;
    btnApp.className = "btn btn-uptodate";
    btnApp.textContent = t("app_uptodate_btn");
  }

  // 3. KDE Plugin button
  const btnPlugin = document.getElementById("btn-install-plugin");
  const btnUnPlugin = document.getElementById("btn-uninstall-plugin");
  const pluginInstalled = lastStatus ? Boolean(lastStatus.plugin_version) : false;
  const pluginNeedsUpdate = lastUpdates ? lastUpdates.plugin_update_available : false;

  if (!pluginInstalled) {
    btnPlugin.disabled = false;
    btnPlugin.className = "btn btn-secondary";
    btnPlugin.textContent = t("btn_install_plugin");
    btnUnPlugin.disabled = true;
  } else if (pluginNeedsUpdate) {
    btnPlugin.disabled = false;
    btnPlugin.className = "btn btn-primary";
    btnPlugin.textContent = t("btn_update_plugin");
    btnUnPlugin.disabled = false;
  } else {
    btnPlugin.disabled = true;
    btnPlugin.className = "btn btn-uptodate";
    btnPlugin.textContent = t("plugin_uptodate_btn");
    btnUnPlugin.disabled = false;
  }

  // 4. Multi-update button (appears when 2+ items need updates)
  const pending = getPendingUpdatesList();
  const btnUpdateAll = document.getElementById("btn-update-all");
  const bannerMulti = document.getElementById("banner-multi");
  const bannerMultiDetail = document.getElementById("banner-multi-detail");
  if (pending.length >= 2) {
    btnUpdateAll.classList.remove("hidden");
    btnUpdateAll.disabled = false;
    bannerMulti.classList.remove("hidden");
    const labels = pending.map((k) =>
      k === "repo" ? (lang === "pt" ? "Repositório" : "Repository") :
      k === "plugin" ? (lang === "pt" ? "Plugin KDE" : "KDE Plugin") :
      (lang === "pt" ? "Aplicativo" : "App")
    );
    bannerMultiDetail.textContent = `${labels.join(" → ")}`;
  } else {
    btnUpdateAll.classList.add("hidden");
    bannerMulti.classList.add("hidden");
  }

  // 5. Toggle Switches (Auto Game Mode, Manual Game Mode, Global Fullscreen Pause)
  const swAutoGm = document.getElementById("switch-auto-gm");
  const lblAutoGm = document.getElementById("lbl-switch-auto-gm");
  const autoGmActive = lastStatus ? Boolean(lastStatus.auto_game_mode_active) : false;
  swAutoGm.disabled = false;
  swAutoGm.setAttribute("aria-checked", autoGmActive ? "true" : "false");
  lblAutoGm.textContent = autoGmActive ? "ON" : "OFF";
  lblAutoGm.className = `switch-state ${autoGmActive ? "on" : ""}`;

  const swGm = document.getElementById("switch-gm");
  const lblGm = document.getElementById("lbl-switch-gm");
  const rowGmManual = document.getElementById("row-gm-manual");
  const gmLockBadge = document.getElementById("gm-lock-badge");
  const gmInstalled = lastStatus ? lastStatus.game_mode_installed : false;
  const gmActive = lastStatus ? lastStatus.game_mode_active : false;
  swGm.disabled = !gmInstalled || autoGmActive;
  swGm.setAttribute("aria-checked", gmActive ? "true" : "false");
  lblGm.textContent = gmActive ? "ON" : "OFF";
  lblGm.className = `switch-state ${gmActive ? "on" : ""}`;
  rowGmManual.classList.toggle("toggle-locked", autoGmActive);
  gmLockBadge.classList.toggle("hidden", !autoGmActive);

  const swGp = document.getElementById("switch-gp");
  const lblGp = document.getElementById("lbl-switch-gp");
  const gpActive = lastStatus ? lastStatus.global_pause_active : false;
  swGp.disabled = false;
  swGp.setAttribute("aria-checked", gpActive ? "true" : "false");
  lblGp.textContent = gpActive ? "ON" : "OFF";
  lblGp.className = `switch-state ${gpActive ? "on" : ""}`;

  // 6. Optional features
  const btnLc = document.getElementById("btn-lc-fix");
  const btnLcRem = document.getElementById("btn-lc-remove");
  const lcActive = lastStatus ? lastStatus.lc_numeric_active : false;
  if (lcActive) {
    btnLc.disabled = true;
    btnLc.className = "btn btn-uptodate";
    btnLc.textContent = t("lc_applied_btn");
    btnLcRem.disabled = false;
  } else {
    btnLc.disabled = false;
    btnLc.className = "btn btn-secondary";
    btnLc.textContent = t("btn_apply_fix");
    btnLcRem.disabled = true;
  }

  const btnGm = document.getElementById("btn-install-gm");
  const btnUnGm = document.getElementById("btn-uninstall-gm");
  const btnChangeSc = document.getElementById("btn-change-shortcut");
  const btnResetSc = document.getElementById("btn-reset-shortcut");
  const kbdSc = document.getElementById("gm-shortcut-kbd");
  if (gmInstalled) {
    btnGm.disabled = true;
    btnGm.className = "btn btn-uptodate";
    btnGm.textContent = t("gm_installed_btn");
    btnUnGm.disabled = false;
    btnChangeSc.disabled = false;
    btnResetSc.disabled = false;
    kbdSc.textContent = (lastStatus && lastStatus.game_mode_shortcut) || "Ctrl+Shift+'";
  } else {
    btnGm.disabled = false;
    btnGm.className = "btn btn-secondary";
    btnGm.textContent = t("btn_install_gm");
    btnUnGm.disabled = true;
    btnChangeSc.disabled = true;
    btnResetSc.disabled = true;
    kbdSc.textContent = "—";
  }

  updateFooterAutoCheck();
}

function applyLang() {
  document.documentElement.lang = lang === "pt" ? "pt-BR" : "en";
  document.getElementById("lang-current").textContent = t("lang_current");
  document.getElementById("btn-lang-target").textContent = t("lang_switch_to");
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    el.textContent = t(key);
  });
  applySmartUI();
}

function appendLog(line) {
  const box = document.getElementById("log-output");
  const stamp = new Date().toLocaleTimeString();
  if (box.textContent === "Pronto." || box.textContent === "Ready.") {
    box.textContent = `[${stamp}] ${line}`;
  } else {
    box.textContent += `\n[${stamp}] ${line}`;
  }
  box.scrollTop = box.scrollHeight;
}

function setBusy(busy) {
  isBusy = busy;
  document.querySelectorAll("button").forEach((b) => {
    if (b.id !== "btn-clear-log" && b.id !== "btn-lang" && !b.closest("dialog")) {
      b.disabled = busy;
    }
  });
  if (!busy) {
    applySmartUI();
  }
}

async function refreshStatus() {
  try {
    const st = await invoke("get_system_status");
    lastStatus = st;
    document.getElementById("val-app").textContent = `v${st.app_version}`;
    document.getElementById("val-plugin").textContent =
      st.plugin_version ? `v${st.plugin_version}` : t("not_installed");
    document.getElementById("val-repo").textContent =
      st.repo_cloned && st.local_commit ? `#${st.local_commit}` : t("not_cloned");

    if (st.vram_used_mb !== null && st.vram_total_mb !== null && st.vram_total_mb > 0) {
      document.getElementById("val-vram").textContent = `${st.vram_used_mb} MB / ${st.vram_total_mb} MB`;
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

    const pillLc = document.getElementById("pill-lc");
    pillLc.className = `pill ${st.lc_numeric_active ? "ok" : ""}`;
    pillLc.textContent = st.lc_numeric_active ? "LC_NUMERIC=C ✓" : "LC_NUMERIC=C: OFF";

    const pillGp = document.getElementById("pill-gp");
    pillGp.className = `pill ${st.global_pause_active ? "ok" : ""}`;
    pillGp.textContent = st.global_pause_active
      ? (lang === "pt" ? "Pausa Global: ON" : "Global Pause: ON")
      : (lang === "pt" ? "Pausa Global: OFF" : "Global Pause: OFF");

    const pillAutoGm = document.getElementById("pill-auto-gm");
    pillAutoGm.className = `pill ${st.auto_game_mode_active ? "ok" : ""}`;
    pillAutoGm.textContent = st.auto_game_mode_active ? "Auto: ON" : "Auto: OFF";

    const pillGm = document.getElementById("pill-gm");
    const gmOn = st.game_mode_installed && st.game_mode_active;
    pillGm.className = `pill ${gmOn ? "ok" : ""}`;
    pillGm.textContent = st.game_mode_installed
      ? (gmOn
          ? (lang === "pt" ? "Modo Jogo: ON" : "Game Mode: ON")
          : (lang === "pt" ? "Modo Jogo: OFF" : "Game Mode: OFF"))
      : (lang === "pt" ? "Modo Jogo: OFF" : "Game Mode: OFF");

    applySmartUI();
  } catch (err) {
    appendLog(`Erro ao ler status: ${err}`);
  }
}

async function refreshUpdates(silent = false) {
  if (!silent) {
    appendLog(lang === "pt" ? "Verificando atualizações no GitHub..." : "Checking GitHub for updates...");
  }
  try {
    const u = await invoke("check_updates");
    lastUpdates = u;
    lastCheckTime = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });

    // Repo update banner
    const bannerRepo = document.getElementById("banner-repo");
    const repoDetail = document.getElementById("banner-repo-detail");
    if (u.repo_update_available && u.remote_commit) {
      bannerRepo.classList.remove("hidden");
      const loc = u.local_commit ? `#${u.local_commit}` : t("not_cloned");
      repoDetail.textContent = `${loc} → #${u.remote_commit}`;
      document.getElementById("sub-repo").textContent = `${t("update_avail")} (#${u.remote_commit})`;
    } else {
      bannerRepo.classList.add("hidden");
      document.getElementById("sub-repo").textContent = u.remote_commit
        ? `${t("up_to_date")} (#${u.remote_commit})`
        : "RixusDev/wallpaper-engine-kde-linux-guide";
    }

    // App update banner
    const bannerApp = document.getElementById("banner-app");
    const appDetail = document.getElementById("banner-app-detail");
    if (u.app_update_available && u.latest_app_tag) {
      bannerApp.classList.remove("hidden");
      appDetail.textContent = `v${u.app_version} → ${u.latest_app_tag}`;
      document.getElementById("sub-app").textContent = `${t("update_avail")}: ${u.latest_app_tag}`;
    } else {
      bannerApp.classList.add("hidden");
      document.getElementById("sub-app").textContent = u.latest_app_tag
        ? `${t("up_to_date")} (${u.latest_app_tag})`
        : t("up_to_date");
    }

    // Plugin status subtext
    if (u.latest_plugin_tag) {
      document.getElementById("sub-plugin").textContent = u.plugin_update_available
        ? `${t("update_avail")}: ${u.latest_plugin_tag}`
        : `${t("up_to_date")} (${u.latest_plugin_tag})`;
    }

    applySmartUI();

    if (u.error) {
      appendLog(`Aviso: ${u.error}`);
    } else if (!silent) {
      appendLog(lang === "pt" ? "Verificação de atualizações concluída." : "Update check finished.");
    }
  } catch (err) {
    appendLog(`Erro ao verificar atualizações: ${err}`);
  }
}

async function runAction(cmdName, label, args = undefined) {
  setBusy(true);
  appendLog(`${label}...`);
  try {
    const res = args !== undefined ? await invoke(cmdName, args) : await invoke(cmdName);
    appendLog(`${res.ok ? "✓" : "✗"} ${actionMsg(res)}`);
    if (res.output) {
      appendLog(res.output);
    }
  } catch (err) {
    appendLog(`✗ ${err}`);
  } finally {
    setBusy(false);
    await refreshStatus();
    if (
      cmdName === "update_repository" ||
      cmdName === "uninstall_repository" ||
      cmdName === "update_app" ||
      cmdName === "install_or_update_plugin" ||
      cmdName === "uninstall_plugin"
    ) {
      await refreshUpdates(true);
    }
  }
}

async function runUpdateAllSafe() {
  const pending = getPendingUpdatesList();
  if (pending.length === 0) return;

  setBusy(true);
  appendLog(lang === "pt" ? "Iniciando atualização completa em ordem segura..." : "Starting full update in safe order...");
  try {
    if (pending.includes("repo")) {
      appendLog(lang === "pt" ? "1/3 • Atualizando repositório..." : "1/3 • Updating repository...");
      const r1 = await invoke("update_repository");
      appendLog(`${r1.ok ? "✓" : "✗"} ${actionMsg(r1)}`);
      if (!r1.ok) throw new Error(r1.output || actionMsg(r1));
    }
    if (pending.includes("plugin")) {
      appendLog(lang === "pt" ? "2/3 • Atualizando plugin KDE..." : "2/3 • Updating KDE plugin...");
      const r2 = await invoke("install_or_update_plugin");
      appendLog(`${r2.ok ? "✓" : "✗"} ${actionMsg(r2)}`);
      if (!r2.ok) throw new Error(r2.output || actionMsg(r2));
    }
    if (pending.includes("app")) {
      appendLog(lang === "pt" ? "3/3 • Atualizando aplicativo..." : "3/3 • Updating app...");
      const r3 = await invoke("update_app");
      appendLog(`${r3.ok ? "✓" : "✗"} ${actionMsg(r3)}`);
      if (!r3.ok) throw new Error(r3.output || actionMsg(r3));
    }
    appendLog(lang === "pt" ? "✓ Todas as atualizações concluídas com sucesso!" : "✓ All updates completed safely!");
  } catch (err) {
    appendLog(`✗ Atualização interrompida por segurança: ${err}`);
  } finally {
    setBusy(false);
    await refreshStatus();
    await refreshUpdates(true);
  }
}

document.getElementById("btn-lang").addEventListener("click", () => {
  lang = lang === "pt" ? "en" : "pt";
  try {
    localStorage.setItem("we_kde_lang", lang);
  } catch (_) {}
  applyLang();
  refreshStatus();
});

document.getElementById("btn-open-repo").addEventListener("click", () => {
  invoke("open_url", { url: REPO_URL });
});

document.getElementById("btn-check-updates").addEventListener("click", async () => {
  setBusy(true);
  await refreshStatus();
  await refreshUpdates(false);
  setBusy(false);
});

document.getElementById("btn-update-all").addEventListener("click", runUpdateAllSafe);
document.getElementById("btn-update-all-banner").addEventListener("click", runUpdateAllSafe);

document.getElementById("btn-update-repo").addEventListener("click", () =>
  runAction("update_repository", t("btn_update_repo"))
);
document.getElementById("btn-sync-repo").addEventListener("click", () =>
  runAction("update_repository", lastStatus && lastStatus.repo_cloned ? t("btn_update_repo") : t("btn_download_repo"))
);
document.getElementById("btn-uninstall-repo").addEventListener("click", () =>
  runAction("uninstall_repository", t("btn_un_repo"))
);

document.getElementById("btn-update-app").addEventListener("click", () =>
  runAction("update_app", t("btn_update_app"))
);
document.getElementById("btn-sync-app").addEventListener("click", () =>
  runAction("update_app", t("btn_update_app"))
);

document.getElementById("btn-install-plugin").addEventListener("click", () =>
  runAction("install_or_update_plugin", t("btn_install_plugin"))
);
document.getElementById("btn-uninstall-plugin").addEventListener("click", () =>
  runAction("uninstall_plugin", t("btn_un_plugin"))
);

// Distinct Toggle Switches
document.getElementById("switch-auto-gm").addEventListener("click", () => {
  const nextEnable = !(lastStatus && lastStatus.auto_game_mode_active);
  runAction("set_auto_game_mode", t("act_auto_gm_title"), { enable: nextEnable });
});
document.getElementById("switch-gm").addEventListener("click", () =>
  runAction("toggle_game_mode", t("act_gm_toggle_title"))
);
document.getElementById("switch-gp").addEventListener("click", () => {
  const nextEnable = !(lastStatus && lastStatus.global_pause_active);
  runAction("set_global_pause", t("act_gp_title"), { enable: nextEnable });
});

document.getElementById("btn-lc-fix").addEventListener("click", () =>
  runAction("apply_lc_numeric_fix", t("btn_apply_fix"))
);
document.getElementById("btn-lc-remove").addEventListener("click", () =>
  runAction("remove_lc_numeric_fix", t("btn_un_lc"))
);

document.getElementById("btn-install-gm").addEventListener("click", () =>
  runAction("install_game_mode", t("btn_install_gm"))
);
document.getElementById("btn-uninstall-gm").addEventListener("click", () =>
  runAction("uninstall_game_mode", t("btn_un_gm"))
);

document.getElementById("btn-clear-cache").addEventListener("click", () =>
  runAction("clear_cache_and_restart", t("btn_clear_cache"))
);

const confirmDialog = document.getElementById("confirm-dialog");
document.getElementById("btn-uninstall-all").addEventListener("click", () => {
  confirmDialog.showModal();
});
document.getElementById("btn-modal-cancel").addEventListener("click", () => {
  confirmDialog.close();
});
document.getElementById("btn-modal-confirm").addEventListener("click", () => {
  confirmDialog.close();
  runAction("uninstall_all_safe", t("btn_uninstall_all"));
});

document.getElementById("btn-clear-log").addEventListener("click", () => {
  document.getElementById("log-output").textContent = lang === "pt" ? "Pronto." : "Ready.";
});

// Copy Diagnostics button
document.getElementById("btn-copy-diag").addEventListener("click", async () => {
  const btn = document.getElementById("btn-copy-diag");
  try {
    const report = await invoke("generate_diagnostics");
    await navigator.clipboard.writeText(report);
    btn.textContent = t("btn_diag_copied");
    appendLog(lang === "pt" ? "✓ Diagnóstico copiado para a área de transferência (sem dados pessoais)." : "✓ Diagnostics copied to clipboard (no personal data).");
    setTimeout(() => {
      btn.textContent = t("btn_copy_diag");
    }, 2200);
  } catch (err) {
    appendLog(`✗ ${err}`);
  }
});

// Custom Game Mode Shortcut Recorder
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

  let mainKey = e.key;
  if (mainKey === " ") mainKey = "Space";
  else if (mainKey.length === 1) mainKey = mainKey.toUpperCase();

  const isFn = /^F([1-9]|1[0-2])$/i.test(mainKey) || mainKey === "Pause";
  if (parts.length === 0 && !isFn) {
    return null;
  }
  parts.push(mainKey);
  return parts.join("+");
}

document.getElementById("btn-change-shortcut").addEventListener("click", () => {
  if (isRecordingShortcut) {
    stopShortcutRecording();
    return;
  }
  isRecordingShortcut = true;
  const btn = document.getElementById("btn-change-shortcut");
  btn.classList.add("btn-recording");
  btn.textContent = t("btn_recording_shortcut");
});

window.addEventListener("keydown", (e) => {
  if (!isRecordingShortcut) return;
  e.preventDefault();
  e.stopPropagation();

  if (e.key === "Escape") {
    stopShortcutRecording();
    return;
  }

  const combo = keyEventToShortcut(e);
  if (!combo) return;

  stopShortcutRecording();
  runAction("set_game_mode_shortcut", t("btn_change_shortcut"), { shortcut: combo });
}, true);

document.getElementById("btn-reset-shortcut").addEventListener("click", () => {
  stopShortcutRecording();
  runAction("set_game_mode_shortcut", t("btn_reset_shortcut"), { shortcut: "default" });
});

// Check updates immediately on open, every 15 minutes while open, and live VRAM every 4s
applyLang();
refreshStatus().then(() => refreshUpdates(false));
setInterval(refreshStatus, 4000);
setInterval(() => refreshUpdates(true), AUTO_CHECK_MS);
