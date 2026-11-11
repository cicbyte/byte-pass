//! Tauri 命令模块

pub mod audit;
pub mod sync;
pub mod biometric;
pub mod category;
pub mod collection;
pub mod config;
pub mod data;
pub mod entry;
pub mod system;
pub mod tag;
pub mod tool;
pub mod vault;
pub mod wallpaper;

use byte_pass_core::model;
use serde::{Deserialize, Serialize};

/// 安全获取 vault 锁（mutex 中毒时返回错误而非 panic）
/// 同时检查自动锁定状态
macro_rules! lock_vault {
    ($state:expr) => {
        match $state.vault.lock() {
            Ok(mut v) => {
                // 检查自动锁定
                let config = byte_pass_core::vault::load_config();
                if v.should_auto_lock(config.auto_lock_minutes) {
                    eprintln!("[byte-pass] 自动锁定：闲置超过 {} 分钟", config.auto_lock_minutes);
                    v.lock();
                }
                // 记录活动
                v.record_activity();
                v
            }
            Err(e) => return ApiResponse::err(format!("内部错误: {}", e)),
        }
    };
}
pub(crate) use lock_vault;

/// 统一 API 响应包装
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

/// 将当前内存中的 vault 数据保存到磁盘。
///
/// 事件（广播到所有窗口）：
/// - 成功：`entries:changed` —— 各视图重拉列表（跨窗口刷新，如 quick-add 落库后主窗口更新）
/// - 失败：`save:status {ok:false}` —— 主窗口显示持久红色横幅，防止改动静默丢失
/// - 成功：`save:status {ok:true}` —— 清除已有横幅（静默，不弹提示）
pub(crate) fn auto_save(state: &crate::state::AppState) {
    use byte_pass_core::vault;
    use tauri::Emitter;
    if let Ok(v) = state.vault.lock() {
        if !v.is_locked {
            if let Some(ref key) = v.master_key {
                let data = model::VaultData {
                    entries: v.entries.clone(),
                    categories: v.categories.clone(),
                    tags: v.tags.clone(),
                };
                let result = vault::save_vault(&v.vault_name, &data, key);
                if let Some(app) = state.app_handle.get() {
                    match result {
                        Ok(()) => {
                            let _ = app.emit("entries:changed", ());
                            let _ = app.emit("save:status", serde_json::json!({ "ok": true }));
                        }
                        Err(e) => {
                            eprintln!("自动保存失败: {}", e);
                            let _ = app.emit(
                                "save:status",
                                serde_json::json!({ "ok": false, "error": e.to_string() }),
                            );
                        }
                    }
                }
            }
        }
    }
}
