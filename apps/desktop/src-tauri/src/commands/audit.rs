//! 密码健康审计命令：本地报告 + HIBP 批量泄露检查（带进度事件）

use byte_pass_core::{commands, model};
use serde_json::json;
use tauri::Emitter;

use super::{ApiResponse, lock_vault};

/// 本地审计报告（弱密码 / 重复使用 / 健康分），瞬时完成
#[tauri::command]
pub fn get_audit_report(
    state: tauri::State<'_, crate::state::AppState>,
) -> ApiResponse<commands::audit::AuditReport> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }
    ApiResponse::ok(commands::audit::audit_entries(&vault.entries))
}

/// HIBP 批量泄露检查（按密码去重逐个查询）
///
/// 进度通过 `audit:progress {done,total}` 广播到所有窗口；
/// 去重后每个密码间 100ms 节流，避免大库触发限流。
#[tauri::command]
pub async fn check_leaks(app: tauri::AppHandle) -> ApiResponse<Vec<commands::audit::AuditItem>> {
    use tauri::Manager;

    // 同步快照后立即释放状态锁，避免跨 await 持有
    let (snapshot, emitter) = {
        let state = app.state::<crate::state::AppState>();
        let vault = match state.vault.lock() {
            Ok(v) => v,
            Err(_) => return ApiResponse::err("状态锁中毒".to_string()),
        };
        if vault.is_locked {
            return ApiResponse::err("vault 已锁定");
        }
        let snapshot: Vec<model::Entry> = vault.entries.clone();
        (snapshot, app.clone())
    };

    // 去重分组在异步块外完成，batch_check_leaks 内部也会去重——
    // 这里自行循环以获得逐密码的进度粒度
    let mut groups: std::collections::HashMap<String, Vec<model::Entry>> =
        std::collections::HashMap::new();
    for e in snapshot.iter().filter(|e| !e.deleted && !e.password.is_empty()) {
        groups.entry(e.password.clone()).or_default().push(e.clone());
    }
    let total = groups.len();
    if total == 0 {
        return ApiResponse::ok(Vec::new());
    }
    let _ = emitter.emit("audit:progress", json!({ "done": 0, "total": total }));

    let mut leaked: Vec<commands::audit::AuditItem> = Vec::new();
    for (done, (password, entries)) in groups.into_iter().enumerate() {
        match commands::check_password_leaked(&password).await {
            Ok((true, count)) => {
                let detail = format!("出现于 {} 次已知泄露", count);
                for e in &entries {
                    leaked.push(commands::audit::AuditItem {
                        id: e.id.clone(),
                        title: e.title.clone(),
                        username: e.username.clone(),
                        detail: detail.clone(),
                    });
                }
            }
            // 未泄露：跳过
            Ok((false, _)) => {}
            Err(e) => {
                let _ = emitter.emit("audit:progress", json!({ "done": total, "total": total, "aborted": true }));
                return ApiResponse::err(format!("第 {} 个密码检查失败：{}", done + 1, e));
            }
        }
        let _ = emitter.emit(
            "audit:progress",
            json!({ "done": done + 1, "total": total }),
        );
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    leaked.sort_by(|a, b| a.title.cmp(&b.title));
    ApiResponse::ok(leaked)
}
