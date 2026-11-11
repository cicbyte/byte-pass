//! byte-pass 密码管理器桌面端 Tauri 后端
//!
//! 本地优先的密码管理器，使用 Tauri 2.0 + Rust + Vue 3 构建。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod biometric;
mod commands;
mod state;
mod system_events;
mod sync_server;

use crate::state::AppState;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager};

const TRAY_TOGGLE: &str = "tray_toggle";
const TRAY_QUIT: &str = "tray_quit";

/// 更新托盘菜单项状态
fn update_tray_menu(app: &tauri::AppHandle, toggle_item: &MenuItem<tauri::Wry>) {
    if let Some(window) = app.get_webview_window("main") {
        let is_visible = window.is_visible().unwrap_or(false);
        let _ = toggle_item.set_text(if is_visible { "隐藏主窗口" } else { "显示主窗口" });
    }
}

/// 显示快速搜索窗口
pub fn show_quick_search(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("quick-search") {
        let _ = window.show();
        let _ = window.set_focus();
        // 通知前端重置状态
        let _ = window.emit("quick-search:show", ());
    }
}

/// 隐藏快速搜索窗口
pub fn hide_quick_search(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("quick-search") {
        let _ = window.hide();
    }
}

/// 显示快速添加窗口
pub fn show_quick_add(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("quick-add") {
        let _ = window.show();
        let _ = window.set_focus();
        // 通知前端重置状态
        let _ = window.emit("quick-add:show", ());
    }
}

/// 隐藏快速添加窗口
pub fn hide_quick_add(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("quick-add") {
        let _ = window.hide();
    }
}

/// 将快捷键配置转换为 Tauri 全局快捷键格式
pub fn normalize_shortcut(shortcut: &str) -> String {
    // 将 "Ctrl+Alt+Space" 转换为 "ctrl+alt+space"
    shortcut
        .split('+')
        .map(|part| {
            let lower = part.to_lowercase();
            match lower.as_str() {
                "ctrl" | "control" => "ctrl".to_string(),
                "alt" => "alt".to_string(),
                "shift" => "shift".to_string(),
                "meta" | "super" | "win" => "super".to_string(),
                "space" => "space".to_string(),
                "enter" | "return" => "enter".to_string(),
                "escape" | "esc" => "escape".to_string(),
                "tab" => "tab".to_string(),
                "backspace" => "backspace".to_string(),
                "delete" | "del" => "delete".to_string(),
                "insert" | "ins" => "insert".to_string(),
                "arrowup" | "up" => "up".to_string(),
                "arrowdown" | "down" => "down".to_string(),
                "arrowleft" | "left" => "left".to_string(),
                "arrowright" | "right" => "right".to_string(),
                // 处理 Tauri 返回的 "keyx" 格式（仅当长度为 4 且以 "key" 开头时）
                _ if lower.starts_with("key") && lower.len() == 4 => {
                    lower[3..].to_string()
                }
                _ => lower,
            }
        })
        .collect::<Vec<String>>()
        .join("+")
}

/// 锁定联动：广播锁定事件并隐藏快速窗口
/// quick 窗口可能正展示明文条目（且 alwaysOnTop），锁定时必须一并隐藏
pub fn broadcast_lock(app: &tauri::AppHandle) {
    use tauri::Manager;

    if let Some(window) = app.get_webview_window("quick-search") {
        let _ = window.hide();
    }
    if let Some(window) = app.get_webview_window("quick-add") {
        let _ = window.hide();
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.emit("vault:locked", ());
    }
}

