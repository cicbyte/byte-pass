//! 数据模型定义

use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// 密码条目
#[derive(Debug, Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub username: String,
    pub password: String,
    pub url: String,
    pub note: String,
    pub totp_secret: String,
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub archived: bool,
    /// 回收站（软删除）标记：true 时不出现在正常列表/搜索/收藏中
    #[serde(default)]
    pub deleted: bool,
    /// 进入回收站的时间（软删除标记为 true 时有值）
    #[serde(default)]
    pub deleted_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// 新增/编辑条目输入
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntryInput {
    pub title: String,
    pub username: String,
    pub password: String,
    pub url: String,
    pub note: String,
    pub totp_secret: String,
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// 导入源携带的收藏标记（UI/CLI 新建时缺省 false）
    #[serde(default)]
    pub favorite: bool,
}

/// Vault 文件头（明文存储）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultHeader {
    pub version: u8,
    /// 单调递增版本号：每次保存 +1，同步时防回滚/判断新旧
    #[serde(default)]
    pub revision: u64,
    /// 最后保存时间（Unix 秒），同步冲突时辅助判断
    #[serde(default)]
    pub updated_at: i64,
    pub kdf: KdfParams,
    pub cipher: String,
    pub nonce: Vec<u8>,
    pub hint: String,
}

/// KDF 参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KdfParams {
    pub algorithm: String,
    pub salt: Vec<u8>,
    pub mem_cost: u32,
    pub time_cost: u32,
    pub parallelism: u32,
}

/// Vault 完整结构（加密后存储）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultFile {
    pub header: VaultHeader,
    pub ciphertext: Vec<u8>,
}

/// Vault 持久化数据（加密后存储的内容）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultData {
    pub entries: Vec<Entry>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// 保险库注册条目（存储在 vaults.json 中）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultEntry {
    pub name: String,
    pub file: String,
    pub hint: String,
    pub created_at: i64,
}

/// 解锁结果（返回数据 + 密钥用于后续保存）
pub struct UnlockResult {
    pub data: VaultData,
    pub master_key: zeroize::Zeroizing<Vec<u8>>,
}

/// 用户配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub auto_lock_minutes: u32,
    pub clipboard_clear_seconds: u32,
    pub theme: String,
    pub language: String,
    pub hide_to_tray: bool,
    pub shortcuts: Shortcuts,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            auto_lock_minutes: 5,
            clipboard_clear_seconds: 20,
            theme: "dark".to_string(),
            language: "zh".to_string(),
            hide_to_tray: true,
            shortcuts: Shortcuts::default(),
        }
    }
}

/// 快捷键配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shortcuts {
    /// 快速搜索窗口
    pub quick_search: String,
    /// 快速添加窗口
    pub quick_add: String,
    /// 锁定保险库
    pub lock: String,
    /// 显示/隐藏主窗口
    pub toggle_window: String,
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            quick_search: "Ctrl+Alt+Space".to_string(),
            quick_add: "Ctrl+Alt+N".to_string(),
            lock: "Ctrl+Alt+L".to_string(),
            toggle_window: "Ctrl+Alt+M".to_string(),
        }
    }
}

/// 密码生成选项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordOptions {
    pub length: usize,
    pub use_lowercase: bool,
    pub use_uppercase: bool,
    pub use_digits: bool,
    pub use_symbols: bool,
    pub exclude_ambiguous: bool,
}

impl Default for PasswordOptions {
    fn default() -> Self {
        Self {
            length: 20,
            use_lowercase: true,
            use_uppercase: true,
            use_digits: true,
            use_symbols: true,
            exclude_ambiguous: false,
        }
    }
}

/// 条目搜索查询
#[derive(Debug, Clone, Default)]
pub struct SearchQuery {
    pub keyword: String,
    pub category: Option<String>,
    pub include_archived: bool,
}
