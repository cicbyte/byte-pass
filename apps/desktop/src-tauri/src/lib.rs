//! byte-pass 密码管理器桌面端 Tauri 后端
//!
//! 本地优先的密码管理器，使用 Tauri 2.0 + Rust + Vue 3 构建。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod state;

use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            // 系统
            commands::system::ping,
            commands::system::data_dir,
            commands::system::open_in_folder,
            commands::system::open_url,
            // 保险库管理
            commands::vault::list_vaults,
            commands::vault::create_vault,
            commands::vault::delete_vault,
            commands::vault::import_vault,
            commands::vault::unlock_vault,
            commands::vault::lock_vault,
            commands::vault::has_vaults,
            commands::vault::get_hint,
            commands::vault::get_vault_name,
            commands::vault::change_vault_password,
            commands::vault::get_categories,
            commands::vault::create_category,
            commands::vault::rename_category,
            commands::vault::delete_category,
            commands::vault::get_tags,
            commands::vault::create_tag,
            commands::vault::rename_tag,
            commands::vault::delete_tag,
            commands::vault::toggle_favorite,
            commands::vault::get_favorites,
            commands::vault::toggle_archive,
            commands::vault::get_archived,
            // 条目管理
            commands::vault::get_entries,
            commands::vault::get_entry,
            commands::vault::create_entry,
            commands::vault::update_entry,
            commands::vault::delete_entry,
            // 工具
            commands::vault::copy_to_clipboard,
            commands::vault::generate_password,
            commands::vault::get_totp,
            commands::vault::check_password_leaked,
            // 配置
            commands::vault::get_config,
            commands::vault::update_config,
            // 壁纸
            commands::wallpaper::upload_wallpaper,
            commands::wallpaper::list_wallpapers,
            commands::wallpaper::delete_wallpaper,
        ])
        .setup(|_app| {
            // 设置系统托盘
            // 注意：Tauri 2.0 的 set_activation_policy 需要特定平台支持
            // 这里暂时跳过，后续可以通过 tauri-plugin 实现
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("运行 byte-pass 时出错");
}
