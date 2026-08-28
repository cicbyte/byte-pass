//! Windows Hello 快速解锁命令
//!
//! 启用 = 把当前会话的主密钥 DPAPI 封存到本地（要求已解锁且 Hello 可用）；
//! 关闭 = 删除封存文件；快速解锁 = Hello 验证 → 解封 → 恢复会话。

use crate::biometric;
use crate::state::AppState;
use byte_pass_core::vault;
use serde::Serialize;

use super::ApiResponse;

#[derive(Serialize)]
pub struct BiometricStatus {
    /// Windows Hello 是否可用（指纹/人脸/PIN）
    pub available: bool,
    /// 是否已启用快速解锁（封存文件存在）
    pub enabled: bool,
}

/// 查询快速解锁状态
#[tauri::command]
pub async fn biometric_status(name: String) -> ApiResponse<BiometricStatus> {
    let available = tauri::async_runtime::spawn_blocking(biometric::hello_available)
        .await
        .unwrap_or(false);
    ApiResponse::ok(BiometricStatus {
        available,
        enabled: available && biometric::is_sealed(&name),
    })
}

/// 启用快速解锁（封存当前会话密钥）
#[tauri::command]
pub async fn biometric_enable(app: tauri::AppHandle, name: String) -> ApiResponse<()> {
    use tauri::Manager;
    let state = app.state::<AppState>();
    // 必须处于已解锁状态，才能拿到内存中的主密钥
    let key = {
        let v = match state.vault.lock() {
            Ok(v) => v,
            Err(_) => return ApiResponse::err("状态锁中毒".to_string()),
        };
        if v.is_locked || v.vault_name != name {
            eprintln!(
                "[byte-pass] 启用快速解锁失败: 未解锁({}) 或名称不匹配({} != {})",
                v.is_locked, v.vault_name, name
            );
            return ApiResponse::err("请先用主密码解锁保险库后再启用".to_string());
        }
        match &v.master_key {
            // Zeroizing 包裹副本，封存后自动清零
            Some(k) => zeroize::Zeroizing::new(k.to_vec()),
            None => {
                eprintln!("[byte-pass] 启用快速解锁失败: master_key 不在内存中");
                return ApiResponse::err("主密钥不在内存中，无法封存".to_string());
            }
        }
    };

    let available = tauri::async_runtime::spawn_blocking(biometric::hello_available)
        .await
        .unwrap_or(false);
    if !available {
        eprintln!("[byte-pass] 启用快速解锁失败: Windows Hello 不可用");
        return ApiResponse::err(
            "Windows Hello 不可用，请先在系统设置中录入指纹或 PIN".to_string(),
        );
    }

    let result =
        tauri::async_runtime::spawn_blocking(move || biometric::seal(&name, key.as_slice())).await;
    match result {
        Ok(Ok(())) => ApiResponse::ok(()),
        Ok(Err(e)) => {
            eprintln!("[byte-pass] 启用快速解锁失败: 封存失败: {}", e);
            ApiResponse::err(e)
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 关闭快速解锁（删除封存）
#[tauri::command]
pub fn biometric_disable(name: String) -> ApiResponse<()> {
    biometric::remove_sealed(&name);
    ApiResponse::ok(())
}

/// Windows Hello 快速解锁
#[tauri::command]
pub async fn biometric_unlock(app: tauri::AppHandle, name: String) -> ApiResponse<()> {
    use tauri::Manager;
    let state = app.state::<AppState>();
    // Hello 在场验证（指纹/人脸/PIN）
    let prompt_name = name.clone();
    let verified = tauri::async_runtime::spawn_blocking(move || {
        biometric::prompt(&format!("解锁保险库「{prompt_name}」"))
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));
    match verified {
        Ok(true) => {}
        Ok(false) => return ApiResponse::err("Windows Hello 验证未通过".to_string()),
        Err(e) => return ApiResponse::err(e),
    }

    // 解封主密钥
    let unseal_name = name.clone();
    let unsealed = tauri::async_runtime::spawn_blocking(move || biometric::unseal(&unseal_name))
        .await;
    let key = match unsealed {
        Ok(Ok(k)) => k,
        Ok(Err(e)) => return ApiResponse::err(e),
        Err(e) => return ApiResponse::err(e.to_string()),
    };

    // 用密钥解锁保险库，成功则恢复会话（与 unlock_vault 命令同构）
    let unlock_name = name.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        vault::unlock_vault_with_key(&unlock_name, &key).map(|data| (key, data))
    })
    .await;
    match result {
        Ok(Ok((key, data))) => {
            match state.vault.lock() {
                Ok(mut v) => {
                    v.vault_name = name;
                    v.entries = data.entries;
                    v.categories = data.categories;
                    v.tags = data.tags;
                    v.master_key = Some(zeroize::Zeroizing::new(key));
                    v.is_locked = false;
                    // 同 unlock_vault：重置活动时间，避免解锁后被宏立即二次锁定
                    v.record_activity();
                }
                Err(_) => return ApiResponse::err("状态锁中毒".to_string()),
            }
            ApiResponse::ok(())
        }
        Ok(Err(e)) => {
            // 封存密钥已失效（改密/更换 Windows 账户后），清掉避免反复失败
            biometric::remove_sealed(&name);
            ApiResponse::err(e.to_string())
        }
        Err(e) => ApiResponse::err(e.to_string()),
    }
}
