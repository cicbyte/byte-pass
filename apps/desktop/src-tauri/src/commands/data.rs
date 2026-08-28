//! 数据导入导出命令

use byte_pass_core::commands;
use std::path::Path;

use super::{ApiResponse, auto_save, lock_vault};

/// 导出条目到文件
#[tauri::command]
pub fn export_entries(
    state: tauri::State<'_, crate::state::AppState>,
    format: String,
    path: String,
    password: Option<String>,
) -> ApiResponse<usize> {
    let vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }

    let fmt = match format.as_str() {
        "json" => commands::export::ExportFormat::Json,
        "csv" => commands::export::ExportFormat::Csv,
        "encrypted-json" => commands::export::ExportFormat::EncryptedJson,
        _ => return ApiResponse::err(format!("不支持的格式: {}，可选 json / csv / encrypted-json", format)),
    };

    match commands::export::export_entries(&vault.entries, fmt, Path::new(&path), password.as_deref()) {
        Ok(count) => ApiResponse::ok(count),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 预览导入（返回条目列表，不实际写入；加密导出文件需传导出密码）
#[tauri::command]
pub fn preview_import(path: String, password: Option<String>) -> ApiResponse<Vec<commands::export::ImportResult>> {
    match commands::export::import_entries(Path::new(&path), password.as_deref()) {
        Ok(results) => ApiResponse::ok(results),
        Err(e) => ApiResponse::err(e.to_string()),
    }
}

/// 执行导入（将文件中的条目合并到当前保险库；加密导出文件需传导出密码）
#[tauri::command]
pub fn import_entries(
    state: tauri::State<'_, crate::state::AppState>,
    path: String,
    password: Option<String>,
) -> ApiResponse<usize> {
    let parsed = match commands::export::parse_import_entries(Path::new(&path), password.as_deref()) {
        Ok(entries) => entries,
        Err(e) => return ApiResponse::err(e.to_string()),
    };

    let mut vault = lock_vault!(state);
    if vault.is_locked {
        return ApiResponse::err("vault 已锁定");
    }

    let mut imported = 0;
    for input in parsed {
        match commands::add_entry(&mut vault.entries, input) {
            Ok(_) => imported += 1,
            Err(_) => {} // 跳过无效条目
        }
    }

    drop(vault);
    auto_save(&state);
    ApiResponse::ok(imported)
}
