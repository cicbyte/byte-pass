//! Vault 相关的 Tauri 命令

use byte_pass_core::{commands, model, vault};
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
pub fn unlock_vault(
    state: tauri::State<'_, crate::state::AppState>,
    password: String,
) -> ApiResponse<()> {
    match vault::unlock_vault(&password) {
        Ok(entries) => {
            if let Ok(mut vault) = state.vault.lock() {
                vault.entries = entries;
                vault.is_locked = false;
                // 注意：这里不保存 master_key，因为 vault.rs 中的 unlock_vault 不返回 key
                // 实际实现中应该保存 key 用于后续保存操作
            }
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 锁定 vault
#[tauri::command]
pub fn lock_vault(state: tauri::State<'_, crate::state::AppState>) -> ApiResponse<()> {
    state.lock();
    ApiResponse::ok(())
}

/// 获取条目列表
#[tauri::command]
pub fn get_entries(
    state: tauri::State<'_, crate::state::AppState>,
    search: Option<String>,
    category: Option<String>,
) -> ApiResponse<Vec<model::Entry>> {
    let vault = state.vault.lock().unwrap();
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }

    let query = model::SearchQuery {
        keyword: search.unwrap_or_default(),
        category,
    };

    let entries = commands::search_entries(&vault.entries, &query);
    ApiResponse::ok(entries)
}

/// 获取单个条目
#[tauri::command]
pub fn get_entry(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
) -> ApiResponse<model::Entry> {
    let vault = state.vault.lock().unwrap();
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }

    match commands::get_entry_by_id(&vault.entries, &id) {
        Ok(entry) => ApiResponse::ok(entry.clone()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 创建新条目
#[tauri::command]
pub fn create_entry(
    state: tauri::State<'_, crate::state::AppState>,
    entry: model::EntryInput,
) -> ApiResponse<String> {
    let mut vault = state.vault.lock().unwrap();
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }

    match commands::validate_entry_input(&entry) {
        Ok(_) => match commands::add_entry(&mut vault.entries, entry) {
            Ok(id) => ApiResponse::ok(id),
            Err(e) => ApiResponse::err(e.to_string()),
        },
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 更新条目
#[tauri::command]
pub fn update_entry(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
    entry: model::EntryInput,
) -> ApiResponse<()> {
    let mut vault = state.vault.lock().unwrap();
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }

    match commands::validate_entry_input(&entry) {
        Ok(_) => match commands::update_entry(&mut vault.entries, &id, entry) {
            Ok(_) => ApiResponse::ok(()),
            Err(e) => ApiResponse::err(e.to_string()),
        },
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 删除条目
#[tauri::command]
pub fn delete_entry(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
) -> ApiResponse<()> {
    let mut vault = state.vault.lock().unwrap();
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }

    match commands::delete_entry(&mut vault.entries, &id) {
        Ok(_) => ApiResponse::ok(()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 复制到剪贴板
#[tauri::command]
pub async fn copy_to_clipboard(
    _app: tauri::AppHandle,
    text: String,
    clear_after: Option<u32>,
) -> ApiResponse<()> {
    match commands::copy_to_clipboard(&text) {
        Ok(_) => {
            // 如果设置了清空时间，启动定时任务
            if let Some(seconds) = clear_after {
                tokio::spawn(async move {
                    tokio::time::sleep(tokio::time::Duration::from_secs(seconds as u64)).await;
                    // 清空剪贴板
                    if let Err(e) = commands::copy_to_clipboard("") {
                        eprintln!("清空剪贴板失败: {}", e);
                    }
                });
            }
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 生成随机密码
#[tauri::command]
pub fn generate_password(_length: usize, options: model::PasswordOptions) -> ApiResponse<String> {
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

/// 获取所有分类列表
#[tauri::command]
pub fn get_categories(
    state: tauri::State<'_, crate::state::AppState>,
) -> ApiResponse<Vec<String>> {
    let vault = state.vault.lock().unwrap();
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    let cats = commands::get_categories(&vault.entries);
    ApiResponse::ok(cats)
}

/// 获取 vault 提示信息
#[tauri::command]
pub fn get_hint() -> ApiResponse<String> {
    match vault::get_hint() {
        Ok(hint) => ApiResponse::ok(hint),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}
