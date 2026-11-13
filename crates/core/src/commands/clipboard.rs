//! 剪贴板操作

use crate::error::{Error, Result};

pub fn read_clipboard() -> Result<String> {
    use arboard::Clipboard;
    let mut clipboard = Clipboard::new()
        .map_err(|e| Error::Clipboard(format!("访问剪贴板失败: {}", e)))?;
    clipboard.get_text()
        .map_err(|e| Error::Clipboard(format!("读取剪贴板失败: {}", e)))
}

pub fn copy_to_clipboard(text: &str) -> Result<()> {
    use arboard::Clipboard;
    let mut clipboard = Clipboard::new()
        .map_err(|e| Error::Clipboard(format!("访问剪贴板失败: {}", e)))?;
    clipboard.set_text(text.to_string())
        .map_err(|e| Error::Clipboard(format!("复制到剪贴板失败: {}", e)))?;
    Ok(())
}
