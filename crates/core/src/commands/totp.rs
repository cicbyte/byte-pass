//! TOTP 验证码生成

use crate::error::{Error, Result};

pub fn generate_totp(secret: &str) -> Result<(String, u64)> {
    use data_encoding::BASE32;
    use totp_rs::{Algorithm, TOTP};

    let bytes = BASE32
        .decode(secret.to_uppercase().as_bytes())
        .map_err(|_| Error::Totp("TOTP secret Base32 解码失败".to_string()))?;

    let totp = TOTP::new(Algorithm::SHA1, 6, 1, 30, bytes)
        .map_err(|e| Error::Totp(format!("创建 TOTP 失败: {}", e)))?;

    let code = totp.generate_current()
        .map_err(|e| Error::Totp(format!("生成 TOTP 失败: {}", e)))?;

    let remaining = 30 - (chrono::Utc::now().timestamp() as u64 % 30);
    Ok((code, remaining))
}
