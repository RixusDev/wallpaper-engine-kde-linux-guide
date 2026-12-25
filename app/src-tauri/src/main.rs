#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod common;
mod desktop;
mod status;
mod uninstall;
mod update;

use common::ActionResult;
use status::SystemStatus;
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
async fn toggle_game_mode() -> ActionResult {
    spawn_action(actions::toggle_game_mode_sync).await
}

#[tauri::command]
async fn clear_cache_and_restart() -> ActionResult {
    spawn_action(actions::clear_cache_and_restart_sync).await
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

fn main() {
    desktop::ensure_desktop_shortcut();
    tauri::Builder::default()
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
            uninstall_game_mode,
            toggle_game_mode,
            set_global_pause,
            clear_cache_and_restart,
            uninstall_all_safe,
            open_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WE KDE Helper");
}
