//! 配置管理命令

use byte_pass_core::{model, vault};

use super::ApiResponse;

/// 获取配置
#[tauri::command]
pub fn get_config() -> ApiResponse<model::Config> {
    ApiResponse::ok(vault::load_config())
}

/// 更新配置
#[tauri::command]
pub fn update_config(config: model::Config) -> ApiResponse<()> {
    match vault::save_config(&config) {
        Ok(_) => ApiResponse::ok(()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}
