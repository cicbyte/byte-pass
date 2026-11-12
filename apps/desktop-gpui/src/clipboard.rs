//! clipboard —— 复制 + 自动清除（对齐 Tauri 版 copy_to_clipboard 的 clear_after）。

use std::time::Duration;

/// 复制文本；`clear_after` 秒后自动清空剪贴板（0 = 不清）
pub fn copy(text: &str, clear_after: u32) {
    if text.is_empty() {
        return;
    }
    let _ = byte_pass_core::commands::copy_to_clipboard(text);
    if clear_after > 0 {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(u64::from(clear_after)));
            let _ = byte_pass_core::commands::copy_to_clipboard("");
        });
    }
}
