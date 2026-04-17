//! 壁纸管理命令：上传 / 列表 / 删除（本地 app_data_dir/wallpapers/）
//!
//! 壁纸是桌面外壳能力（PRD §3.1 保留项），与博客业务无关。
//! 文件存于本地数据目录，前端 wallpaper store 经 asset 协议（convertFileSrc）渲染缩略图。

use std::fs;
use std::path::PathBuf;
use tauri::Manager;

/// 壁纸存放目录：{app_data_dir}/wallpapers/
fn wallpapers_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let dir = base.join("wallpapers");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

/// 上传壁纸：把源图片复制到 wallpapers/ 下，加时间戳前缀避免重名，返回最终文件名
#[tauri::command]
pub fn upload_wallpaper(app: tauri::AppHandle, src_path: String) -> Result<String, String> {
    let src = std::path::Path::new(&src_path);
    if !src.exists() {
        return Err(format!("源文件不存在：{src_path}"));
    }
    let dir = wallpapers_dir(&app)?;
    let orig_name = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("wallpaper.png");
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let final_name = format!("{ts}_{orig_name}");
    let dest = dir.join(&final_name);
    fs::copy(src, &dest).map_err(|e| e.to_string())?;
    Ok(final_name)
}

/// 列出所有壁纸文件名（仅常见图片格式，按名排序）
#[tauri::command]
pub fn list_wallpapers(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let dir = wallpapers_dir(&app)?;
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                let lower = name.to_lowercase();
                if ["png", "jpg", "jpeg", "webp", "gif", "bmp", "avif"]
                    .iter()
                    .any(|ext| lower.ends_with(ext))
                {
                    names.push(name.to_string());
                }
            }
        }
    }
    names.sort();
    Ok(names)
}

/// 删除指定壁纸文件（防路径穿越：拒绝含分隔符或 .. 的输入）
#[tauri::command]
pub fn delete_wallpaper(app: tauri::AppHandle, filename: String) -> Result<(), String> {
    let dir = wallpapers_dir(&app)?;
    if filename.contains('/') || filename.contains('\\') || filename.contains("..") {
        return Err("非法文件名".into());
    }
    let path = dir.join(&filename);
    if !path.exists() {
        return Err(format!("壁纸不存在：{filename}"));
    }
    fs::remove_file(&path).map_err(|e| e.to_string())?;
    Ok(())
}
