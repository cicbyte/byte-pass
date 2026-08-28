//! 条目输入验证

use crate::error::{Error, Result};
use crate::model::EntryInput;

pub fn validate_entry_input(input: &EntryInput) -> Result<()> {
    if input.title.is_empty() { return Err(Error::Vault("标题不能为空".to_string())); }
    if input.title.len() > 100 { return Err(Error::Vault("标题不能超过 100 字符".to_string())); }
    if input.username.len() > 200 { return Err(Error::Vault("用户名不能超过 200 字符".to_string())); }
    if input.password.len() > 1000 { return Err(Error::Vault("密码不能超过 1000 字符".to_string())); }
    if input.note.len() > 5000 { return Err(Error::Vault("备注不能超过 5000 字符".to_string())); }
    if input.category.len() > 50 { return Err(Error::Vault("分类不能超过 50 字符".to_string())); }
    if !input.url.is_empty() && !input.url.starts_with("http://") && !input.url.starts_with("https://") {
        return Err(Error::Vault("URL 格式无效".to_string()));
    }
    if !input.totp_secret.is_empty() {
        let trimmed = input.totp_secret.trim();
        if trimmed.starts_with("otpauth://") {
            // otpauth URI：由 totp 命令负责解析，这里只做基本长度限制
            if trimmed.len() > 1000 {
                return Err(Error::Vault("otpauth URI 过长".to_string()));
            }
        } else {
            let valid = trimmed.chars().all(|c| c.is_ascii_alphabetic() || ('2'..='7').contains(&c));
            if !valid { return Err(Error::Vault("TOTP secret 格式无效（Base32 只允许 A-Z/a-z 和 2-7，或使用 otpauth:// URI）".to_string())); }
        }
    }
    Ok(())
}
