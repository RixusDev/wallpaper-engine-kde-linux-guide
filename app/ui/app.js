const invoke = window.__TAURI__.core.invoke;

const REPO_URL = "https://github.com/RixusDev/wallpaper-engine-kde-linux-guide";

const I18N = {
  pt: {
    subtitle: "Instalador, otimizador e atualizador para KDE Plasma 6",
    check_updates: "Verificar atualizações",
    repo_update_title: "Atualização disponível no repositório Git!",
    app_update_title: "Nova versão do aplicativo disponível!",
    btn_update_repo: "Atualizar Repositório",
    btn_update_app: "Atualizar Aplicativo",
    card_plugin: "Plugin KDE",
    card_repo: "Repositório Local",
    card_vram: "GPU / VRAM",
    card_app: "Versão do App",
    checking: "Verificando...",
    actions_title: "Instalação, Correções e Manutenção",
    act_repo_title: "Baixar / Atualizar Repositório",
    act_repo_desc: "Clona ou sincroniza o guia e scripts oficiais em ~/.local/share/wallpaper-engine-kde-linux-guide.",
    act_app_title: "Atualizar Aplicativo",
    act_app_desc: "Baixa a última versão compilada do GitHub Releases (ou recompila do repositório local).",
    act_plugin_title: "Instalar / Atualizar Plugin KDE (Arch/CachyOS)",
    act_plugin_desc: "Baixa o pacote mais recente do CaptSilver, remove cópias antigas em ~/.local e reinicia o Plasma.",
    btn_install_plugin: "Instalar / Atualizar Plugin",
    act_lc_title: "Aplicar Fix LC_NUMERIC=C",
    act_lc_desc: "Corrige efeitos acelerados em sistemas com vírgula decimal (pt_BR, etc.).",
    btn_apply_fix: "Aplicar Fix",
    act_gm_install_title: "Instalar Modo Jogo (Ctrl+Shift+')",
    act_gm_install_desc: "Instala o script de alternância via qdbus6 e registra o atalho global no KDE Plasma 6.",
    btn_install_gm: "Instalar Modo Jogo",
    act_gm_toggle_title: "Alternar Modo Jogo Agora",
    act_gm_toggle_desc: "Alterna instantaneamente entre Wallpaper Engine e imagem estática para liberar VRAM.",
    btn_toggle_gm: "Alternar Modo Jogo",
    act_cache_title: "Limpar Cache de Shaders e Reiniciar Plasma",
    act_cache_desc: "Limpa ~/.cache/wescene-renderer e reinicia o plasma-plasmashell.service.",
    btn_clear_cache: "Limpar e Reiniciar",
    log_title: "Log de Execução",
    btn_clear_log: "Limpar",
    footer_ai: "Feito com assistência de IA para a comunidade KDE/Linux",
    not_installed: "Não instalado",
    not_cloned: "Não baixado",
    up_to_date: "Atualizado",
    update_avail: "Atualização disponível",
    repo_uptodate_btn: "Repositório atualizado ✓",
    app_uptodate_btn: "Aplicativo atualizado ✓",
    plugin_uptodate_btn: "Plugin atualizado ✓",
    running: "Executando...",
  },
  en: {
    subtitle: "Installer, optimizer, and updater for KDE Plasma 6",
    check_updates: "Check updates",
    repo_update_title: "Git repository update available!",
    app_update_title: "New application version available!",
    btn_update_repo: "Update Repository",
    btn_update_app: "Update App",
    card_plugin: "KDE Plugin",
    card_repo: "Local Repository",
    card_vram: "GPU / VRAM",
    card_app: "App Version",
    checking: "Checking...",
    actions_title: "Setup, Fixes & Maintenance",
    act_repo_title: "Download / Update Repository",
    act_repo_desc: "Clones or syncs the official guide and scripts into ~/.local/share/wallpaper-engine-kde-linux-guide.",
    act_app_title: "Update Application",
    act_app_desc: "Downloads the latest prebuilt release from GitHub Releases (or rebuilds from local repo).",
    act_plugin_title: "Install / Update KDE Plugin (Arch/CachyOS)",
    act_plugin_desc: "Downloads the latest CaptSilver package, removes stale ~/.local copies, and restarts Plasma.",
    btn_install_plugin: "Install / Update Plugin",
    act_lc_title: "Apply LC_NUMERIC=C Fix",
    act_lc_desc: "Fixes sped-up effects on comma-decimal locales (pt_BR, de_DE, fr_FR, etc.).",
    btn_apply_fix: "Apply Fix",
    act_gm_install_title: "Install Game Mode (Ctrl+Shift+')",
    act_gm_install_desc: "Installs the qdbus6 toggle script and registers the global shortcut in KDE Plasma 6.",
    btn_install_gm: "Install Game Mode",
    act_gm_toggle_title: "Toggle Game Mode Now",
    act_gm_toggle_desc: "Instantly switches between Wallpaper Engine and static image to free VRAM.",
    btn_toggle_gm: "Toggle Game Mode",
    act_cache_title: "Clear Shader Cache & Restart Plasma",
    act_cache_desc: "Clears ~/.cache/wescene-renderer and restarts plasma-plasmashell.service.",
    btn_clear_cache: "Clear & Restart",
    log_title: "Activity Log",
    btn_clear_log: "Clear",
    footer_ai: "Built with AI assistance for the KDE/Linux community",
    not_installed: "Not installed",
    not_cloned: "Not downloaded",
    up_to_date: "Up to date",
    update_avail: "Update available",
    repo_uptodate_btn: "Repository up to date ✓",
    app_uptodate_btn: "App up to date ✓",
    plugin_uptodate_btn: "Plugin up to date ✓",
    running: "Running...",
  },
};

