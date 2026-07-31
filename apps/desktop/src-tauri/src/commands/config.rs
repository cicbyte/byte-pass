//! 配置管理命令

use byte_pass_core::{model, vault};
use tauri::{Emitter, Manager};

use super::ApiResponse;

/// 获取配置
#[tauri::command]
pub fn get_config() -> ApiResponse<model::Config> {
    ApiResponse::ok(vault::load_config())
}

/// 更新配置（并通知前端刷新快捷键）
#[tauri::command]
pub fn update_config(app: tauri::AppHandle, config: model::Config) -> ApiResponse<()> {
    match vault::save_config(&config) {
        Ok(_) => {
            // 通知前端配置已更新
            let _ = app.emit("config:updated", ());
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 重新加载快捷键配置（热更新）
#[tauri::command]
pub fn reload_shortcuts(app: tauri::AppHandle) -> ApiResponse<()> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;

    // 重新加载配置
    let config = vault::load_config();
    let shortcuts = &config.shortcuts;

    let search_sc = crate::normalize_shortcut(&shortcuts.quick_search);
    let add_sc = crate::normalize_shortcut(&shortcuts.quick_add);
    let lock_sc = crate::normalize_shortcut(&shortcuts.lock);
    let toggle_sc = crate::normalize_shortcut(&shortcuts.toggle_window);

    eprintln!("[byte-pass] 热更新快捷键:");
    eprintln!("  搜索: {}", search_sc);
    eprintln!("  添加: {}", add_sc);
    eprintln!("  锁定: {}", lock_sc);
    eprintln!("  切换: {}", toggle_sc);

    // 注销所有现有快捷键
    if let Err(e) = app.global_shortcut().unregister_all() {
        eprintln!("[byte-pass] 注销快捷键失败: {}", e);
    }

    // 重新注册快捷键
    let app_handle = app.clone();
    let search_clone = search_sc.clone();
    let add_clone = add_sc.clone();
    let lock_clone = lock_sc.clone();
    let toggle_clone = toggle_sc.clone();

    if let Err(e) = app.global_shortcut().on_shortcuts(
        [search_sc.as_str(), add_sc.as_str(), lock_sc.as_str(), toggle_sc.as_str()],
        move |_app, shortcut, event| {
            if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                let shortcut_str = crate::normalize_shortcut(&shortcut.to_string());
                eprintln!("[byte-pass] 快捷键按下: {}", shortcut_str);

                if shortcut_str == search_clone {
                    eprintln!("[byte-pass] -> 触发快速搜索");
                    if let Some(window) = app_handle.get_webview_window("quick-search") {
                        let is_visible = window.is_visible().unwrap_or(false);
                        if is_visible {
                            crate::hide_quick_search(&app_handle);
                        } else {
                            crate::show_quick_search(&app_handle);
                        }
                    }
                } else if shortcut_str == add_clone {
                    eprintln!("[byte-pass] -> 触发快速添加");
                    if let Some(window) = app_handle.get_webview_window("quick-add") {
                        let is_visible = window.is_visible().unwrap_or(false);
                        if is_visible {
                            crate::hide_quick_add(&app_handle);
                        } else {
                            crate::show_quick_add(&app_handle);
                        }
                    }
                } else if shortcut_str == lock_clone {
                    eprintln!("[byte-pass] -> 触发锁定");
                    let state = app_handle.state::<crate::state::AppState>();
                    state.lock();
                    if let Some(window) = app_handle.get_webview_window("main") {
                        let _ = window.emit("vault:locked", ());
                    }
                } else if shortcut_str == toggle_clone {
                    eprintln!("[byte-pass] -> 触发切换窗口");
                    if let Some(window) = app_handle.get_webview_window("main") {
                        let is_visible = window.is_visible().unwrap_or(false);
                        if is_visible {
                            let _ = window.hide();
                        } else {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                }
            }
        },
    ) {
        eprintln!("[byte-pass] 注册快捷键失败: {}", e);
        return ApiResponse::err(format!("注册快捷键失败: {}", e));
    }

    ApiResponse::ok(())
}
