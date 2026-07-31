//! HIBP 密码泄露检查

use crate::error::{Error, Result};
use std::time::Duration;

/// 检查密码是否泄露（HIBP k-anonymity，SHA-1）
pub async fn check_password_leaked(password: &str) -> Result<(bool, u32)> {
    use sha1::{Digest, Sha1};

    let mut hasher = Sha1::new();
    hasher.update(password.as_bytes());
    let hash = format!("{:X}", hasher.finalize());
    let prefix = &hash[..5];
    let suffix = &hash[5..];

    let url = format!("https://api.pwnedpasswords.com/range/{}", prefix);

    // 创建 HTTP 客户端，设置 User-Agent 和超时
    let client = reqwest::Client::builder()
        .user_agent(format!("byte-pass/{}", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| Error::Crypto(format!("创建 HTTP 客户端失败: {}", e)))?;

    let response = client.get(&url).send().await
        .map_err(|e| Error::Crypto(format!("HIBP 查询失败: {}", e)))?;

    let body = response.text().await
        .map_err(|e| Error::Crypto(format!("读取 HIBP 响应失败: {}", e)))?;

    for line in body.lines() {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() == 2 && parts[0].eq_ignore_ascii_case(suffix) {
            let count: u32 = parts[1].parse().unwrap_or(0);
            return Ok((true, count));
        }
    }
    Ok((false, 0))
}
