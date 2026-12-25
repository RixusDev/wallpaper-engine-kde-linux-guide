#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod common;
mod desktop;
mod status;
mod uninstall;
mod update;

use common::ActionResult;
use status::SystemStatus;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};
use update::UpdateStatus;

async fn spawn_action<F>(f: F) -> ActionResult
where
    F: FnOnce() -> ActionResult + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .unwrap_or_else(|e| {
            ActionResult::err(
                "Erro interno ao executar tarefa em segundo plano.",
                "Internal error while running background task.",
                e.to_string(),
            )
        })
}

#[tauri::command]
async fn get_system_status() -> Result<SystemStatus, String> {
    tauri::async_runtime::spawn_blocking(status::get_system_status_sync)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn generate_diagnostics() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(status::generate_diagnostics_sync)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn check_updates() -> Result<UpdateStatus, String> {
    tauri::async_runtime::spawn_blocking(update::check_updates_sync)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_repository() -> ActionResult {
    spawn_action(update::update_repository_sync).await
}

#[tauri::command]
async fn update_app() -> ActionResult {
    spawn_action(update::update_app_sync).await
}

#[tauri::command]
async fn install_or_update_plugin() -> ActionResult {
    spawn_action(update::install_or_update_plugin_sync).await
}

#[tauri::command]
async fn set_global_pause(enable: bool) -> ActionResult {
    spawn_action(move || actions::set_global_pause_sync(enable)).await
}

#[tauri::command]
async fn apply_lc_numeric_fix() -> ActionResult {
    spawn_action(actions::apply_lc_numeric_fix_sync).await
}

#[tauri::command]
async fn install_game_mode() -> ActionResult {
    spawn_action(actions::install_game_mode_sync).await
}

#[tauri::command]
async fn set_game_mode_shortcut(shortcut: String) -> ActionResult {
    spawn_action(move || actions::set_game_mode_shortcut_sync(shortcut)).await
}

#[tauri::command]
async fn set_auto_game_mode(enable: bool) -> ActionResult {
    spawn_action(move || actions::set_auto_game_mode_sync(enable)).await
}

#[tauri::command]
async fn apply_gamer_preset(fps: u32, msaa_off: bool) -> ActionResult {
    spawn_action(move || actions::apply_gamer_preset_sync(fps, msaa_off)).await
}

#[tauri::command]
async fn save_autogame_settings(
    exceptions: Vec<String>,
    restore_delay_sec: u32,
) -> ActionResult {
    spawn_action(move || actions::save_autogame_settings_sync(exceptions, restore_delay_sec)).await
}

#[tauri::command]
async fn restore_game_mode() -> ActionResult {
    spawn_action(actions::restore_game_mode_sync).await
}

#[tauri::command]
async fn enable_safe_mode() -> ActionResult {
    spawn_action(actions::enable_safe_mode_sync).await
}

#[tauri::command]
async fn set_battery_mode(enable: bool) -> ActionResult {
    spawn_action(move || actions::set_battery_mode_sync(enable)).await
}

#[tauri::command]
async fn set_minimize_to_tray(enable: bool) -> ActionResult {
    spawn_action(move || actions::set_minimize_to_tray_sync(enable)).await
}

#[tauri::command]
async fn get_autogame_logs() -> ActionResult {
    spawn_action(actions::get_autogame_logs_sync).await
}

#[tauri::command]
async fn run_vram_benchmark() -> Result<actions::VramBenchmarkResult, String> {
    tauri::async_runtime::spawn_blocking(actions::run_vram_benchmark_sync)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn toggle_game_mode() -> ActionResult {
    spawn_action(actions::toggle_game_mode_sync).await
}

#[tauri::command]
async fn clear_cache_and_restart() -> ActionResult {
    spawn_action(actions::clear_cache_and_restart_sync).await
}

#[tauri::command]
async fn clear_safe_cache() -> ActionResult {
    spawn_action(actions::clear_safe_cache_sync).await
}

#[tauri::command]
async fn clear_safe_temp() -> ActionResult {
    spawn_action(actions::clear_safe_temp_sync).await
}

#[tauri::command]
async fn clear_cache_and_temp() -> ActionResult {
    spawn_action(actions::clear_cache_and_temp_sync).await
}

#[tauri::command]
async fn clear_gamer_cache() -> ActionResult {
    spawn_action(actions::clear_gamer_cache_sync).await
}

#[tauri::command]
async fn uninstall_repository() -> ActionResult {
    spawn_action(uninstall::uninstall_repository_sync).await
}

#[tauri::command]
async fn uninstall_plugin() -> ActionResult {
    spawn_action(uninstall::uninstall_plugin_sync).await
}

#[tauri::command]
async fn remove_lc_numeric_fix() -> ActionResult {
    spawn_action(uninstall::remove_lc_numeric_fix_sync).await
}

#[tauri::command]
async fn uninstall_game_mode() -> ActionResult {
    spawn_action(uninstall::uninstall_game_mode_sync).await
}

#[tauri::command]
async fn uninstall_all_safe() -> ActionResult {
    spawn_action(uninstall::uninstall_all_safe_sync).await
}

#[tauri::command]
async fn open_url(url: String) -> ActionResult {
    spawn_action(move || actions::open_url_sync(url)).await
}

#[tauri::command]
fn restart_app(app: tauri::AppHandle) -> Result<(), String> {
    let target = std::env::var("APPIMAGE")
        .ok()
        .filter(|s| !s.is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| common::home_dir().join(".local/bin/we-kde-helper"));
    std::process::Command::new(&target)
        .spawn()
        .map_err(|e| format!("Failed to relaunch {}: {}", target.display(), e))?;
    app.exit(0);
    Ok(())
}

fn main() {
    desktop::ensure_desktop_shortcut();
    tauri::Builder::default()
        .setup(|app| {
            let show_item = MenuItemBuilder::with_id("show", "Abrir / Open").build(app)?;
            let toggle_gm =
                MenuItemBuilder::with_id("toggle_gm", "Alternar Modo Jogo / Toggle Game Mode")
                    .build(app)?;
            let quit_item = MenuItemBuilder::with_id("quit", "Sair / Quit").build(app)?;

            let menu = MenuBuilder::new(app)
                .items(&[&show_item, &toggle_gm, &quit_item])
                .build()?;

            let mut tray = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("WallOff")
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.unminimize();
                            let _ = win.set_focus();
                        }
                    }
                    "toggle_gm" => {
                        tauri::async_runtime::spawn_blocking(actions::toggle_game_mode_sync);
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(win) = tray.app_handle().get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.unminimize();
                            let _ = win.set_focus();
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            if let Err(e) = tray.build(app) {
                eprintln!(
                    "System tray icon unavailable (optional — install libayatana-appindicator): {}",
                    e
                );
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if status::is_minimize_to_tray_enabled() {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_system_status,
            generate_diagnostics,
            check_updates,
            update_repository,
            update_app,
            install_or_update_plugin,
            uninstall_plugin,
            uninstall_repository,
            apply_lc_numeric_fix,
            remove_lc_numeric_fix,
            install_game_mode,
            set_game_mode_shortcut,
            set_auto_game_mode,
            set_battery_mode,
            set_minimize_to_tray,
            get_autogame_logs,
            run_vram_benchmark,
            apply_gamer_preset,
            save_autogame_settings,
            restore_game_mode,
            enable_safe_mode,
            uninstall_game_mode,
            toggle_game_mode,
            set_global_pause,
            clear_cache_and_restart,
            clear_safe_cache,
            clear_safe_temp,
            clear_cache_and_temp,
            clear_gamer_cache,
            uninstall_all_safe,
            open_url,
            restart_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WE KDE Helper");
}
