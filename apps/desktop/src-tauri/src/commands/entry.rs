//! 条目 CRUD 命令

use byte_pass_core::{commands, model};

use super::{ApiResponse, auto_save, lock_vault};

/// 获取条目列表
#[tauri::command]
pub fn get_entries(
    state: tauri::State<'_, crate::state::AppState>,
    search: Option<String>,
    category: Option<String>,
) -> ApiResponse<Vec<model::Entry>> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    let query = model::SearchQuery {
        keyword: search.unwrap_or_default(),
        category,
        include_archived: false,
    };
    ApiResponse::ok(commands::search_entries(&vault.entries, &query))
}

/// 获取单个条目
#[tauri::command]
pub fn get_entry(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
) -> ApiResponse<model::Entry> {
    let vault = lock_vault!(state);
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
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    match commands::validate_entry_input(&entry) {
        Ok(_) => match commands::add_entry(&mut vault.entries, entry) {
            Ok(id) => {
                let id_clone = id.clone();
                drop(vault);
                auto_save(&state);
                ApiResponse::ok(id_clone)
            }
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
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    match commands::validate_entry_input(&entry) {
        Ok(_) => match commands::update_entry(&mut vault.entries, &id, entry) {
            Ok(_) => {
                drop(vault);
                auto_save(&state);
                ApiResponse::ok(())
            }
            Err(e) => ApiResponse::err(e.to_string()),
        },
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 删除条目（软删除，移入回收站）
#[tauri::command]
pub fn delete_entry(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    match commands::delete_entry(&mut vault.entries, &id) {
        Ok(_) => {
            drop(vault);
            auto_save(&state);
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 回收站列表（按删除时间倒序）
#[tauri::command]
pub fn get_trash(
    state: tauri::State<'_, crate::state::AppState>,
) -> ApiResponse<Vec<model::Entry>> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    ApiResponse::ok(commands::list_trash(&vault.entries))
}

/// 从回收站恢复条目
#[tauri::command]
pub fn restore_entry(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    match commands::restore_entry(&mut vault.entries, &id) {
        Ok(_) => {
            drop(vault);
            auto_save(&state);
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 彻底删除条目（不可恢复）
#[tauri::command]
pub fn purge_entry(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
) -> ApiResponse<()> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    match commands::purge_entry(&mut vault.entries, &id) {
        Ok(_) => {
            drop(vault);
            auto_save(&state);
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 清空回收站（返回清除数量）
#[tauri::command]
pub fn empty_trash(
    state: tauri::State<'_, crate::state::AppState>,
) -> ApiResponse<usize> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    let removed = commands::empty_trash(&mut vault.entries);
    drop(vault);
    auto_save(&state);
    ApiResponse::ok(removed)
}
