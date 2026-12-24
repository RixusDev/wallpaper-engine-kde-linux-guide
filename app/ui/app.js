const invoke = window.__TAURI__.core.invoke;

const REPO_URL = "https://github.com/RixusDev/wallpaper-engine-kde-linux-guide";
const AUTO_CHECK_MS = 15 * 60 * 1000; // 15 minutes

const I18N = {
  pt: {
    subtitle: "Instalador, otimizador e atualizador para KDE Plasma 6",
    check_updates: "Verificar atualizações",
    repo_update_title: "Atualização disponível no repositório Git!",
    app_update_title: "Nova versão do aplicativo disponível!",
    btn_download_repo: "Baixar Repositório",
    btn_update_repo: "Atualizar Repositório",
    btn_update_app: "Atualizar Aplicativo",
    btn_install_plugin: "Instalar Plugin",
    btn_update_plugin: "Atualizar Plugin",
    btn_uninstall: "Desinstalar",
    btn_remove: "Remover",
    card_plugin: "Plugin KDE",
    card_repo: "Repositório Local",
    card_vram: "GPU / VRAM",
    card_app: "Versão do App",
    checking: "Verificando...",
    actions_title: "Instalação, Correções e Manutenção",
    act_repo_title: "Repositório Local (Guia + Scripts)",
    act_repo_desc: "Clona ou sincroniza os scripts em ~/.local/share/wallpaper-engine-kde-linux-guide.",
    act_app_title: "Atualização do Aplicativo",
    act_app_desc: "Baixa a última versão compilada do GitHub Releases (ou recompila do repositório local).",
    act_plugin_title: "Plugin KDE (Arch/CachyOS)",
    act_plugin_desc: "Baixa o pacote mais recente do CaptSilver, remove cópias antigas em ~/.local e reinicia o Plasma.",
    act_lc_title: "Fix LC_NUMERIC=C (Opcional)",
    act_lc_desc: "Corrige efeitos acelerados em sistemas com vírgula decimal (pt_BR, etc.).",
    btn_apply_fix: "Aplicar Fix",
    act_gm_install_title: "Modo Jogo — Atalho Ctrl+Shift+' (Opcional)",
    act_gm_install_desc: "Instala o script de alternância via qdbus6 e registra o atalho global no KDE Plasma 6.",
    btn_install_gm: "Instalar Modo Jogo",
    act_gm_toggle_title: "Alternar Modo Jogo Agora",
    act_gm_toggle_desc: "Alterna instantaneamente entre Wallpaper Engine e imagem estática para liberar VRAM.",
    btn_toggle_gm: "Alternar Modo Jogo",
    act_cache_title: "Limpar Cache de Shaders e Reiniciar Plasma",
    act_cache_desc: "Limpa ~/.cache/wescene-renderer e reinicia o plasma-plasmashell.service.",
    btn_clear_cache: "Limpar e Reiniciar",
    act_uninstall_all_title: "Desinstalar Tudo (Seguro)",
    act_uninstall_all_desc: "Remove este app, o atalho do menu, Modo Jogo, fix LC_NUMERIC=C e o repositório local. Não apaga wallpapers do Steam.",
    btn_uninstall_all: "Desinstalar Tudo",
    log_title: "Log de Execução",
    btn_clear_log: "Limpar",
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
    subtitle: "Installer, optimizer, and updater for KDE Plasma 6",
    check_updates: "Check updates",
    repo_update_title: "Git repository update available!",
    app_update_title: "New application version available!",
    btn_download_repo: "Download Repository",
    btn_update_repo: "Update Repository",
    btn_update_app: "Update App",
    btn_install_plugin: "Install Plugin",
    btn_update_plugin: "Update Plugin",
    btn_uninstall: "Uninstall",
    btn_remove: "Remove",
    card_plugin: "KDE Plugin",
    card_repo: "Local Repository",
    card_vram: "GPU / VRAM",
    card_app: "App Version",
    checking: "Checking...",
    actions_title: "Setup, Fixes & Maintenance",
    act_repo_title: "Local Repository (Guide + Scripts)",
    act_repo_desc: "Clones or syncs the scripts into ~/.local/share/wallpaper-engine-kde-linux-guide.",
    act_app_title: "Application Update",
    act_app_desc: "Downloads the latest prebuilt release from GitHub Releases (or rebuilds from local repo).",
    act_plugin_title: "KDE Plugin (Arch/CachyOS)",
    act_plugin_desc: "Downloads the latest CaptSilver package, removes stale ~/.local copies, and restarts Plasma.",
    act_lc_title: "LC_NUMERIC=C Fix (Optional)",
    act_lc_desc: "Fixes sped-up effects on comma-decimal locales (pt_BR, de_DE, fr_FR, etc.).",
    btn_apply_fix: "Apply Fix",
    act_gm_install_title: "Game Mode — Ctrl+Shift+' Shortcut (Optional)",
    act_gm_install_desc: "Installs the qdbus6 toggle script and registers the global shortcut in KDE Plasma 6.",
    btn_install_gm: "Install Game Mode",
    act_gm_toggle_title: "Toggle Game Mode Now",
    act_gm_toggle_desc: "Instantly switches between Wallpaper Engine and static image to free VRAM.",
    btn_toggle_gm: "Toggle Game Mode",
    act_cache_title: "Clear Shader Cache & Restart Plasma",
    act_cache_desc: "Clears ~/.cache/wescene-renderer and restarts plasma-plasmashell.service.",
    btn_clear_cache: "Clear & Restart",
    act_uninstall_all_title: "Uninstall Everything (Safe)",
    act_uninstall_all_desc: "Removes this app, menu shortcut, Game Mode, LC_NUMERIC=C fix, and local repo. Steam wallpapers are NOT deleted.",
    btn_uninstall_all: "Uninstall All",
    log_title: "Activity Log",
    btn_clear_log: "Clear",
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

let lang = "pt";
let lastStatus = null;
let lastUpdates = null;
let lastCheckTime = null;
let isBusy = false;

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

function applySmartButtons() {
  if (isBusy) return;

  // 1. Repository button + uninstall
  const btnRepo = document.getElementById("btn-sync-repo");
  const btnUnRepo = document.getElementById("btn-uninstall-repo");
  const repoCloned = lastStatus ? lastStatus.repo_cloned : false;
  const repoNeedsUpdate = lastUpdates ? lastUpdates.repo_update_available : false;

  if (!repoCloned) {
    btnRepo.disabled = false;
    btnRepo.className = "btn btn-primary";
    btnRepo.textContent = t("btn_download_repo");
    btnUnRepo.classList.add("hidden");
  } else if (repoNeedsUpdate) {
    btnRepo.disabled = false;
    btnRepo.className = "btn btn-primary";
    btnRepo.textContent = t("btn_update_repo");
    btnUnRepo.classList.remove("hidden");
  } else {
    btnRepo.disabled = true;
    btnRepo.className = "btn btn-uptodate";
    btnRepo.textContent = t("repo_uptodate_btn");
    btnUnRepo.classList.remove("hidden");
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

  // 3. KDE Plugin button + uninstall
  const btnPlugin = document.getElementById("btn-install-plugin");
  const btnUnPlugin = document.getElementById("btn-uninstall-plugin");
  const pluginInstalled = lastStatus ? Boolean(lastStatus.plugin_version) : false;
  const pluginNeedsUpdate = lastUpdates ? lastUpdates.plugin_update_available : false;

  if (!pluginInstalled) {
    btnPlugin.disabled = false;
    btnPlugin.className = "btn btn-secondary";
    btnPlugin.textContent = t("btn_install_plugin");
    btnUnPlugin.classList.add("hidden");
  } else if (pluginNeedsUpdate) {
    btnPlugin.disabled = false;
    btnPlugin.className = "btn btn-primary";
    btnPlugin.textContent = t("btn_update_plugin");
    btnUnPlugin.classList.remove("hidden");
  } else {
    btnPlugin.disabled = true;
    btnPlugin.className = "btn btn-uptodate";
    btnPlugin.textContent = t("plugin_uptodate_btn");
    btnUnPlugin.classList.remove("hidden");
  }

  // 4. LC_NUMERIC=C button + remove
  const btnLc = document.getElementById("btn-lc-fix");
  const btnLcRem = document.getElementById("btn-lc-remove");
  const lcActive = lastStatus ? lastStatus.lc_numeric_active : false;
  if (lcActive) {
    btnLc.disabled = true;
    btnLc.className = "btn btn-uptodate";
    btnLc.textContent = t("lc_applied_btn");
    btnLcRem.classList.remove("hidden");
  } else {
    btnLc.disabled = false;
    btnLc.className = "btn btn-secondary";
    btnLc.textContent = t("btn_apply_fix");
    btnLcRem.classList.add("hidden");
  }

  // 5. Game Mode install button + uninstall
  const btnGm = document.getElementById("btn-install-gm");
  const btnUnGm = document.getElementById("btn-uninstall-gm");
  const gmInstalled = lastStatus ? lastStatus.game_mode_installed : false;
  if (gmInstalled) {
    btnGm.disabled = true;
    btnGm.className = "btn btn-uptodate";
    btnGm.textContent = t("gm_installed_btn");
    btnUnGm.classList.remove("hidden");
  } else {
    btnGm.disabled = false;
    btnGm.className = "btn btn-secondary";
    btnGm.textContent = t("btn_install_gm");
    btnUnGm.classList.add("hidden");
  }

  updateFooterAutoCheck();
}

function applyLang() {
  document.documentElement.lang = lang === "pt" ? "pt-BR" : "en";
  document.getElementById("btn-lang").textContent = lang === "pt" ? "EN" : "PT";
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    el.textContent = t(key);
  });
  applySmartButtons();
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
    applySmartButtons();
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

    if (st.vram_used_mb !== null && st.vram_total_mb !== null) {
      document.getElementById("val-vram").textContent = `${st.vram_used_mb} MB`;
      const pct = st.gpu_busy_percent !== null ? ` • GPU ${st.gpu_busy_percent}%` : "";
      document.getElementById("sub-vram").textContent = `Total: ${st.vram_total_mb} MB${pct}`;
    } else {
      document.getElementById("val-vram").textContent = "N/A";
      document.getElementById("sub-vram").textContent = "DRM sysfs unavailable";
    }

    const pillLc = document.getElementById("pill-lc");
    pillLc.className = `pill ${st.lc_numeric_active ? "ok" : "warn"}`;
    pillLc.textContent = st.lc_numeric_active ? "LC_NUMERIC=C ✓" : "LC_NUMERIC=C ✗";

    const pillGm = document.getElementById("pill-gm");
    pillGm.className = `pill ${st.game_mode_installed ? "ok" : "warn"}`;
    pillGm.textContent = st.game_mode_installed
      ? st.game_mode_active
        ? "Modo Jogo: ON"
        : "Modo Jogo: Ready ✓"
      : "Modo Jogo ✗";

    applySmartButtons();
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
      repoDetail.textContent = `${loc} → #${u.remote_commit} (${u.remote_commit_date || ""}): ${u.remote_commit_message || ""}`;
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

    applySmartButtons();

    if (u.error) {
      appendLog(`Aviso: ${u.error}`);
    } else if (!silent) {
      appendLog(lang === "pt" ? "Verificação de atualizações concluída." : "Update check finished.");
    }
  } catch (err) {
    appendLog(`Erro ao verificar atualizações: ${err}`);
  }
}

