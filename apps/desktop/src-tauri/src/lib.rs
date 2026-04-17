//! ByteLog Desktop 桌面端 Tauri 后端
//!
//! 薄客户端：通过 reqwest 直连用户自部署的远程 bytelog 实例（REST API + JWT）。
//! 本地不维护业务数据库，仅持有连接配置与凭据（Stronghold 加密）+ UI 偏好。
//!
//! 日志写 stderr（沿用模板约定；虽已移除 MCP stdio，仍保持该习惯）。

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
            // 壁纸（本地外壳能力）
            commands::wallpaper::upload_wallpaper,
            commands::wallpaper::list_wallpapers,
            commands::wallpaper::delete_wallpaper,
        ])
        .run(tauri::generate_context!())
        .expect("运行 ByteLog Desktop 时出错");
}
