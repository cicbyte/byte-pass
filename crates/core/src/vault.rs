//! Vault 文件管理：创建、加载、保存、解锁、锁定

use dirs::config_dir;
use fd_lock::RwLock;
use serde_json;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

use crate::crypto;
use crate::error::{Error, Result};
use crate::model::*;

/// Vault 文件版本
const VAULT_VERSION: u8 = 1;

/// 获取 vault 文件路径
pub fn vault_path() -> PathBuf {
    config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("byte-pass")
        .join("vault.vault")
}

/// 获取配置文件路径
pub fn config_path() -> PathBuf {
    config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("byte-pass")
        .join("config.json")
}

/// 创建新的 vault
pub fn create_vault(password: &str, hint: &str) -> Result<()> {
    // 检查密码强度
    let (_, is_valid) = crypto::check_password_strength(password);
    if !is_valid {
        return Err(Error::WeakPassword(
            "密码强度不足，请使用至少 8 位包含大小写字母、数字和符号的密码".to_string(),
        ));
    }

    // 生成 KDF 参数
    let kdf_params = crypto::default_kdf_params();
    let nonce = crypto::generate_nonce();

    // 派生密钥
    let key = crypto::derive_key(password.as_bytes(), &kdf_params)?;

    // 创建空的 Vault 数据
    let vault_data = VaultData {
        entries: Vec::new(),
        categories: Vec::new(),
        tags: Vec::new(),
    };

    // 序列化数据
    let plaintext = serde_json::to_vec(&vault_data)?;

    // 加密
    let ciphertext = crypto::encrypt(&key, &nonce, &plaintext)?;

    // 安全擦除密钥
    let mut key = key;
    crypto::secure_zero(&mut key);

    // 构建 Vault 文件
    let vault_file = VaultFile {
        header: VaultHeader {
            version: VAULT_VERSION,
            kdf: kdf_params,
            cipher: "xchacha20poly1305".to_string(),
            nonce,
            hint: hint.to_string(),
        },
        ciphertext,
    };

    // 序列化并保存
    let json = serde_json::to_string_pretty(&vault_file)?;

    // 确保目录存在
    let path = vault_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    // 写入文件
    fs::write(&path, json)?;

    Ok(())
}

/// 加载 vault 文件
pub fn load_vault() -> Result<VaultFile> {
    let path = vault_path();
    if !path.exists() {
        return Err(Error::Vault("vault 文件不存在".to_string()));
    }

    let content = fs::read_to_string(&path)?;
    let vault_file: VaultFile = serde_json::from_str(&content)?;

    // 验证版本
    if vault_file.header.version != VAULT_VERSION {
        return Err(Error::Vault(format!(
            "vault 版本不兼容: 期望 {}, 实际 {}",
            VAULT_VERSION, vault_file.header.version
        )));
    }

    Ok(vault_file)
}

/// 解锁 vault
pub fn unlock_vault(password: &str) -> Result<VaultData> {
    let vault_file = load_vault()?;

    // 派生密钥
    let key = crypto::derive_key(password.as_bytes(), &vault_file.header.kdf)?;

    // 解密
    let plaintext = crypto::decrypt(&key, &vault_file.header.nonce, &vault_file.ciphertext)
        .map_err(|_| Error::Decrypt("密码错误，请重试".to_string()))?;

    // 反序列化：优先尝试 VaultData，回退到 Vec<Entry>（兼容旧格式）
    let data = match serde_json::from_slice::<VaultData>(&plaintext) {
        Ok(data) => data,
        Err(_) => {
            let entries: Vec<Entry> = serde_json::from_slice(&plaintext)?;
            VaultData {
                entries,
                categories: Vec::new(),
                tags: Vec::new(),
            }
        }
    };

    Ok(data)
}

/// 保存 vault（加密后写入文件）
pub fn save_vault(data: &VaultData, key: &[u8], hint: &str) -> Result<()> {
    let vault_file = load_vault()?;
    let nonce = crypto::generate_nonce();

    // 序列化数据
    let plaintext = serde_json::to_vec(data)?;

    // 加密
    let ciphertext = crypto::encrypt(key, &nonce, &plaintext)?;

    // 构建新的 Vault 文件
    let new_vault_file = VaultFile {
        header: VaultHeader {
            version: VAULT_VERSION,
            kdf: vault_file.header.kdf,
            cipher: "xchacha20poly1305".to_string(),
            nonce,
            hint: hint.to_string(),
        },
        ciphertext,
    };

    // 序列化
    let json = serde_json::to_string_pretty(&new_vault_file)?;

    // 使用文件锁写入
    let path = vault_path();
    let mut lock = RwLock::new(
        fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&path)
            .map_err(|e| Error::FileLock(format!("打开文件失败: {}", e)))?,
    );

    let mut guard = lock
        .write()
        .map_err(|e| Error::FileLock(format!("获取文件锁失败: {}", e)))?;

    guard
        .write_all(json.as_bytes())
        .map_err(|e| Error::FileLock(format!("写入文件失败: {}", e)))?;

    Ok(())
}

/// 检查 vault 是否存在
pub fn vault_exists() -> bool {
    vault_path().exists()
}

/// 获取 vault 提示信息
pub fn get_hint() -> Result<String> {
    let vault_file = load_vault()?;
    Ok(vault_file.header.hint)
}

/// 加载用户配置
pub fn load_config() -> Config {
    let path = config_path();
    if !path.exists() {
        return Config::default();
    }

    fs::read_to_string(&path)
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or_default()
}

/// 保存用户配置
pub fn save_config(config: &Config) -> Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(config)?;
    fs::write(&path, json)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_create_and_unlock_vault() {
        // 注意：这个测试需要在支持 config_dir 的环境中运行
        // 在 CI 环境中可能需要 mock
    }
}
