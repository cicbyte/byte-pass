//! 工具命令：剪贴板、密码生成、TOTP、HIBP

use byte_pass_core::{commands, model};

use super::ApiResponse;

/// 复制到剪贴板（前端以 snake_case 传参）
#[tauri::command(rename_all = "snake_case")]
pub async fn copy_to_clipboard(
    app: tauri::AppHandle,
    text: String,
    clear_after: Option<u32>,
) -> ApiResponse<()> {
    use tauri_plugin_clipboard_manager::ClipboardExt;

    let clipboard = app.clipboard();
    let copied_text = text.clone();
    match clipboard.write_text(text) {
        Ok(_) => {
            if let Some(seconds) = clear_after {
                let app_handle = app.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(tokio::time::Duration::from_secs(seconds as u64)).await;
                    let clipboard = app_handle.clipboard();
                    // 仅当剪贴板内容仍是本次复制的文本时才清空，
                    // 避免误杀用户在这段时间里复制的其他内容
                    let should_clear = clipboard
                        .read_text()
                        .map(|current| current == copied_text)
                        .unwrap_or(false);
                    if should_clear {
                        if let Err(e) = clipboard.clear() {
                            eprintln!("清空剪贴板失败: {}", e);
                        }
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
pub fn generate_password(options: model::PasswordOptions) -> ApiResponse<String> {
    ApiResponse::ok(commands::generate_password(&options))
}

/// 生成口令短语（前端以 snake_case 传参）
#[tauri::command(rename_all = "snake_case")]
pub fn generate_passphrase(word_count: usize, separator: String) -> ApiResponse<String> {
    ApiResponse::ok(commands::generate_passphrase(word_count, &separator))
}

/// 获取 TOTP 验证码
#[tauri::command]
pub fn get_totp(secret: String) -> ApiResponse<(String, u64)> {
    match commands::generate_totp(&secret) {
        Ok(result) => ApiResponse::ok(result),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 检查密码是否泄露 (HIBP)
#[tauri::command]
pub async fn check_password_leaked(password: String) -> ApiResponse<(bool, u32)> {
    match commands::check_password_leaked(&password).await {
        Ok(result) => ApiResponse::ok(result),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}
