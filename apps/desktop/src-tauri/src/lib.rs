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
            // Vault 管理
            commands::vault::create_vault,
            commands::vault::unlock_vault,
            commands::vault::lock_vault,
            commands::vault::vault_exists,
            commands::vault::get_hint,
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
            // 配置
            commands::vault::get_config,
            commands::vault::update_config,
        ])
        .setup(|app| {
            // 设置系统托盘
            #[cfg(desktop)]
            {
                use tauri::Manager;
                let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("运行 byte-pass 时出错");
}
