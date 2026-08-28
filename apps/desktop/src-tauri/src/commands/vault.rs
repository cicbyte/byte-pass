//! 保险库管理命令

use byte_pass_core::{model, vault};

use super::{ApiResponse, lock_vault};

/// 获取保险库列表
#[tauri::command]
pub fn list_vaults() -> ApiResponse<Vec<model::VaultEntry>> {
    ApiResponse::ok(vault::list_vaults())
}

/// 创建新保险库
#[tauri::command]
pub fn create_vault(name: String, password: String, hint: Option<String>) -> ApiResponse<()> {
    match vault::create_vault(&name, &password, &hint.unwrap_or_default()) {
        Ok(_) => ApiResponse::ok(()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 删除保险库
#[tauri::command]
pub fn delete_vault(name: String) -> ApiResponse<()> {
    let result = vault::delete_vault(&name);
    // 同步清除快速解锁封存，避免残留可解密的密钥副本
    crate::biometric::remove_sealed(&name);
    match result {
        Ok(_) => ApiResponse::ok(()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 导入保险库文件（前端以 snake_case 传参）
#[tauri::command(rename_all = "snake_case")]
pub fn import_vault(source_path: String, name: String) -> ApiResponse<()> {
    match vault::import_vault(&source_path, &name) {
        Ok(_) => ApiResponse::ok(()),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 解锁保险库
#[tauri::command]
pub fn unlock_vault(
    state: tauri::State<'_, crate::state::AppState>,
    name: String,
    password: String,
) -> ApiResponse<()> {
    match vault::unlock_vault(&name, &password) {
        Ok(result) => {
            if let Ok(mut v) = state.vault.lock() {
                v.vault_name = name;
                v.entries = result.data.entries;
                v.categories = result.data.categories;
                v.tags = result.data.tags;
                v.master_key = Some(result.master_key);
                v.is_locked = false;
                // 重置活动时间：last_activity 还停留在闲置开始时，
                // 不重置的话下一条命令会被 lock_vault! 宏判定超时、刚解锁就再次锁定
                v.record_activity();
            }
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 锁定保险库
///
/// 不广播 vault:locked：本命令由前端主动调用（手动锁定/自动锁定），
/// 前端自行区分 lock()/autoLock() 管理 UI 状态；广播会在 autoLock 保留
/// vaultName 之前触发 lock() 清空预选（时序竞态）。quick 窗口靠轮询兜底，
/// 快捷键/系统锁屏路径仍走 lib.rs 的 broadcast_lock。
#[tauri::command]
pub fn lock_vault_cmd(
    state: tauri::State<'_, crate::state::AppState>,
) -> ApiResponse<()> {
    state.lock();
    ApiResponse::ok(())
}

/// 检查是否有保险库
#[tauri::command]
pub fn has_vaults() -> bool {
    vault::has_vaults()
}

/// 检查保险库是否已锁定
#[tauri::command]
pub fn is_vault_locked(state: tauri::State<'_, crate::state::AppState>) -> bool {
    if let Ok(vault) = state.vault.lock() {
        vault.is_locked
    } else {
        true
    }
}

/// 获取保险库提示信息
#[tauri::command]
pub fn get_hint(name: String) -> ApiResponse<String> {
    match vault::get_hint(&name) {
        Ok(hint) => ApiResponse::ok(hint),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 获取当前保险库名称
#[tauri::command]
pub fn get_vault_name(state: tauri::State<'_, crate::state::AppState>) -> ApiResponse<String> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    ApiResponse::ok(vault.vault_name.clone())
}

/// 修改保险库密码（同时更新内存中的 master_key；前端以 snake_case 传参）
#[tauri::command(rename_all = "snake_case")]
pub fn change_vault_password(
    state: tauri::State<'_, crate::state::AppState>,
    old_password: String,
    new_password: String,
) -> ApiResponse<()> {
    let vault_name = {
        let vault = lock_vault!(state);
        if vault.is_locked {
            return ApiResponse::err("vault 已锁定");
        }
        vault.vault_name.clone()
    };
    match vault::change_password(&vault_name, &old_password, &new_password) {
        Ok(new_key) => {
            // 密码已变，旧密钥封存失效：清除并要求重新启用快速解锁
            crate::biometric::remove_sealed(&vault_name);
            if let Ok(mut v) = state.vault.lock() {
                v.master_key = Some(new_key);
            }
            ApiResponse::ok(())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}
