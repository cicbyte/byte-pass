//! 错误类型定义

use thiserror::Error;

/// byte-pass 核心错误类型
#[derive(Error, Debug)]
pub enum Error {
    #[error("加密错误: {0}")]
    Crypto(String),

    #[error("解密错误: {0}")]
    Decrypt(String),

    #[error("vault 文件错误: {0}")]
    Vault(String),

    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON 序列化错误: {0}")]
    Json(#[from] serde_json::Error),

    #[error("密码强度不足: {0}")]
    WeakPassword(String),

    #[error("条目不存在: {0}")]
    EntryNotFound(String),

    #[error("vault 已锁定")]
    VaultLocked,

    #[error("vault 已解锁")]
    VaultAlreadyUnlocked,

    #[error("文件锁定错误: {0}")]
    FileLock(String),

    #[error("TOTP 错误: {0}")]
    Totp(String),

    #[error("剪贴板错误: {0}")]
    Clipboard(String),
}

/// 结果类型别名
pub type Result<T> = std::result::Result<T, Error>;
