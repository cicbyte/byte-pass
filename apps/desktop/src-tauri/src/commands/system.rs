//! 系统级命令：健康检查、本地数据目录、打开文件夹/URL
//!
//! data_dir 不再依赖 cicbyte-core，改为返回 OS 标准的 app data 目录（ByteLog Desktop 本地根）。

use tauri::Manager;

/// 健康检查（前端验证 invoke 链路）
#[tauri::command]
pub fn ping() -> String {
    "pong".into()
}

/// 本地数据目录（ByteLog Desktop 本地配置/缓存根，OS 标准 app data 目录）
///
/// 薄客户端本地只存少量缓存/日志；连接凭据走 Stronghold（F1a），UI 偏好走前端 localStorage。
#[tauri::command]
pub fn data_dir(app: tauri::AppHandle) -> Result<String, String> {
    let path = app.path().app_data_dir().map_err(|e| e.to_string())?;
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

/// 用系统默认浏览器打开 URL
#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let cmd = "cmd";
    #[cfg(target_os = "windows")]
    let args = ["/C", "start", "", &url];
    #[cfg(target_os = "macos")]
    let cmd = "open";
    #[cfg(target_os = "macos")]
    let args = [&url];
    #[cfg(target_os = "linux")]
    let cmd = "xdg-open";
    #[cfg(target_os = "linux")]
    let args = [&url];

    std::process::Command::new(cmd)
        .args(&args)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}
