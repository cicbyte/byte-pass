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
            commands::vault::get_hint,
            commands::vault::get_vault_name,
            commands::vault::change_vault_password,
            // 条目
            commands::entry::get_entries,
            commands::entry::get_entry,
            commands::entry::create_entry,
            commands::entry::update_entry,
            commands::entry::delete_entry,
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
            // 数据导入导出
            commands::data::export_entries,
            commands::data::preview_import,
            commands::data::import_entries,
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
