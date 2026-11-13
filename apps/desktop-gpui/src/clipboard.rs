//! clipboard —— 复制 + 自动清除（对齐 Tauri 版 copy_to_clipboard 的 clear_after）。

use std::time::Duration;

/// 只有剪贴板内容仍是本次复制的文本时才清空（避免误清用户后来复制的其他内容）
pub fn should_clear(current: Option<&str>, copied: &str) -> bool {
    current.is_some_and(|cur| cur == copied)
}

/// 复制文本；`clear_after` 秒 > 0 表示到点自动清空（时长按设置页「剪贴板自动清除」），0 = 不清
pub fn copy(text: &str, clear_after: u32) {
    if text.is_empty() {
        return;
    }
    let _ = byte_pass_core::commands::copy_to_clipboard(text);
    if clear_after > 0 {
        let secs = byte_pass_core::vault::load_config().clipboard_clear_seconds.max(1);
        let copied = text.to_string();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(u64::from(secs)));
            let current = byte_pass_core::commands::read_clipboard().ok();
            if should_clear(current.as_deref(), &copied) {
                let _ = byte_pass_core::commands::copy_to_clipboard("");
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::should_clear;

    #[test]
    fn only_clears_when_clipboard_still_matches() {
        assert!(should_clear(Some("secret"), "secret"));
        assert!(!should_clear(Some("other"), "secret"));
        assert!(!should_clear(None, "secret"));
    }
}
