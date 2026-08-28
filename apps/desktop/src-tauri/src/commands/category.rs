//! 分类管理命令

use byte_pass_core::commands;

use super::{ApiResponse, auto_save, lock_vault};

/// 获取所有分类列表
#[tauri::command]
pub fn get_categories(
    state: tauri::State<'_, crate::state::AppState>,
) -> ApiResponse<Vec<String>> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    ApiResponse::ok(commands::get_all_categories(&vault.categories, &vault.entries))
}

/// 新增分类
#[tauri::command]
pub fn create_category(
    state: tauri::State<'_, crate::state::AppState>,
    name: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    match commands::add_category(&mut vault.categories, &name) {
        Ok(_) => {
            drop(vault);
            auto_save(&state);
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 重命名分类（前端以 snake_case 传参）
#[tauri::command(rename_all = "snake_case")]
pub fn rename_category(
    state: tauri::State<'_, crate::state::AppState>,
    old_name: String,
    new_name: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    // 解构借用避免 borrow checker 冲突
    let crate::state::VaultState { ref mut categories, ref mut entries, .. } = *vault;
    if let Err(e) = commands::rename_category(categories, entries, &old_name, &new_name) {
        return ApiResponse::err(e.to_string());
    }
    drop(vault);
    auto_save(&state);
    ApiResponse::ok(())
}

/// 删除分类
#[tauri::command]
pub fn delete_category(
    state: tauri::State<'_, crate::state::AppState>,
    name: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    let original_len = vault.categories.len();
    vault.categories.retain(|c| *c != name);
    if vault.categories.len() == original_len {
        return ApiResponse::err("分类不存在");
    }
    for entry in vault.entries.iter_mut() {
        if entry.category == name {
            entry.category = String::new();
        }
    }
    drop(vault);
    auto_save(&state);
    ApiResponse::ok(())
}
