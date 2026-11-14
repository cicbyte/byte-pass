//! 应用状态

use byte_pass_core::model::{CommonField, Entry};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

/// 内存中的 Vault 状态
pub struct VaultState {
    pub vault_name: String,
    pub entries: Vec<Entry>,
    pub categories: Vec<String>,
    pub tags: Vec<String>,
    pub common_fields: Vec<CommonField>,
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
            common_fields: Vec::new(),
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
        self.common_fields.clear();
        self.master_key = None; // drop 触发 Zeroizing 自动清零
        self.is_locked = true;
    }
}

impl Default for VaultState {
    fn default() -> Self {
        Self::new()
    }
}

/// 同步服务器句柄（控制启停）
pub struct SyncServerHandle {
    pub port: u16,
    pub shutdown: Arc<std::sync::atomic::AtomicBool>,
    pub server: Arc<crate::sync_server::SyncServer>,
}

/// 应用状态
pub struct AppState {
    pub vault: Mutex<VaultState>,
    /// 启动时注册失败的全局快捷键（界面启动后拉取展示，取后清空）
    pub shortcut_warnings: Mutex<Vec<String>>,
    /// 同步服务器（局域网，供移动端配对与同步）
    pub sync_server: Mutex<Option<SyncServerHandle>>,
    /// 保险库数据被同步推送替换后回调（通知界面刷新），setup 时注入
    pub on_vault_replaced: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    /// 保险库被锁定后回调（界面切回解锁页），setup 时注入
    pub on_locked: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    /// 数据变更脏标记（快速添加 / 同步推送等跨源写入后置脏，界面轮询刷新）
    pub data_dirty: AtomicBool,
    /// 最近一次保存失败信息（界面横幅展示，点掉为止）
    pub save_error: Mutex<Option<String>>,
    /// 锁定时递增：快速窗口轮询它统一隐藏 / 清空，避免漏掉系统锁屏等路径
    pub lock_epoch: AtomicU64,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            vault: Mutex::new(VaultState::new()),
            shortcut_warnings: Mutex::new(Vec::new()),
            sync_server: Mutex::new(None),
            on_vault_replaced: Mutex::new(None),
            on_locked: Mutex::new(None),
            data_dirty: AtomicBool::new(false),
            save_error: Mutex::new(None),
            lock_epoch: AtomicU64::new(0),
        }
    }

    /// 注入「保险库被替换」回调（幂等覆盖）
    pub fn set_on_vault_replaced(&self, f: Arc<dyn Fn() + Send + Sync>) {
        *self.on_vault_replaced.lock().unwrap() = Some(f);
    }

    /// 注入「保险库被锁定」回调（幂等覆盖）
    pub fn set_on_locked(&self, f: Arc<dyn Fn() + Send + Sync>) {
        *self.on_locked.lock().unwrap() = Some(f);
    }

    /// 保险库被替换 / 数据变更后调用：置脏 + 回调
    pub fn notify_vault_replaced(&self) {
        self.data_dirty.store(true, Ordering::SeqCst);
        if let Some(f) = self.on_vault_replaced.lock().unwrap().as_ref() {
            f();
        }
    }

    /// 取走脏标记（界面轮询到即刷新）
    pub fn take_dirty(&self) -> bool {
        self.data_dirty.swap(false, Ordering::SeqCst)
    }

    /// 读取保存失败信息（横幅用）
    pub fn save_error(&self) -> Option<String> {
        self.save_error.lock().unwrap().clone()
    }

    /// 点掉保存失败横幅
    pub fn clear_save_error(&self) {
        *self.save_error.lock().unwrap() = None;
    }

    /// 保险库被锁定后调用回调
    pub fn notify_locked(&self) {
        if let Some(f) = self.on_locked.lock().unwrap().as_ref() {
            f();
        }
    }

    /// 记录一条快捷键注册警告
    pub fn push_shortcut_warning(&self, msg: String) {
        if let Ok(mut warnings) = self.shortcut_warnings.lock() {
            warnings.push(msg);
        }
    }

    /// 记录一次应用内用户活动（键鼠操作本应用任意窗口）。
    /// 200ms 节流避免高频 MouseMove 反复抢锁；已锁定时不记。
    pub fn record_activity(&self) {
        if let Ok(mut v) = self.vault.lock() {
            if !v.is_locked && v.last_activity.elapsed() >= Duration::from_millis(200) {
                v.record_activity();
            }
        }
    }

    /// 当前保险库是否已超过应用内闲置时限（minutes = 0 表示禁用自动锁定）
    pub fn should_auto_lock(&self, minutes: u32) -> bool {
        self.vault
            .lock()
            .map(|v| v.should_auto_lock(minutes))
            .unwrap_or(false)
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
        let was_locked = self.vault.lock().map(|v| v.is_locked).unwrap_or(true);
        if let Ok(mut vault) = self.vault.lock() {
            vault.lock();
            if !was_locked {
                self.lock_epoch.fetch_add(1, Ordering::SeqCst);
            }
        }
    }

    /// 当前锁定代际：变化说明刚发生了一次锁定
    pub fn lock_epoch(&self) -> u64 {
        self.lock_epoch.load(Ordering::SeqCst)
    }

    /// 把内存中的条目数据写回加密文件（每次变更后调用，对齐 Tauri 版自动保存）
    pub fn save_now(&self) -> Result<(), String> {
        let result = self.save_now_inner();
        // 成功清错误、失败记横幅（对齐 Tauri 版 save:status）
        *self.save_error.lock().unwrap() = result.as_ref().err().cloned();
        result
    }

    fn save_now_inner(&self) -> Result<(), String> {
        let v = self.vault.lock().unwrap();
        if v.is_locked {
            return Err("保险库已锁定".into());
        }
        let name = v.vault_name.clone();
        let key = v.master_key.clone().ok_or("主密钥不可用")?;
        let data = byte_pass_core::model::VaultData {
            entries: v.entries.clone(),
            categories: v.categories.clone(),
            tags: v.tags.clone(),
            common_fields: v.common_fields.clone(),
        };
        drop(v);
        byte_pass_core::vault::save_vault(&name, &data, &key).map_err(|e| e.to_string())
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_clears_sensitive_data() {
        let mut v = VaultState::new();
        v.vault_name = "personal".into();
        v.entries.push(byte_pass_core::model::Entry {
            id: "1".into(),
            title: "t".into(),
            username: String::new(),
            password: "p".into(),
            url: String::new(),
            note: String::new(),
            totp_secret: String::new(),
            category: String::new(),
            tags: vec![],
            favorite: false,
            archived: false,
            deleted: false,
            deleted_at: None,
            created_at: 0,
            updated_at: 0,
        });
        v.master_key = Some(zeroize::Zeroizing::new(vec![1u8; 32]));
        v.common_fields.push(CommonField {
            id: "c1".into(),
            kind: "email".into(),
            label: "个人".into(),
            value: "me@example.com".into(),
            deleted: false,
            created_at: 0,
            updated_at: 0,
        });
        v.is_locked = false;
        v.lock();
        assert!(v.is_locked);
        assert!(v.entries.is_empty());
        assert!(v.master_key.is_none());
        assert!(v.vault_name.is_empty());
        assert!(v.common_fields.is_empty(), "锁定时常用资料（含手机/邮箱）也必须清出内存");
    }

    #[test]
    fn auto_lock_only_when_enabled_and_idle() {
        let v = VaultState::new(); // is_locked = true
        assert!(!v.should_auto_lock(5), "已锁定时不再判定");
    }

    #[test]
    fn lock_epoch_bumps_once_per_lock() {
        let state = AppState::new();
        state.vault.lock().unwrap().is_locked = false;
        state.lock();
        assert_eq!(state.lock_epoch(), 1);
        state.lock(); // 已锁定再锁不重复计数
        assert_eq!(state.lock_epoch(), 1);
    }

    #[test]
    fn auto_lock_tracks_app_activity_not_other_apps() {
        let state = AppState::new();
        {
            let mut v = state.vault.lock().unwrap();
            v.is_locked = false;
            v.last_activity = Instant::now() - Duration::from_secs(61);
        }
        assert!(state.should_auto_lock(1), "应用内闲置超过 1 分钟应触发自动锁定");
        assert!(!state.should_auto_lock(0), "0 分钟 = 禁用自动锁定");
        assert!(!state.should_auto_lock(2), "未超过时限不锁");

        // 本应用内任意操作把闲置计时清零（使用其他程序不会刷新这里）
        state.record_activity();
        assert!(!state.should_auto_lock(1));

        state.lock();
        assert!(!state.should_auto_lock(1), "已锁定状态不再触发");
        state.record_activity();
        assert!(state.vault.lock().unwrap().is_locked, "锁定时活动记录不会解锁");
    }
}
