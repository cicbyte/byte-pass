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
        let valid = input.totp_secret.chars().all(|c| c.is_ascii_alphabetic() || ('2'..='7').contains(&c));
        if !valid { return Err(Error::Vault("TOTP secret 格式无效（Base32 只允许 A-Z/a-z 和 2-7）".to_string())); }
    }
    Ok(())
}