let lang = "pt";
let lastUpdates = null;

function applyUpdateButtons() {
  if (!lastUpdates) return;
  const u = lastUpdates;

  const btnRepo = document.getElementById("btn-sync-repo");
  if (u.repo_update_available) {
    btnRepo.disabled = false;
    btnRepo.className = "btn btn-primary";
    btnRepo.textContent = t("btn_update_repo");
  } else {
    btnRepo.disabled = true;
    btnRepo.className = "btn btn-uptodate";
    btnRepo.textContent = t("repo_uptodate_btn");
  }

  const btnApp = document.getElementById("btn-sync-app");
  if (u.app_update_available) {
    btnApp.disabled = false;
    btnApp.className = "btn btn-accent";
    btnApp.textContent = t("btn_update_app");
  } else {
    btnApp.disabled = true;
    btnApp.className = "btn btn-uptodate";
    btnApp.textContent = t("app_uptodate_btn");
  }

  const btnPlugin = document.getElementById("btn-install-plugin");
  if (u.plugin_update_available || !u.installed_plugin_version) {
    btnPlugin.disabled = false;
    btnPlugin.className = "btn btn-secondary";
    btnPlugin.textContent = t("btn_install_plugin");
  } else {
    btnPlugin.disabled = true;
    btnPlugin.className = "btn btn-uptodate";
    btnPlugin.textContent = t("plugin_uptodate_btn");
  }
}

function t(key) {
  return (I18N[lang] && I18N[lang][key]) || key;
}

function applyLang() {
  document.documentElement.lang = lang === "pt" ? "pt-BR" : "en";
  document.getElementById("btn-lang").textContent = lang === "pt" ? "EN" : "PT";
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    el.textContent = t(key);
  });
  applyUpdateButtons();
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
  document.querySelectorAll("button").forEach((b) => {
    if (b.id !== "btn-clear-log" && b.id !== "btn-lang") {
      b.disabled = busy;
    }
  });
  if (!busy) {
    applyUpdateButtons();
  }
}

async function refreshStatus() {
  try {
    const st = await invoke("get_system_status");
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
  } catch (err) {
    appendLog(`Erro ao ler status: ${err}`);
  }
}

async function refreshUpdates() {
  appendLog(lang === "pt" ? "Verificando atualizações no GitHub..." : "Checking GitHub for updates...");
  try {
    const u = await invoke("check_updates");
    lastUpdates = u;
    applyUpdateButtons();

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

    if (u.error) {
      appendLog(`Aviso: ${u.error}`);
    } else {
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
    if (cmdName === "update_repository" || cmdName === "update_app" || cmdName === "install_or_update_plugin") {
      await refreshUpdates();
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
  await refreshUpdates();
  setBusy(false);
});

document.getElementById("btn-update-repo").addEventListener("click", () =>
  runAction("update_repository", t("btn_update_repo"))
);
document.getElementById("btn-sync-repo").addEventListener("click", () =>
  runAction("update_repository", t("btn_update_repo"))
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
document.getElementById("btn-lc-fix").addEventListener("click", () =>
  runAction("apply_lc_numeric_fix", t("btn_apply_fix"))
);
document.getElementById("btn-install-gm").addEventListener("click", () =>
  runAction("install_game_mode", t("btn_install_gm"))
);
document.getElementById("btn-toggle-gm").addEventListener("click", () =>
  runAction("toggle_game_mode", t("btn_toggle_gm"))
);
document.getElementById("btn-clear-cache").addEventListener("click", () =>
  runAction("clear_cache_and_restart", t("btn_clear_cache"))
);
document.getElementById("btn-clear-log").addEventListener("click", () => {
  document.getElementById("log-output").textContent = lang === "pt" ? "Pronto." : "Ready.";
});

// Initial load + live VRAM refresh every 4s
applyLang();
refreshStatus().then(refreshUpdates);
setInterval(refreshStatus, 4000);
