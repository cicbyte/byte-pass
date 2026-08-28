//! 标签管理命令

use byte_pass_core::commands;

use super::{ApiResponse, auto_save, lock_vault};

/// 获取所有标签列表
#[tauri::command]
pub fn get_tags(
    state: tauri::State<'_, crate::state::AppState>,
) -> ApiResponse<Vec<String>> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    ApiResponse::ok(commands::get_all_tags(&vault.tags, &vault.entries))
}

/// 新增标签
#[tauri::command]
pub fn create_tag(
    state: tauri::State<'_, crate::state::AppState>,
    name: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    match commands::add_tag(&mut vault.tags, &name) {
        Ok(_) => {
            drop(vault);
            auto_save(&state);
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 重命名标签（前端以 snake_case 传参）
#[tauri::command(rename_all = "snake_case")]
pub fn rename_tag(
    state: tauri::State<'_, crate::state::AppState>,
    old_name: String,
    new_name: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    let crate::state::VaultState { ref mut tags, ref mut entries, .. } = *vault;
    if let Err(e) = commands::rename_tag(tags, entries, &old_name, &new_name) {
        return ApiResponse::err(e.to_string());
    }
    drop(vault);
    auto_save(&state);
    ApiResponse::ok(())
}

/// 删除标签
#[tauri::command]
pub fn delete_tag(
    state: tauri::State<'_, crate::state::AppState>,
    name: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    let original_len = vault.tags.len();
    vault.tags.retain(|t| *t != name);
    if vault.tags.len() == original_len {
        return ApiResponse::err("标签不存在");
    }
    for entry in vault.entries.iter_mut() {
        entry.tags.retain(|t| *t != name);
    }
    drop(vault);
    auto_save(&state);
    ApiResponse::ok(())
}
