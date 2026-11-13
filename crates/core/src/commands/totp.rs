//! TOTP 验证码生成

use crate::error::{Error, Result};

/// 由存储的 secret 构建 TOTP 实例
///
/// 支持两种格式：
/// - `otpauth://totp/...` URI（Google Authenticator 迁移格式）：
///   完整解析 algorithm（SHA1/SHA256/SHA512）、digits（6/8）、period
/// - 纯 Base32 字符串：按业界默认 SHA1 / 6 位 / 30 秒
fn build_totp(secret: &str) -> Result<totp_rs::TOTP> {
    let trimmed = secret.trim();

    if trimmed.starts_with("otpauth://") {
        let totp = totp_rs::TOTP::from_url(trimmed)
            .map_err(|e| Error::Totp(format!("otpauth URI 解析失败: {}", e)))?;
        // 仅支持 totp（hotp 基于计数器，与实时验证码场景不符）
        if trimmed.starts_with("otpauth://hotp/") {
            return Err(Error::Totp("仅支持 otpauth://totp/ 格式的 URI".to_string()));
        }
        // period=0 会在生成校验码与剩余秒数时除零 panic
        if totp.step == 0 {
            return Err(Error::Totp("TOTP 周期（period）必须大于 0".to_string()));
        }
        Ok(totp)
    } else {
        use data_encoding::BASE32;
        let bytes = BASE32
            .decode(trimmed.to_uppercase().as_bytes())
            .map_err(|_| Error::Totp("TOTP secret Base32 解码失败".to_string()))?;
        Ok(totp_rs::TOTP::new(totp_rs::Algorithm::SHA1, 6, 1, 30, bytes, None, String::new())
            .map_err(|e| Error::Totp(format!("创建 TOTP 失败: {}", e)))?)
    }
}

/// 剩余秒数（按实例的 period 计算，兼容非 30 秒周期）
fn remaining_seconds(step: u64) -> u64 {
    let now = chrono::Utc::now().timestamp().max(0) as u64;
    step - (now % step)
}

pub fn generate_totp(secret: &str) -> Result<(String, u64)> {
    let totp = build_totp(secret)?;
    let code = totp
        .generate_current()
        .map_err(|e| Error::Totp(format!("生成 TOTP 失败: {}", e)))?;
    Ok((code, remaining_seconds(totp.step)))
}

#[cfg(test)]
mod tests {
    use super::*;

    // RFC 6238 附录 B 测试密钥 "12345678901234567890" 的 Base32（GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ）
    const BASE32_SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";

    #[test]
    fn test_plain_base32_defaults_sha1_6_digits() {
        let (code, remaining) = generate_totp(BASE32_SECRET).unwrap();
        assert_eq!(code.len(), 6, "纯 Base32 默认 6 位");
        assert!(code.chars().all(|c| c.is_ascii_digit()));
        assert!(remaining > 0 && remaining <= 30);
    }

    #[test]
    fn test_otpauth_uri_sha256_8_digits() {
        let uri = format!(
            "otpauth://totp/Test:user%40test.com?secret={}&issuer=Test&algorithm=SHA256&digits=8&period=60",
            BASE32_SECRET
        );
        let (code, remaining) = generate_totp(&uri).unwrap();
        assert_eq!(code.len(), 8, "URI 显式 digits=8 应生成 8 位");
        assert!(code.chars().all(|c| c.is_ascii_digit()));
        assert!(remaining > 0 && remaining <= 60, "周期 60 秒，剩余应 ≤ 60");
    }

    #[test]
    fn test_otpauth_uri_default_sha1_6_digits() {
        let uri = format!("otpauth://totp/Test?secret={}", BASE32_SECRET);
        let (code, _) = generate_totp(&uri).unwrap();
        assert_eq!(code.len(), 6, "URI 未指定 digits 默认 6 位");
    }

    #[test]
    fn test_hotp_uri_rejected() {
        let uri = format!("otpauth://hotp/Test?secret={}&counter=1", BASE32_SECRET);
        assert!(generate_totp(&uri).is_err());
    }

    #[test]
    fn test_invalid_base32_rejected() {
        assert!(generate_totp("不是合法base32!!!").is_err());
    }

    #[test]
    fn test_zero_period_rejected() {
        let uri = format!("otpauth://totp/Test?secret={}&period=0", BASE32_SECRET);
        assert!(generate_totp(&uri).is_err());
    }
}
