//! Vault 相关的 Tauri 命令

use byte_pass_core::{commands, crypto, model, vault, Error, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(msg: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(msg.into()),
        }
    }
}

/// 创建新 vault
#[tauri::command]
pub fn create_vault(password: String, hint: Option<String>) -> ApiResponse<()> {
    match vault::create_vault(&password, &hint.unwrap_or_default()) {
        Ok(_) => ApiResponse::ok(()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 解锁 vault
#[tauri::command]
pub fn unlock_vault(password: String) -> ApiResponse<()> {
    match vault::unlock_vault(&password) {
        Ok(_) => ApiResponse::ok(()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 锁定 vault
#[tauri::command]
pub fn lock_vault() -> ApiResponse<()> {
    // TODO: 实现真正的锁定逻辑（清除内存中的密钥）
    ApiResponse::ok(())
}

/// 获取条目列表
#[tauri::command]
pub fn get_entries(search: Option<String>, category: Option<String>) -> ApiResponse<Vec<model::Entry>> {
    // TODO: 需要从内存中获取解锁的 vault 状态
    // 这里暂时返回空列表
    ApiResponse::ok(Vec::new())
}

/// 获取单个条目
#[tauri::command]
pub fn get_entry(id: String) -> ApiResponse<model::Entry> {
    // TODO: 实现
    ApiResponse::err("未实现")
}

/// 创建新条目
#[tauri::command]
pub fn create_entry(entry: model::EntryInput) -> ApiResponse<String> {
    // TODO: 实现
    ApiResponse::err("未实现")
}

/// 更新条目
#[tauri::command]
pub fn update_entry(id: String, entry: model::EntryInput) -> ApiResponse<()> {
    // TODO: 实现
    ApiResponse::err("未实现")
}

/// 删除条目
#[tauri::command]
pub fn delete_entry(id: String) -> ApiResponse<()> {
    // TODO: 实现
    ApiResponse::err("未实现")
}

/// 复制到剪贴板
#[tauri::command]
pub fn copy_to_clipboard(text: String, clear_after: Option<u32>) -> ApiResponse<()> {
    match commands::copy_to_clipboard(&text) {
        Ok(_) => {
            // TODO: 实现定时清空
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 生成随机密码
#[tauri::command]
pub fn generate_password(length: usize, options: model::PasswordOptions) -> ApiResponse<String> {
    let password = commands::generate_password(&options);
    ApiResponse::ok(password)
}

/// 获取 TOTP 验证码
#[tauri::command]
pub fn get_totp(secret: String) -> ApiResponse<(String, u64)> {
    match commands::generate_totp(&secret) {
        Ok((code, remaining)) => ApiResponse::ok((code, remaining)),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 获取配置
#[tauri::command]
pub fn get_config() -> ApiResponse<model::Config> {
    let config = vault::load_config();
    ApiResponse::ok(config)
}

/// 更新配置
#[tauri::command]
pub fn update_config(config: model::Config) -> ApiResponse<()> {
    match vault::save_config(&config) {
        Ok(_) => ApiResponse::ok(()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 检查 vault 是否存在
#[tauri::command]
pub fn vault_exists() -> bool {
    vault::vault_exists()
}

/// 获取 vault 提示信息
#[tauri::command]
pub fn get_hint() -> ApiResponse<String> {
    match vault::get_hint() {
        Ok(hint) => ApiResponse::ok(hint),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}
