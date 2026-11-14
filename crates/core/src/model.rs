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

/// 常用资料类型（稳定存储值 + 中文展示名）
pub const COMMON_FIELD_KINDS: [(&str, &str); 6] = [
    ("username", "用户名"),
    ("email", "邮箱"),
    ("phone", "手机"),
    ("name", "姓名"),
    ("address", "地址"),
    ("other", "其他"),
];

/// 常用资料类型展示名
pub fn common_kind_label(kind: &str) -> &'static str {
    COMMON_FIELD_KINDS
        .iter()
        .find(|(key, _)| *key == kind)
        .map(|(_, label)| *label)
        .unwrap_or("其他")
}

/// 常用资料：手机、邮箱、用户名、姓名、地址等，加密保存在保险库内。
/// 条目表单输入前缀时据此联想；deleted 为软删除墓碑，供多端合并时传播删除。
#[derive(Debug, Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct CommonField {
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub label: String,
    pub value: String,
    #[serde(default)]
    pub deleted: bool,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub updated_at: i64,
}

/// 新增 / 编辑常用资料输入
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommonFieldInput {
    pub kind: String,
    #[serde(default)]
    pub label: String,
    pub value: String,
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
    /// 常用资料（手机 / 邮箱 / 用户名等），旧保险库缺省为空
    #[serde(default)]
    pub common_fields: Vec<CommonField>,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_data_without_common_fields_remains_compatible() {
        // 旧版保险库明文没有 common_fields 字段：按缺省空列表解析
        let legacy: VaultData =
            serde_json::from_str(r#"{"entries":[],"categories":["工作"],"tags":["旧"]}"#).unwrap();
        assert!(legacy.common_fields.is_empty());
        assert_eq!(legacy.categories, vec!["工作"]);

        // 新字段随 VaultData 一并序列化 / 反序列化
        let mut data = legacy;
        data.common_fields.push(CommonField {
            id: "f1".into(),
            kind: "phone".into(),
            label: "工作".into(),
            value: "13800138000".into(),
            deleted: false,
            created_at: 1,
            updated_at: 2,
        });
        let json = serde_json::to_string(&data).unwrap();
        let restored: VaultData = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.common_fields.len(), 1);
        assert_eq!(restored.common_fields[0].value, "13800138000");
        assert_eq!(restored.common_fields[0].kind, "phone");
    }
}