async function runAction(cmdName, label) {
  setBusy(true);
  appendLog(`${label}...`);
  try {
    const res = await invoke(cmdName);
    appendLog(`${res.ok ? "✓" : "✗"} ${res.message}`);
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

document.getElementById("btn-lang").addEventListener("click", () => {
  lang = lang === "pt" ? "en" : "pt";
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

document.getElementById("btn-update-repo").addEventListener("click", () =>
  runAction("update_repository", t("btn_update_repo"))
);
document.getElementById("btn-sync-repo").addEventListener("click", () =>
  runAction("update_repository", lastStatus && lastStatus.repo_cloned ? t("btn_update_repo") : t("btn_download_repo"))
);
document.getElementById("btn-uninstall-repo").addEventListener("click", () =>
  runAction("uninstall_repository", t("btn_uninstall"))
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
  runAction("uninstall_plugin", t("btn_uninstall"))
);

document.getElementById("btn-lc-fix").addEventListener("click", () =>
  runAction("apply_lc_numeric_fix", t("btn_apply_fix"))
);
document.getElementById("btn-lc-remove").addEventListener("click", () =>
  runAction("remove_lc_numeric_fix", t("btn_remove"))
);

document.getElementById("btn-install-gm").addEventListener("click", () =>
  runAction("install_game_mode", t("btn_install_gm"))
);
document.getElementById("btn-uninstall-gm").addEventListener("click", () =>
  runAction("uninstall_game_mode", t("btn_uninstall"))
);

document.getElementById("btn-toggle-gm").addEventListener("click", () =>
  runAction("toggle_game_mode", t("btn_toggle_gm"))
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

// Check updates immediately on open, every 15 minutes while open, and live VRAM every 4s
applyLang();
refreshStatus().then(() => refreshUpdates(false));
setInterval(refreshStatus, 4000);
setInterval(() => refreshUpdates(true), AUTO_CHECK_MS);
