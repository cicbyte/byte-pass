//! totp —— TOTP 验证码工具（活码 + 倒计时）。

use byte_pass_core::commands::generate_totp;

/// 取当前验证码与剩余秒数（供条目详情 / TOTP 工具共用）
pub fn code_now(secret: &str) -> Option<(String, u64)> {
    generate_totp(secret).ok()
}
