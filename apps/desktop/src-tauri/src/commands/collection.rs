//! 收藏与归档命令

use byte_pass_core::{commands, model};

use super::{ApiResponse, auto_save, lock_vault};

/// 切换条目收藏状态
#[tauri::command]
pub fn toggle_favorite(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
) -> ApiResponse<bool> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    match commands::toggle_favorite(&mut vault.entries, &id) {
        Ok(fav) => {
            drop(vault);
            auto_save(&state);
            ApiResponse::ok(fav)
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 获取收藏条目
#[tauri::command]
pub fn get_favorites(
    state: tauri::State<'_, crate::state::AppState>,
) -> ApiResponse<Vec<model::Entry>> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    ApiResponse::ok(commands::get_favorites(&vault.entries))
}

/// 切换条目归档状态
#[tauri::command]
pub fn toggle_archive(
    state: tauri::State<'_, crate::state::AppState>,
    id: String,
) -> ApiResponse<bool> {
    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    match commands::toggle_archive(&mut vault.entries, &id) {
        Ok(archived) => {
            drop(vault);
            auto_save(&state);
            ApiResponse::ok(archived)
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 获取归档条目
#[tauri::command]
pub fn get_archived(
    state: tauri::State<'_, crate::state::AppState>,
) -> ApiResponse<Vec<model::Entry>> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    ApiResponse::ok(commands::get_archived(&vault.entries))
}