/// 快捷键处理函数（共享逻辑，避免重复）
pub fn handle_shortcut(app: &tauri::AppHandle, shortcut_str: &str, shortcuts: &ShortcutKeys) {
    use tauri::Manager;

    if shortcut_str == shortcuts.search {
        eprintln!("[byte-pass] -> 触发快速搜索");
        if let Some(window) = app.get_webview_window("quick-search") {
            let is_visible = window.is_visible().unwrap_or(false);
            if is_visible {
                hide_quick_search(app);
            } else {
                show_quick_search(app);
            }
        }
    } else if shortcut_str == shortcuts.add {
        eprintln!("[byte-pass] -> 触发快速添加");
        if let Some(window) = app.get_webview_window("quick-add") {
            let is_visible = window.is_visible().unwrap_or(false);
            if is_visible {
                hide_quick_add(app);
            } else {
                show_quick_add(app);
            }
        }
    } else if shortcut_str == shortcuts.lock {
        eprintln!("[byte-pass] -> 触发锁定");
        let state = app.state::<crate::state::AppState>();
        state.lock();
        broadcast_lock(app);
    } else if shortcut_str == shortcuts.toggle {
        eprintln!("[byte-pass] -> 触发切换窗口");
        if let Some(window) = app.get_webview_window("main") {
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

/// 快捷键配置
pub struct ShortcutKeys {
    pub search: String,
    pub add: String,
    pub lock: String,
    pub toggle: String,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 加载配置获取快捷键
    let config = byte_pass_core::vault::load_config();
    let shortcuts = &config.shortcuts;

    let quick_search_shortcut = normalize_shortcut(&shortcuts.quick_search);
    let quick_add_shortcut = normalize_shortcut(&shortcuts.quick_add);
    let lock_shortcut = normalize_shortcut(&shortcuts.lock);
    let toggle_shortcut = normalize_shortcut(&shortcuts.toggle_window);

    // 创建快捷键配置
    let shortcut_keys = ShortcutKeys {
        search: quick_search_shortcut.clone(),
        add: quick_add_shortcut.clone(),
        lock: lock_shortcut.clone(),
        toggle: toggle_shortcut.clone(),
    };

    eprintln!("[byte-pass] 注册全局快捷键:");
    eprintln!("  搜索: {}", quick_search_shortcut);
    eprintln!("  添加: {}", quick_add_shortcut);
    eprintln!("  锁定: {}", lock_shortcut);
    eprintln!("  切换: {}", toggle_shortcut);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        let shortcut_str = normalize_shortcut(&shortcut.to_string());
                        eprintln!("[byte-pass] 快捷键按下: {}", shortcut_str);
                        handle_shortcut(app, &shortcut_str, &shortcut_keys);
                    }
                })
                .build(),
        )
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            // 系统
            commands::system::ping,
            commands::system::get_shortcut_warnings,
            commands::system::open_devtools,
            commands::system::data_dir,
            commands::system::open_in_folder,
            commands::system::open_url,
            // 保险库
            commands::vault::list_vaults,
            commands::vault::create_vault,
            commands::vault::delete_vault,
            commands::vault::import_vault,
            commands::vault::unlock_vault,
            commands::vault::lock_vault_cmd,
            commands::vault::has_vaults,
            commands::vault::is_vault_locked,
            commands::vault::get_hint,
            commands::vault::get_vault_name,
            commands::vault::change_vault_password,
            // Windows Hello 快速解锁
            commands::biometric::biometric_status,
            commands::biometric::biometric_enable,
            commands::biometric::biometric_disable,
            commands::biometric::biometric_unlock,
            // 条目
            commands::entry::get_entries,
            commands::entry::get_entry,
            commands::entry::create_entry,
            commands::entry::update_entry,
            commands::entry::delete_entry,
            // 回收站
            commands::entry::get_trash,
            commands::entry::restore_entry,
            commands::entry::purge_entry,
            commands::entry::empty_trash,
            // 密码健康审计
            commands::audit::get_audit_report,
            commands::audit::check_leaks,
            // 局域网同步
            commands::sync::start_sync,
            commands::sync::stop_sync,
            commands::sync::get_sync_status,
            commands::sync::get_pairing_qr,
            // 分类
            commands::category::get_categories,
            commands::category::create_category,
            commands::category::rename_category,
            commands::category::delete_category,
            // 标签
            commands::tag::get_tags,
            commands::tag::create_tag,
            commands::tag::rename_tag,
            commands::tag::delete_tag,
            // 收藏与归档
            commands::collection::toggle_favorite,
            commands::collection::get_favorites,
            commands::collection::toggle_archive,
            commands::collection::get_archived,
            // 工具
            commands::tool::copy_to_clipboard,
            commands::tool::generate_password,
            commands::tool::generate_passphrase,
            commands::tool::get_totp,
            commands::tool::check_password_leaked,
            // 配置
            commands::config::get_config,
            commands::config::update_config,
            commands::config::reload_shortcuts,
            // 数据导入导出
            commands::data::export_entries,
            commands::data::preview_import,
            commands::data::import_entries,
            // 壁纸
            commands::wallpaper::upload_wallpaper,
            commands::wallpaper::list_wallpapers,
            commands::wallpaper::delete_wallpaper,
        ])
        .setup(move |app| {
            // 注入 AppHandle 供 auto_save 等路径广播事件
            app.state::<AppState>().set_app_handle(app.handle().clone());

            // 系统锁屏/睡眠时自动锁定（Windows：WTS 会话通知 + 电源广播）
            crate::system_events::spawn_system_lock_watcher(app.handle().clone());

            // 逐个注册全局快捷键：单个被其他应用占用只警告，不让应用崩溃
            use tauri_plugin_global_shortcut::GlobalShortcutExt;
            let shortcut_defs = [
                ("搜索", quick_search_shortcut.clone()),
                ("添加", quick_add_shortcut.clone()),
                ("锁定", lock_shortcut.clone()),
                ("切换", toggle_shortcut.clone()),
            ];
            for (label, keys) in shortcut_defs {
                match keys.parse::<tauri_plugin_global_shortcut::Shortcut>() {
                    Ok(sc) => {
                        if let Err(e) = app.global_shortcut().register(sc) {
                            let msg = format!("{}快捷键 {} 注册失败（可能被其他应用占用）", label, keys);
                            eprintln!("[byte-pass] 警告: {}: {}", msg, e);
                            app.state::<AppState>().push_shortcut_warning(msg);
                        }
                    }
                    Err(e) => {
                        let msg = format!("{}快捷键 {} 格式无效", label, keys);
                        eprintln!("[byte-pass] 警告: {}: {}", msg, e);
                        app.state::<AppState>().push_shortcut_warning(msg);
                    }
                }
            }

            // 初始窗口状态
            let initial_text = if let Some(window) = app.get_webview_window("main") {
                if window.is_visible().unwrap_or(false) { "隐藏主窗口" } else { "显示主窗口" }
            } else {
                "显示主窗口"
            };

            // 创建托盘右键菜单
            let toggle_item = MenuItem::with_id(app, TRAY_TOGGLE, initial_text, true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, TRAY_QUIT, "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle_item, &quit_item])?;

            // 存储菜单项引用用于闭包
            let toggle_item_clone = toggle_item.clone();

            // 创建系统托盘
            let toggle_item_for_tray = toggle_item.clone();
            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("byte-pass")
                .menu(&menu)
                .on_menu_event(move |app, event| {
                    match event.id().as_ref() {
                        TRAY_TOGGLE => {
                            if let Some(window) = app.get_webview_window("main") {
                                let is_visible = window.is_visible().unwrap_or(false);
                                if is_visible {
                                    let _ = window.hide();
                                } else {
                                    let _ = window.show();
                                    let _ = window.set_focus();
                                }
                                update_tray_menu(app, &toggle_item_clone);
                            }
                        }
                        TRAY_QUIT => {
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(move |tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let is_visible = window.is_visible().unwrap_or(false);
                            if is_visible {
                                let _ = window.hide();
                            } else {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                            update_tray_menu(app, &toggle_item_for_tray);
                        }
                    }
                })
                .build(app)?;

            // 监听窗口关闭事件
            let app_handle = app.handle().clone();
            if let Some(window) = app_handle.get_webview_window("main") {
                let window_clone = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        // 读取配置，判断是否隐藏到托盘
                        let config = byte_pass_core::vault::load_config();
                        if config.hide_to_tray {
                            // 阻止窗口关闭，改为隐藏
                            api.prevent_close();
                            let _ = window_clone.hide();
                        }
                        // 如果 hide_to_tray 为 false，不阻止关闭，应用会正常退出
                    }
                });
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("运行 byte-pass 时出错");
}
