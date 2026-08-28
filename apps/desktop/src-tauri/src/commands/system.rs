//! 系统级命令：健康检查、本地数据目录、打开文件夹/URL
//!
//! data_dir 不再依赖 cicbyte-core，改为返回 OS 标准的 app data 目录（ByteLog Desktop 本地根）。

use crate::state::AppState;

/// 健康检查（前端验证 invoke 链路）
#[tauri::command]
pub fn ping() -> String {
    "pong".into()
}

/// 启动时全局快捷键注册警告（取后清空）
#[tauri::command]
pub fn get_shortcut_warnings(state: tauri::State<AppState>) -> Vec<String> {
    state.take_shortcut_warnings()
}

/// 打开开发者控制台（仅启用 devtools feature 的开发构建可用）
#[tauri::command]
pub fn open_devtools(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(feature = "devtools")]
    {
        use tauri::Manager;
        let windows = app.webview_windows();
        if let Some((_, window)) = windows.into_iter().next() {
            window.open_devtools();
            Ok(())
        } else {
            Err("无法获取主窗口".to_string())
        }
    }
    #[cfg(not(feature = "devtools"))]
    {
        let _ = &app;
        Err("开发者工具仅在开发构建中可用".to_string())
    }
}

/// 本地数据目录（~/.cicbyte/apps/byte-pass）
#[tauri::command]
pub fn data_dir() -> Result<String, String> {
    let path = byte_pass_core::vault::data_dir();
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

/// 在系统文件管理器中打开指定目录
///
/// 跨平台实现：
/// - Windows: `explorer.exe /select,<path>`（若 path 是文件则定位到该文件并选中，目录则打开）
/// - macOS:   `open <path>`（Finder 打开）
/// - Linux:   `xdg-open <path>`（默认文件管理器打开）
#[tauri::command]
pub fn open_in_folder(path: String) -> Result<(), String> {
    use std::process::Command;
    let p = std::path::Path::new(&path);
    if !p.exists() {
        return Err(format!("路径不存在：{path}"));
    }
    let result = if cfg!(target_os = "windows") {
        if p.is_dir() {
            Command::new("explorer.exe").arg(p).spawn()
        } else {
            Command::new("explorer.exe")
                .arg(format!("/select,{}", p.display()))
                .spawn()
        }
    } else if cfg!(target_os = "macos") {
        if p.is_file() {
            Command::new("open").arg("-R").arg(p).spawn()
        } else {
            Command::new("open").arg(p).spawn()
        }
    } else {
        Command::new("xdg-open").arg(p).spawn()
    };
    match result {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("打开失败：{e}")),
    }
}

/// 用系统默认浏览器打开 URL（安全实现，无 shell 注入风险）
#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    // 校验 URL scheme，防止 shell 注入
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("仅支持 http/https 协议".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        // 使用 explorer.exe 打开 URL，避免 cmd.exe shell 解释特殊字符
        std::process::Command::new("explorer.exe")
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
