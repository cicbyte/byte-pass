//! 应用状态

use byte_pass_core::model::Entry;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Instant;
use zeroize::Zeroizing;

/// 内存中的 Vault 状态
pub struct VaultState {
    pub vault_name: String,
    pub entries: Vec<Entry>,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub master_key: Option<Zeroizing<Vec<u8>>>,
    pub is_locked: bool,
    pub last_activity: Instant,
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
            last_activity: Instant::now(),
        }
    }

    /// 更新最后活动时间
    pub fn record_activity(&mut self) {
        self.last_activity = Instant::now();
    }

    /// 检查是否应该自动锁定（基于配置的超时时间）
    pub fn should_auto_lock(&self, timeout_minutes: u32) -> bool {
        if timeout_minutes == 0 || self.is_locked {
            return false;
        }
        self.last_activity.elapsed().as_secs() > (timeout_minutes as u64 * 60)
    }

    /// 锁定 vault，清除敏感数据（Zeroizing 密钥 drop 时自动清零）
    pub fn lock(&mut self) {
        self.vault_name.clear();
        self.entries.clear();
        self.categories.clear();
        self.tags.clear();
        self.master_key = None; // drop 触发 Zeroizing 自动清零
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
    /// 启动时注册失败的全局快捷键（前端启动后拉取展示，取后清空）
    pub shortcut_warnings: Mutex<Vec<String>>,
    /// AppHandle 注入点（setup 时设置一次）：auto_save 等无 handle 上下文的
    /// 路径用它广播事件，避免给所有命令加 AppHandle 参数
    pub app_handle: std::sync::OnceLock<tauri::AppHandle>,
    /// 同步服务器（局域网，供移动端配对与同步）
    pub sync_server: std::sync::Mutex<Option<SyncServerHandle>>,
}

/// 同步服务器句柄（控制启停）
pub struct SyncServerHandle {
    pub port: u16,
    pub shutdown: Arc<std::sync::atomic::AtomicBool>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            vault: Mutex::new(VaultState::new()),
            shortcut_warnings: Mutex::new(Vec::new()),
            app_handle: std::sync::OnceLock::new(),
            sync_server: std::sync::Mutex::new(None),
        }
    }

    /// setup 时注入 AppHandle（幂等）
    pub fn set_app_handle(&self, app: tauri::AppHandle) {
        let _ = self.app_handle.set(app);
    }

    /// 记录一条快捷键注册警告
    pub fn push_shortcut_warning(&self, msg: String) {
        if let Ok(mut warnings) = self.shortcut_warnings.lock() {
            warnings.push(msg);
        }
    }

    /// 取走全部快捷键警告（取后清空）
    pub fn take_shortcut_warnings(&self) -> Vec<String> {
        self.shortcut_warnings
            .lock()
            .map(|mut w| std::mem::take(&mut *w))
            .unwrap_or_default()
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
