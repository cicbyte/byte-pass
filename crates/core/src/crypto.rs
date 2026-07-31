//! 加密模块：Argon2id 密钥派生 + XChaCha20-Poly1305 加解密

use argon2::Argon2;
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305, XNonce,
};
use rand::rngs::OsRng;
use rand::RngCore;
use zeroize::{Zeroize, Zeroizing};

use crate::error::{Error, Result};
use crate::model::KdfParams;

/// 默认 KDF 参数
pub fn default_kdf_params() -> KdfParams {
    KdfParams {
        algorithm: "argon2id".to_string(),
        salt: generate_salt(16),
        mem_cost: 65536, // 64 MiB
        time_cost: 3,
        parallelism: 4,
    }
}

/// 生成随机 salt
pub fn generate_salt(len: usize) -> Vec<u8> {
    let mut salt = vec![0u8; len];
    OsRng.fill_bytes(&mut salt);
    salt
}

/// 生成随机 nonce (24 bytes for XChaCha20)
pub fn generate_nonce() -> Vec<u8> {
    let mut nonce = vec![0u8; 24];
    OsRng.fill_bytes(&mut nonce);
    nonce
}

/// 使用 Argon2id 从主密码派生密钥（返回 Zeroizing 自动清零）
pub fn derive_key(password: &[u8], kdf_params: &KdfParams) -> Result<Zeroizing<Vec<u8>>> {
    let mut key = Zeroizing::new(vec![0u8; 32]); // 256-bit key

    let params = argon2::Params::new(
        kdf_params.mem_cost,
        kdf_params.time_cost,
        kdf_params.parallelism,
        Some(32),
    )
    .map_err(|e| Error::Crypto(format!("Argon2 参数错误: {}", e)))?;

    let argon2 = Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);

    argon2
        .hash_password_into(password, &kdf_params.salt, &mut *key)
        .map_err(|e| Error::Crypto(format!("密钥派生失败: {}", e)))?;

    Ok(key)
}

/// 使用 XChaCha20-Poly1305 加密数据
pub fn encrypt(key: &[u8], nonce: &[u8], plaintext: &[u8]) -> Result<Vec<u8>> {
    let cipher = XChaCha20Poly1305::new_from_slice(key)
        .map_err(|e| Error::Crypto(format!("创建加密器失败: {}", e)))?;

    let nonce = XNonce::from_slice(nonce);

    cipher
        .encrypt(nonce, plaintext)
        .map_err(|e| Error::Crypto(format!("加密失败: {}", e)))
}

/// 使用 XChaCha20-Poly1305 解密数据
pub fn decrypt(key: &[u8], nonce: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>> {
    let cipher = XChaCha20Poly1305::new_from_slice(key)
        .map_err(|e| Error::Decrypt(format!("创建解密器失败: {}", e)))?;

    let nonce = XNonce::from_slice(nonce);

    cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| Error::Decrypt(format!("解密失败: {}", e)))
}

/// 检查密码强度
pub fn check_password_strength(password: &str) -> (String, bool) {
    let len = password.len();
    let has_lower = password.chars().any(|c| c.is_lowercase());
    let has_upper = password.chars().any(|c| c.is_uppercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_symbol = password.chars().any(|c| !c.is_alphanumeric());

    let mut score: i32 = 0;

    // 长度分数
    if len >= 8 { score += 1; }
    if len >= 12 { score += 1; }
    if len >= 16 { score += 1; }

    // 字符集分数
    if has_lower { score += 1; }
    if has_upper { score += 1; }
    if has_digit { score += 1; }
    if has_symbol { score += 1; }

    // 常见密码模式扣分
    let lower_password = password.to_lowercase();

    // 常见弱密码
    let common_passwords = [
        "password", "12345678", "qwerty", "abc123", "monkey", "master",
        "dragon", "login", "princess", "football", "shadow", "sunshine",
        "trustno1", "iloveyou", "batman", "access", "hello", "charlie",
    ];
    if common_passwords.iter().any(|&p| lower_password.contains(p)) {
        score = score.saturating_sub(3);
    }

    // 连续字符检测（如 123, abc, qwe）
    let has_sequence = password.as_bytes().windows(3).any(|w| {
        (w[1] == w[0] + 1 && w[2] == w[1] + 1) || // 递增
        (w[1] == w[0] - 1 && w[2] == w[1] - 1)    // 递减
    });
    if has_sequence {
        score = score.saturating_sub(1);
    }

    // 重复字符检测（如 aaa, 111）
    let has_repeated = password.as_bytes().windows(3).any(|w| {
        w[0] == w[1] && w[1] == w[2]
    });
    if has_repeated {
        score = score.saturating_sub(1);
    }

    // 键盘模式检测（如 qwe, asd, zxc）
    let keyboard_patterns = ["qwe", "asd", "zxc", "qaz", "wsx", "edc"];
    if keyboard_patterns.iter().any(|&p| lower_password.contains(p)) {
        score = score.saturating_sub(1);
    }

    // 纯数字或纯字母扣分
    if password.chars().all(|c| c.is_ascii_digit()) || password.chars().all(|c| c.is_alphabetic()) {
        score = score.saturating_sub(2);
    }

    let (strength, is_valid) = match score {
        0..=3 => ("弱".to_string(), false),
        4..=5 => ("中".to_string(), true),
        6..=7 => ("强".to_string(), true),
        _ => ("非常强".to_string(), true),
    };

    (strength, is_valid)
}

/// 安全擦除内存
pub fn secure_zero(data: &mut Vec<u8>) {
    data.zeroize();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let password = b"test_password_123!";
        let kdf_params = default_kdf_params();
        let key = derive_key(password, &kdf_params).unwrap();
        let nonce = generate_nonce();

        let plaintext = b"Hello, byte-pass!";
        let ciphertext = encrypt(&key, &nonce, plaintext).unwrap();
        let decrypted = decrypt(&key, &nonce, &ciphertext).unwrap();

        assert_eq!(plaintext.to_vec(), decrypted);
    }

    #[test]
    fn test_password_strength() {
        assert_eq!(check_password_strength("123"), ("弱".to_string(), false));
        assert_eq!(check_password_strength("Password1!"), ("强".to_string(), true));
        // 25 位密码应该被评为"非常强"
        assert_eq!(
            check_password_strength("MyV3ryStr0ng!P@ssw0rd!1234"),
            ("非常强".to_string(), true)
        );
    }
}
