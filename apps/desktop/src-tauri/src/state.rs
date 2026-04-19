//! 应用状态

use byte_pass_core::model::Entry;
use std::sync::Mutex;

/// 内存中的 Vault 状态
pub struct VaultState {
    pub vault_name: String,
    pub entries: Vec<Entry>,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub master_key: Option<Vec<u8>>,
    pub is_locked: bool,
}

impl VaultState {
    pub fn new() -> Self {
        Self {
            vault_name: String::new(),
            entries: Vec::new(),
            categories: Vec::new(),
            tags: Vec::new(),
            master_key: None,
            is_locked: true,
        }
    }

    /// 锁定 vault，清除敏感数据
    pub fn lock(&mut self) {
        // 安全擦除密钥
        if let Some(ref mut key) = self.master_key {
            key.fill(0);
        }
        self.vault_name.clear();
        self.entries.clear();
        self.categories.clear();
        self.tags.clear();
        self.master_key = None;
        self.is_locked = true;
    }
}

impl Default for VaultState {
    fn default() -> Self {
        Self::new()
    }
}

/// 应用状态
pub struct AppState {
    pub vault: Mutex<VaultState>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            vault: Mutex::new(VaultState::new()),
        }
    }

    /// 锁定 vault
    pub fn lock(&self) {
        if let Ok(mut vault) = self.vault.lock() {
            vault.lock();
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
