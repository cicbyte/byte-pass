//! 应用状态

use byte_pass_core::model::Entry;
use std::sync::Mutex;

/// 内存中的 Vault 状态
pub struct VaultState {
    pub entries: Vec<Entry>,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub is_locked: bool,
}

impl VaultState {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            categories: Vec::new(),
            tags: Vec::new(),
            is_locked: true,
        }
    }

    /// 锁定 vault，清除敏感数据
    pub fn lock(&mut self) {
        self.entries.clear();
        self.categories.clear();
        self.tags.clear();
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
