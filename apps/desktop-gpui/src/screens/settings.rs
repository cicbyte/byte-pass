//! settings —— 设置页：左侧 196px 标签菜单 + 右侧可滚动内容区。
//!
//! 分区：保险库 / 数据 / 偏好 / 快捷键 / 同步 / 外观 / 关于。

use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use byte_pass_core::commands;
use byte_pass_core::commands::export::ExportFormat;
use byte_pass_core::model::Config;
use byte_pass_core::vault;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::clipboard;
use crate::events::AppEvent;
use crate::prefs::Prefs;
use crate::screens::settings_common::*;
use crate::state::{AppState, SyncServerHandle};
use crate::style::*;
use crate::widgets::form::*;
use crate::widgets::*;

/// Keystroke → 注册用组合键串（如 Ctrl+Alt+Space）；裸键 / 不支持的键返回 None
fn format_combo(ks: &gpui_kit::Keystroke) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if ks.modifiers.control {
        parts.push("Ctrl".into());
    }
    if ks.modifiers.alt {
        parts.push("Alt".into());
    }
    if ks.modifiers.shift {
        parts.push("Shift".into());
    }
    if ks.modifiers.platform {
        parts.push("Win".into());
    }
    if parts.is_empty() {
        return None; // 全局快捷键必须带修饰键
    }
    let k = ks.key.as_str();
    let key: String = match k {
        "space" => "Space".into(),
        "enter" => "Enter".into(),
        "escape" => "Esc".into(),
        "tab" => "Tab".into(),
        "up" => "Up".into(),
        "down" => "Down".into(),
        "left" => "Left".into(),
        "right" => "Right".into(),
        "backspace" => "Backspace".into(),
        "delete" => "Delete".into(),
        "home" => "Home".into(),
        "end" => "End".into(),
        "pageup" => "PageUp".into(),
        "pagedown" => "PageDown".into(),
        _ if k.len() > 1 && k.starts_with('f') && k[1..].parse::<u32>().is_ok_and(|n| (1..=24).contains(&n)) => {
            format!("F{}", &k[1..])
        }
        _ if k.len() == 1 && k.chars().next().is_some_and(|c| c.is_ascii_alphanumeric()) => k.to_uppercase(),
        _ => return None,
    };
    parts.push(key);
    Some(parts.join("+"))
}

/// 导入预览行（对齐 Tauri 版 preview_import：status = Imported | Skipped(reason)）
pub struct ImportRow {
    pub input: byte_pass_core::model::EntryInput,
    /// None = 可导入；Some(reason) = 跳过原因
    pub reason: Option<String>,
}

pub enum SettingsEvent {
    /// 主题 / 壁纸 / 动画变了：外壳落盘并重刷
    Retheme,
    /// 同步网卡选择变了：外壳把 prefs 落盘
    SyncNic,
    /// 「内置文档」开关变了：外壳落盘，并按开关启动 / 停止文档服务与内嵌浏览器、增减侧栏入口
    Docs(bool),
    /// 转发给外壳的通用事件
    App(AppEvent),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Vault,
    Storage,
    Preferences,
    Shortcuts,
    Sync,
    Appearance,
    About,
}

impl Tab {
    pub const ALL: [Tab; 7] = [
        Tab::Vault,
        Tab::Storage,
        Tab::Preferences,
        Tab::Shortcuts,
        Tab::Sync,
        Tab::Appearance,
        Tab::About,
    ];

    fn label(self) -> &'static str {
        match self {
            Tab::Vault => "保险库",
            Tab::Storage => "数据",
            Tab::Preferences => "偏好",
            Tab::Shortcuts => "快捷键",
            Tab::Sync => "同步",
            Tab::Appearance => "外观",
            Tab::About => "关于",
        }
    }

    fn desc(self) -> &'static str {
        match self {
            Tab::Vault => "管理当前保险库、快速解锁与主密码",
            Tab::Storage => "查看数据目录，备份、导出与导入条目",
            Tab::Preferences => "自动锁定、剪贴板清除、关闭窗口行为与内置文档",
            Tab::Shortcuts => "录制并注册全局快捷键",
            Tab::Sync => "局域网同步服务与移动端配对",
            Tab::Appearance => "主题配色、壁纸与动画偏好",
            Tab::About => "版本信息与开源许可",
        }
    }

    fn icon(self) -> IconName {
        match self {
            Tab::Vault => IconName::Lock,
            Tab::Storage => IconName::HardDrive,
            Tab::Preferences => IconName::SlidersHorizontal,
            Tab::Shortcuts => IconName::Keyboard,
            Tab::Sync => IconName::RefreshCw,
            Tab::Appearance => IconName::Palette,
            Tab::About => IconName::Info,
        }
    }
}

pub struct SettingsScreen {
    state: Arc<AppState>,
    prefs: Prefs,
    tab: Tab,
    hover: Option<usize>,
    /// 外观分区（主题 / 壁纸 / 动画，完整参考 desktop-gpui 实现）
    appearance: Option<Entity<crate::screens::settings_appearance::AppearanceSection>>,
    // 改密弹窗
    old_pw: Entity<InputState>,
    new_pw: Entity<InputState>,
    new_pw2: Entity<InputState>,
    /// 修改主密码弹窗是否打开
    pw_modal: bool,
    /// 改密弹窗内的错误（校验失败 / 当前密码错误），留在弹窗里显示
    pwd_error: Option<String>,
    // 导入：加密导出文件的密码（仅在弹窗里录入）
    import_password: Entity<InputState>,
    /// 密码弹窗：Some(待导入路径)。解析报「需要密码」时弹出，输完重试
    password_prompt: Option<String>,
    /// 密码弹窗内的错误（密码为空 / 密码错误），留在弹窗里显示
    password_error: Option<String>,
    // 偏好
    config: Config,
    // 同步
    sync_status: String,
    /// Windows Hello 可用性（启动时查一次）
    hello_ok: bool,
    /// 进行中的启用验证：(Hello 句柄, 待封存密钥)
    bio_prompt: Option<(crate::biometric::HelloPrompt, Vec<u8>)>,
    bio_task: Option<Task<()>>,
    /// 导入预览（None = 未在预览）
    import_preview: Option<Vec<ImportRow>>,
    /// 文件对话框任务（Task 丢弃即取消）
    io_task: Option<Task<()>>,
    /// 快捷键录制中（Some(行号)）；edits 为四条快捷键的编辑值
    recording: Option<usize>,
    edits: [String; 4],
    /// 偏好的两个下拉（自动锁定 / 剪贴板清除）
    lock_select: Entity<SingleSelect>,
    clip_select: Entity<SingleSelect>,
    /// 同步网卡选择
    nic_select: Entity<SingleSelect>,
    subs: Vec<Subscription>,
}

impl EventEmitter<SettingsEvent> for SettingsScreen {}

impl SettingsScreen {
    pub fn new(state: Arc<AppState>, prefs: Prefs, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let config = vault::load_config();
        let (sc0, sc1, sc2, sc3) = (
            config.shortcuts.quick_search.clone(),
            config.shortcuts.quick_add.clone(),
            config.shortcuts.lock.clone(),
            config.shortcuts.toggle_window.clone(),
        );
        let old_pw = cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("当前主密码"));
        let new_pw = cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("新主密码（至少 8 位，含大小写、数字、符号）"));
        let new_pw2 = cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("再次输入新主密码"));
        let import_password = cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("导出密码"));
        let mut subs = Vec::new();
        // 新密码 / 确认输入时实时刷新强度条与要求清单
        subs.push(cx.subscribe_in(&new_pw, window, |_this, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&new_pw2, window, |_this, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        }));
        // 改密弹窗里回车提交
        for input in [&old_pw, &new_pw, &new_pw2] {
            subs.push(cx.subscribe_in(input, window, |this, _, ev: &InputEvent, window, cx| {
                if matches!(ev, InputEvent::PressEnter { .. }) && this.pw_modal {
                    this.change_password(window, cx);
                }
            }));
        }
        // 密码弹窗里回车提交
        subs.push(cx.subscribe_in(&import_password, window, |this, _, ev: &InputEvent, window, cx| {
            if matches!(ev, InputEvent::PressEnter { .. }) {
                if let Some(path) = this.password_prompt.clone() {
                    this.do_import(&path, window, cx);
                }
            }
        }));
        // 偏好下拉：选中即写配置
        let lock_select = cx.new(|_| SingleSelect::new("自动锁定时间"));
        let clip_select = cx.new(|_| SingleSelect::new("剪贴板清除时间"));
        lock_select.update(cx, |s, cx| {
            s.set_options(
                [0u32, 1, 5, 10, 15, 30, 60]
                    .into_iter()
                    .map(|m| {
                        (
                            m.to_string(),
                            if m == 0 { "禁用".to_string() } else { format!("{m} 分钟") },
                        )
                    })
                    .collect::<Vec<_>>(),
                cx,
            );
            s.set_selected(Some(config.auto_lock_minutes.to_string().as_str()), cx);
        });
        clip_select.update(cx, |s, cx| {
            s.set_options(
                [10u32, 20, 30, 60, 120]
                    .into_iter()
                    .map(|v| (v.to_string(), format!("{v} 秒")))
                    .collect::<Vec<_>>(),
                cx,
            );
            s.set_selected(Some(config.clipboard_clear_seconds.to_string().as_str()), cx);
        });
        subs.push(cx.subscribe_in(&lock_select, window, |this, _, _: &SelectEvent, window, cx| {
            let v = this.lock_select.read(cx).selected().and_then(|s| s.parse::<u32>().ok());
            if let Some(m) = v {
                this.config.auto_lock_minutes = m;
                this.save_config_now(window, cx);
                cx.notify();
            }
        }));
        subs.push(cx.subscribe_in(&clip_select, window, |this, _, _: &SelectEvent, window, cx| {
            let v = this.clip_select.read(cx).selected().and_then(|s| s.parse::<u32>().ok());
            if let Some(s) = v {
                this.config.clipboard_clear_seconds = s;
                this.save_config_now(window, cx);
                cx.notify();
            }
        }));
        // 同步网卡下拉：选中即写偏好并刷新配对地址
        let nic_select = cx.new(|_| SingleSelect::new("网络接口"));
        let nic_opts = crate::sync_server::list_lan_interfaces();
        nic_select.update(cx, |s, cx| {
            s.set_options(nic_opts.clone(), cx);
            if let Some(sel) = prefs.sync_nic.as_deref() {
                if nic_opts.iter().any(|(ip, _)| ip == sel) {
                    s.set_selected(Some(sel), cx);
                }
            }
        });
        subs.push(cx.subscribe_in(&nic_select, window, |this, _, _: &SelectEvent, _, cx| {
            let sel = this.nic_select.read(cx).selected().map(str::to_string);
            if this.prefs.sync_nic != sel {
                this.prefs.sync_nic = sel;
                this.refresh_sync_status();
                cx.emit(SettingsEvent::SyncNic);
                cx.notify();
            }
        }));
        let mut this = Self {
            state,
            prefs,
            tab: Tab::Vault,
            hover: None,
            appearance: None,
            old_pw,
            new_pw,
            new_pw2,
            pw_modal: false,
            pwd_error: None,
            import_password,
            password_prompt: None,
            password_error: None,
            config,
            sync_status: String::new(),
            hello_ok: crate::biometric::hello_available(),
            bio_prompt: None,
            bio_task: None,
            import_preview: None,
            io_task: None,
            recording: None,
            edits: [sc0, sc1, sc2, sc3],
            lock_select: lock_select.clone(),
            clip_select: clip_select.clone(),
            nic_select: nic_select.clone(),
            subs,
        };
        this.refresh_sync_status();
        // 快捷键录制：record 期间截获组合键；Esc 取消
        cx.observe_keystrokes(|this, ev: &KeystrokeEvent, window, cx| {
            let Some(idx) = this.recording else { return };
            let key = ev.keystroke.key.as_str();
            if matches!(key, "shift" | "control" | "alt" | "meta" | "super" | "capslock") {
                return; // 纯修饰键，继续等
            }
            if key == "escape" {
                this.recording = None;
                cx.notify();
                return;
            }
            let labels = ["快速搜索", "快速添加", "锁定保险库", "显示 / 隐藏主窗口"];
            match format_combo(&ev.keystroke) {
                Some(combo) => {
                    if let Some((j, _)) = this
                        .edits
                        .iter()
                        .enumerate()
                        .find(|(j, v)| *j != idx && **v == combo)
                    {
                        toast(window, cx, Toast::Error, format!("「{combo}」与「{}」冲突", labels[j]));
                    } else {
                        this.edits[idx] = combo;
                    }
                    this.recording = None;
                }
                None => {
                    toast(window, cx, Toast::Error, "请使用带 Ctrl / Alt / Win 的组合键");
                    this.recording = None;
                }
            }
            cx.notify();
        })
        .detach();
        this
    }

    fn save_shortcuts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut cfg = vault::load_config();
        cfg.shortcuts.quick_search = self.edits[0].clone();
        cfg.shortcuts.quick_add = self.edits[1].clone();
        cfg.shortcuts.lock = self.edits[2].clone();
        cfg.shortcuts.toggle_window = self.edits[3].clone();
        if let Err(e) = vault::save_config(&cfg) {
            toast(window, cx, Toast::Error, e.to_string());
            return;
        }
        // 重新注册全局快捷键并收集失败警告
        if let Some(m) = crate::quick::get(cx) {
            m.update(cx, |m, _| m.reload_shortcuts());
        }
        let warnings = self.state.take_shortcut_warnings();
        if warnings.is_empty() {
            toast(window, cx, Toast::Success, "快捷键已保存并注册");
        } else {
            toast(
                window,
                cx,
                Toast::Error,
                format!("部分快捷键注册失败：{}", warnings.join("；")),
            );
        }
        cx.notify();
    }

    pub fn prefs(&self) -> &Prefs {
        &self.prefs
    }

    fn save_config_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(e) = vault::save_config(&self.config) {
            toast(window, cx, Toast::Error, e.to_string());
        } else {
            toast(window, cx, Toast::Success, "设置已保存");
        }
    }

    // ===== 保险库 =====

    /// 改密弹窗：打开并清空三项与弹窗错误
    fn open_change_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for input in [&self.old_pw, &self.new_pw, &self.new_pw2] {
            input.update(cx, |s, cx| s.set_value("", window, cx));
        }
        self.pwd_error = None;
        self.pw_modal = true;
        let fh = self.old_pw.focus_handle(cx);
        window.focus(&fh, cx);
        cx.notify();
    }

    /// 改密弹窗：关闭并清空输入
    fn close_change_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for input in [&self.old_pw, &self.new_pw, &self.new_pw2] {
            input.update(cx, |s, cx| s.set_value("", window, cx));
        }
        self.pwd_error = None;
        self.pw_modal = false;
        cx.notify();
    }

    /// 改密弹窗提交：失败把错误留在弹窗里（不清输入），成功关闭弹窗并清空
    fn change_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let old = self.old_pw.read(cx).value().to_string();
        let new = self.new_pw.read(cx).value().to_string();
        let new2 = self.new_pw2.read(cx).value().to_string();
        if old.is_empty() {
            self.pwd_error = Some("请输入当前主密码".into());
            cx.notify();
            return;
        }
        if new.chars().count() < 8 {
            self.pwd_error = Some("新主密码至少 8 位".into());
            cx.notify();
            return;
        }
        if new != new2 {
            self.pwd_error = Some("两次输入的新密码不一致".into());
            cx.notify();
            return;
        }
        if new == old {
            self.pwd_error = Some("新主密码不能与当前密码相同".into());
            cx.notify();
            return;
        }
        let name = self
            .state
            .vault
            .lock()
            .map(|v| v.vault_name.clone())
            .unwrap_or_default();
        if name.is_empty() {
            self.pwd_error = Some("未解锁保险库".into());
            cx.notify();
            return;
        }
        match vault::change_password(&name, &old, &new) {
            Ok(new_key) => {
                // 更新内存密钥；旧封存失效
                crate::biometric::remove_sealed(&name);
                {
                    let mut v = self.state.vault.lock().unwrap();
                    v.master_key = Some(new_key);
                }
                for input in [&self.old_pw, &self.new_pw, &self.new_pw2] {
                    input.update(cx, |s, cx| s.set_value("", window, cx));
                }
                self.pwd_error = None;
                self.pw_modal = false;
                toast(window, cx, Toast::Success, "主密码已修改，如启用过快速解锁需重新启用");
                cx.notify();
            }
            Err(e) => {
                self.pwd_error = Some(e.to_string());
                cx.notify();
            }
        }
    }

    fn toggle_biometric(&mut self, enable: bool, window: &mut Window, cx: &mut Context<Self>) {
        let name = self
            .state
            .vault
            .lock()
            .map(|v| v.vault_name.clone())
            .unwrap_or_default();
        if name.is_empty() {
            toast(window, cx, Toast::Error, "未解锁保险库");
            cx.notify();
            return;
        }
        if enable {
            let key = {
                let v = self.state.vault.lock().unwrap();
                v.master_key.as_ref().map(|k| k.to_vec())
            };
            let Some(key) = key else {
                toast(window, cx, Toast::Error, "解锁状态已失效");
                cx.notify();
                return;
            };
            // UI 线程发起 Hello（对话框依赖消息泵），轮询完成后 DPAPI 封存
            match crate::biometric::HelloPrompt::begin("启用快速解锁") {
                Ok(hp) => {
                    self.bio_prompt = Some((hp, key));
                    self.start_bio_poll(window, cx);
                }
                Err(e) => {
                    toast(window, cx, Toast::Error, e);
                    cx.notify();
                }
            }
        } else {
            crate::biometric::remove_sealed(&name);
            toast(window, cx, Toast::Success, "已关闭快速解锁");
        }
        cx.notify();
    }

    fn start_bio_poll(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wh = window.window_handle();
        self.bio_task = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_millis(150)).await;
            let done = this
                .update(cx, |this, cx| this.poll_bio(wh, cx))
                .unwrap_or(true);
            if done {
                break;
            }
        }));
    }

    fn poll_bio(&mut self, wh: gpui_kit::AnyWindowHandle, cx: &mut Context<Self>) -> bool {
        let Some((hp, _)) = self.bio_prompt.as_ref() else { return true };
        // 验证弹窗不带属主，默认被主窗口挡住——只前置本次新弹出的
        crate::win32::raise_new_credential_dialog(hp.known_pids.as_slice());
        let Some(result) = hp.poll() else { return false };
        let (name, key) = {
            let Some((_, key)) = self.bio_prompt.take() else { return true };
            let name = self
                .state
                .vault
                .lock()
                .map(|v| v.vault_name.clone())
                .unwrap_or_default();
            (name, key)
        };
        self.bio_task = None;
        match result {
            Ok(true) => match crate::biometric::seal(&name, &key) {
                Ok(()) => toast_on(wh, cx, Toast::Success, "已启用 Windows Hello 快速解锁"),
                Err(e) => toast_on(wh, cx, Toast::Error, e),
            },
            Ok(false) => toast_on(wh, cx, Toast::Error, "验证未通过"),
            Err(e) => toast_on(wh, cx, Toast::Error, e),
        }
        cx.notify();
        true
    }

    // ===== 数据 =====

    /// 导出文件名：byte-pass-export-YYYYMMDD.json|csv
    fn default_export_name(csv: bool) -> String {
        let date = chrono::Local::now().format("%Y%m%d").to_string();
        format!("byte-pass-export-{date}.{}", if csv { "csv" } else { "json" })
    }

    /// 起始目录：用户「文档」目录
    fn default_dir() -> std::path::PathBuf {
        if let Ok(home) = std::env::var("USERPROFILE") {
            let docs = std::path::PathBuf::from(&home).join("Documents");
            return if docs.is_dir() { docs } else { std::path::PathBuf::from(home) };
        }
        std::env::current_dir().unwrap_or_default()
    }

    /// 系统保存对话框导出（对齐 Tauri 版 save dialog）
    fn export_dialog(&mut self, csv: bool, window: &mut Window, cx: &mut Context<Self>) {
        let name = Self::default_export_name(csv);
        let rx = cx.prompt_for_new_path(&Self::default_dir(), Some(name.as_str()));
        let entries = {
            let v = self.state.vault.lock().unwrap();
            v.entries.clone()
        };
        let win = window.window_handle();
        self.io_task = Some(cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = rx.await else { return };
            let fmt = if csv { ExportFormat::Csv } else { ExportFormat::Json };
            let done = commands::export::export_entries(&entries, fmt, &path, None)
                .map(|n| format!("已导出 {n} 条到 {}", path.display()))
                .map_err(|e| e.to_string());
            let _ = win.update(cx, |_root, window, cx| {
                match done {
                    Ok(msg) => toast(window, cx, Toast::Success, msg),
                    Err(e) => toast(window, cx, Toast::Error, format!("导出失败：{e}")),
                }
                this.update(cx, |_, cx| cx.notify()).ok();
            });
        }));
    }

    /// 系统文件选择导入（选中即弹导入预览）
    fn import_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui_kit::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("选择要导入的文件".into()),
        });
        let win = window.window_handle();
        self.io_task = Some(cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let Some(file) = paths.into_iter().next() else { return };
            let _ = win.update(cx, |_root, window, cx| {
                this.update(cx, |this, cx| {
                    this.do_import(&file.to_string_lossy(), window, cx);
                })
                .ok();
            });
        }));
    }

    fn do_import(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        let from_prompt = self.password_prompt.is_some();
        let pw = self.import_password.read(cx).value().to_string();
        let pw = if pw.is_empty() { None } else { Some(pw) };
        match commands::export::parse_import_entries(std::path::Path::new(path), pw.as_deref()) {
            Ok(items) => {
                let v = self.state.vault.lock().unwrap();
                let mut seen = std::collections::HashSet::new();
                let rows: Vec<ImportRow> = items
                    .into_iter()
                    .map(|input| {
                        let key = format!("{}\u{0}{}", input.title.to_lowercase(), input.username.to_lowercase());
                        let reason = if input.title.trim().is_empty() {
                            Some("标题为空".to_string())
                        } else if !seen.insert(key.clone()) {
                            Some("文件内重复".to_string())
                        } else if v.entries.iter().any(|e| {
                            !e.deleted
                                && e.title.eq_ignore_ascii_case(&input.title)
                                && e.username.eq_ignore_ascii_case(&input.username)
                        }) {
                            Some("已存在同名同账号".to_string())
                        } else {
                            None
                        };
                        ImportRow { input, reason }
                    })
                    .collect();
                drop(v);
                self.password_prompt = None;
                self.password_error = None;
                self.import_password.update(cx, |s2, cx| s2.set_value("", window, cx));
                if rows.is_empty() {
                    toast(window, cx, Toast::Info, "文件里没有可导入的条目");
                } else {
                    self.import_preview = Some(rows);
                }
            }
            Err(e) => {
                let msg = e.to_string();
                if msg.contains(byte_pass_core::commands::export::ERR_NEED_PASSWORD) {
                    // 加密导出：弹密码框；已弹过说明刚输入的密码不对
                    if !from_prompt {
                        self.password_prompt = Some(path.to_string());
                        self.password_error = None;
                        let fh = self.import_password.focus_handle(cx);
                        window.focus(&fh, cx);
                    } else if self.import_password.read(cx).value().is_empty() {
                        self.password_error = Some("请输入导出密码".into());
                    } else {
                        self.password_error = Some("密码错误，请重试".into());
                    }
                } else if from_prompt {
                    self.password_error = Some(msg);
                } else {
                    toast(window, cx, Toast::Error, msg);
                }
            }
        }
        cx.notify();
    }

    /// 确认导入（只导未跳过的）；成功后清空导入密码
    fn commit_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(rows) = self.import_preview.take() else { return };
        let mut v = self.state.vault.lock().unwrap();
        let mut n = 0;
        for row in rows.into_iter().filter(|r| r.reason.is_none()) {
            if commands::add_entry(&mut v.entries, row.input).is_ok() {
                n += 1;
            }
        }
        drop(v);
        let _ = self.state.save_now();
        self.import_password.update(cx, |s2, cx| s2.set_value("", window, cx));
        toast(window, cx, Toast::Success, format!("已导入 {n} 条"));
        cx.emit(SettingsEvent::App(AppEvent::DataChanged));
        cx.notify();
    }

    /// 修改主密码弹窗（收口入口，避免把三行密码框常驻在设置页）
    fn change_password_view(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.pw_modal {
            return None;
        }
        let pw = self.new_pw.read(cx).value().to_string();
        let pw2 = self.new_pw2.read(cx).value().to_string();
        let old = self.old_pw.read(cx).value().to_string();
        let can_submit = !old.is_empty()
            && byte_pass_core::crypto::meets_password_policy(&pw)
            && pw == pw2
            && pw != old;

        let body = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(38.))
                            .rounded(px(RAD_MD))
                            .bg(p.primary_bg)
                            .child(icon(IconName::KeyRound, 18.).text_color(p.primary)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .gap_1()
                            .child(
                                text("修改主密码")
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_primary),
                            )
                            .child(
                                text("当前主密码用于验证身份；修改后需用新密码解锁，快速解锁需重新启用。")
                                    .text_size(px(12.))
                                    .line_height(relative(1.55))
                                    .text_color(p.text_secondary),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(field_label(p, "当前密码"))
                    .child(cx.new(|cx| TextInput::new(self.old_pw.clone(), window, cx).mask_toggle())),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(field_label(p, "新密码"))
                    .child(cx.new(|cx| TextInput::new(self.new_pw.clone(), window, cx).mask_toggle()))
                    .child(strength_bar(p, &pw))
                    .child(password_rules(p, &pw)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(field_label(p, "确认新密码"))
                    .child(cx.new(|cx| TextInput::new(self.new_pw2.clone(), window, cx).mask_toggle())),
            )
            .child(hint_text(
                p,
                "至少 8 位，含大小写字母、数字和符号；忘记主密码将无法恢复数据。",
            ))
            .when_some(self.pwd_error.clone(), |d, e| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(RAD_SM))
                        .bg(p.danger_bg)
                        .child(icon(IconName::CircleAlert, 13.).text_color(p.danger))
                        .child(text(e).text_size(px(12.)).text_color(p.danger)),
                )
            })
            .child(
                div()
                    .flex()
                    .justify_end()
                    .items_center()
                    .gap_2()
                    .pt_2()
                    .child(
                        Button::new("cpw-cancel", "取消").on_click(cb0(cx, |this, window, cx| {
                            this.close_change_password(window, cx);
                        })),
                    )
                    .child(
                        Button::new("cpw-ok", "修改主密码")
                            .primary()
                            .enabled(can_submit)
                            .on_click(cb0(cx, |this, window, cx| this.change_password(window, cx))),
                    ),
            );
        let card = shell_panel(p, false, p.bg_surface).w(px(440.)).p(px(24.)).child(body);
        Some(
            div()
                .id("cpw-overlay")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(hsla(0., 0., 0., 0.45))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                    this.close_change_password(window, cx);
                }))
                .child(
                    div()
                        .id("cpw-modal-card")
                        .child(card)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                )
                .into_any_element(),
        )
    }

    /// 加密导出文件的密码弹窗（需要时才弹）
    fn password_prompt_view(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let path = self.password_prompt.as_ref()?;
        let file_name = std::path::Path::new(path)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| path.clone());
        let body = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(38.))
                            .rounded(px(RAD_MD))
                            .bg(p.primary_bg)
                            .child(icon(IconName::FileLock, 18.).text_color(p.primary)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .gap_1()
                            .child(
                                text("加密导出文件")
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_primary),
                            )
                            .child(
                                text(file_name)
                                    .text_size(px(12.))
                                    .font_family(MONO)
                                    .text_color(p.text_tertiary)
                                    .overflow_hidden()
                                    .truncate(),
                            ),
                    ),
            )
            .child(
                text("该文件为加密导出，请输入导出时设置的密码继续。")
                    .text_size(px(12.))
                    .line_height(relative(1.6))
                    .text_color(p.text_secondary),
            )
            .child(field_label(p, "导出密码"))
            .child(cx.new(|cx| TextInput::new(self.import_password.clone(), window, cx).mask_toggle()))
            .when_some(self.password_error.clone(), |d, e| {
                d.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(RAD_SM))
                        .bg(p.danger_bg)
                        .child(icon(IconName::CircleAlert, 13.).text_color(p.danger))
                        .child(text(e).text_size(px(12.)).text_color(p.danger)),
                )
            })
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .pt_2()
                    .child(Button::new("pw-cancel", "取消").on_click(cb0(cx, |this, window, cx| {
                        this.password_prompt = None;
                        this.password_error = None;
                        this.import_password.update(cx, |s, cx| s.set_value("", window, cx));
                        cx.notify();
                    })))
                    .child(Button::new("pw-ok", "解密并预览").primary().on_click(cb0(cx, |this, window, cx| {
                        let path = this.password_prompt.clone().unwrap_or_default();
                        this.do_import(&path, window, cx);
                    }))),
            );
        let card = shell_panel(p, false, p.bg_surface).w(px(440.)).p(px(24.)).child(body);
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(hsla(0., 0., 0., 0.45))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.password_prompt = None;
                    this.password_error = None;
                    cx.notify();
                }))
                .child(
                    div()
                        .id("pw-modal-card")
                        .child(card)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                )
                .into_any_element(),
        )
    }

    /// 导入预览弹窗
    fn import_preview_view(&mut self, p: &Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        let rows = self.import_preview.as_ref()?;
        let importable = rows.iter().filter(|r| r.reason.is_none()).count();
        let skipped = rows.len() - importable;
        let summary = if skipped == 0 {
            format!("共 {} 条，全部可导入", rows.len())
        } else {
            format!("共 {} 条，可导入 {importable} 条，跳过 {skipped} 条", rows.len())
        };
        let mut list = div().id("import-rows").flex().flex_col().gap_1().max_h(px(340.)).overflow_y_scroll();
        for r in rows.iter() {
            let skipped = r.reason.is_some();
            let (label, color) = match &r.reason {
                None => ("导入".to_string(), p.success),
                Some(why) => (format!("跳过 · {why}"), p.text_tertiary),
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px(px(10.))
                    .py(px(7.))
                    .rounded(px(RAD_SM))
                    .bg(p.bg_input)
                    .when(skipped, |d| d.opacity(0.72))
                    .child(
                        icon(
                            if skipped { IconName::CircleX } else { IconName::CircleCheck },
                            14.,
                        )
                        .text_color(color),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .flex_1()
                            .child(
                                ellipsis(r.input.title.clone())
                                    .text_size(px(13.))
                                    .text_color(p.text_primary),
                            )
                            .when(!r.input.username.is_empty(), |d| {
                                d.child(
                                    ellipsis(r.input.username.clone())
                                        .text_size(px(11.))
                                        .text_color(p.text_secondary),
                                )
                            }),
                    )
                    .child(text(label).flex_none().text_size(px(11.)).text_color(color)),
            );
        }
        let body = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        text("导入预览")
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary),
                    )
                    .child(
                        text(summary)
                            .ml_auto()
                            .text_size(px(12.))
                            .text_color(p.text_secondary),
                    ),
            )
            .child(list)
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .pt_2()
                    .child(Button::new("imp-cancel", "取消").on_click(cb0(cx, |this, _w, cx| {
                        this.import_preview = None;
                        cx.notify();
                    })))
                    .child(
                        Button::new("imp-ok", format!("导入 {importable} 条"))
                            .primary()
                            .enabled(importable > 0)
                            .on_click(cb0(cx, |this, window, cx| this.commit_import(window, cx))),
                    ),
            );
        let card = shell_panel(p, false, p.bg_surface).w(px(600.)).p(px(24.)).child(body);
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(hsla(0., 0., 0., 0.45))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.import_preview = None;
                    cx.notify();
                }))
                .child(
                    div()
                        .id("import-modal-card")
                        .child(card)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                )
                .into_any_element(),
        )
    }

    // ===== 同步 =====

    fn refresh_sync_status(&mut self) {
        let handle = self.state.sync_server.lock().unwrap();
        self.sync_status = match handle.as_ref() {
            Some(h) => {
                let ip = crate::sync_server::resolve_host_ip(self.prefs.sync_nic.as_deref());
                let name = self
                    .state
                    .vault
                    .lock()
                    .map(|v| v.vault_name.clone())
                    .unwrap_or_default();
                format!("运行中 · {ip}:{} · {name}", h.port)
            }
            None => "未启动".into(),
        };
    }

    fn toggle_sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wh = window.window_handle();
        let mut handle = self.state.sync_server.lock().unwrap();
        let mut started = false;
        if handle.is_some() {
            if let Some(h) = handle.take() {
                h.shutdown.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            toast(window, cx, Toast::Info, "同步服务已停止");
        } else {
            let port = 8765u16;
            // 稳定名称：优先机器名（同一台桌面端跨重启 / 换 IP 不变），退回保险库名
            let sync_name = std::env::var("COMPUTERNAME")
                .ok()
                .filter(|n| !n.is_empty())
                .or_else(|| {
                    self.state
                        .vault
                        .lock()
                        .ok()
                        .map(|v| v.vault_name.clone())
                        .filter(|n| !n.is_empty())
                })
                .unwrap_or_else(|| "byte-pass".into());
            let server = Arc::new(crate::sync_server::SyncServer::new_with_name(sync_name));
            let shutdown = Arc::new(AtomicBool::new(false));
            let app_state = self.state.clone();
            let server2 = server.clone();
            let shutdown2 = shutdown.clone();
            match crate::sync_server::start_sync_server_with_shutdown(
                server2, app_state, port, shutdown2,
            ) {
                Ok(()) => {
                    // 配对 QR 数据存到 sync server
                    *handle = Some(SyncServerHandle {
                        port,
                        shutdown,
                        server,
                    });
                    started = true;
                    toast(window, cx, Toast::Success, format!("同步服务已启动（端口 {port}）"));
                }
                Err(e) => {
                    toast(window, cx, Toast::Error, format!("同步服务启动失败：{e}"));
                }
            }
        }
        drop(handle);
        // 放行 Windows 防火墙入站（固定规则名按端口幂等；非管理员会弹 UAC）
        if started {
            let port = 8765u16;
            self.io_task = Some(cx.spawn(async move |this, cx| {
                let res = cx
                    .background_executor()
                    .spawn(async move { crate::firewall::ensure_port_open(port) })
                    .await;
                match res {
                    Ok(()) => toast_on(
                        wh,
                        cx,
                        Toast::Success,
                        format!("同步服务已启动（端口 {port}，已放行防火墙）"),
                    ),
                    Err(e) => toast_on(
                        wh,
                        cx,
                        Toast::Error,
                        format!("防火墙放行失败：{e}（需管理员权限，手动放行 TCP {port}）"),
                    ),
                }
                this.update(cx, |_, cx| cx.notify()).ok();
            }));
        }
        self.refresh_sync_status();
        cx.notify();
    }

    fn pairing_data(&self) -> Option<(String, String)> {
        let handle = self.state.sync_server.lock().unwrap();
        let h = handle.as_ref()?;
        let ip = crate::sync_server::resolve_host_ip(self.prefs.sync_nic.as_deref());
        let qr = h.server.pairing_qr_data(&ip, h.port);
        let key = h
            .server
            .pairing_key
            .clone();
        use base64::Engine;
        let key_b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&key);
        Some((qr, key_b64))
    }

    /// 配对核对码：HMAC("pairing-code", 配对密钥) 派生 6 位数字（供目视核对，对齐 Tauri 版）
    fn pairing_code(&self) -> Option<String> {
        use hmac::{Hmac, Mac};
        use sha2::Sha256;
        let handle = self.state.sync_server.lock().ok()?;
        let h = handle.as_ref()?;
        let mut mac = Hmac::<Sha256>::new_from_slice(b"pairing-code").ok()?;
        mac.update(&h.server.pairing_key);
        let d = mac.finalize().into_bytes();
        Some(format!(
            "{:02}{:02}{:02}{:02}{:02}{:02}",
            d[0] % 10,
            d[1] % 10,
            d[2] % 10,
            d[3] % 10,
            d[4] % 10,
            d[5] % 10
        ))
    }

    /// 已配对设备（名称 + 时间）
    fn paired_rows(&self) -> Vec<(String, String)> {
        let Ok(handle) = self.state.sync_server.lock() else {
            return Vec::new();
        };
        let Some(h) = handle.as_ref() else {
            return Vec::new();
        };
        h.server
            .paired_devices
            .lock()
            .map(|v| {
                v.iter()
                    .map(|d| {
                        let when = chrono::DateTime::from_timestamp(d.paired_at, 0)
                            .map(|t| t.format("%Y-%m-%d %H:%M").to_string())
                            .unwrap_or_default();
                        (d.device_name.clone(), when)
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 二维码：把 qr_data 画成模块点阵
    pub(crate) fn qr_view(p: &Palette, data: &str) -> Div {
        let code = match qrcode::QrCode::new(data.as_bytes()) {
            Ok(c) => c,
            Err(_) => return div(),
        };
        let width = code.width();
        let colors = code.to_colors();
        let size = 2.5f32;
        let mut grid = div()
            .p_2()
            .rounded(px(RAD_MD))
            .bg(hsla(0., 0., 1., 1.))
            .border_1()
            .border_color(p.border_light);
        for y in 0..width {
            let mut row = div().flex();
            for x in 0..width {
                let dark = matches!(colors.get(y * width + x), Some(qrcode::Color::Dark));
                row = row.child(
                    div()
                        .w(px(size))
                        .h(px(size))
                        .bg(if dark {
                            hsla(0., 0., 0., 1.)
                        } else {
                            hsla(0., 0., 1., 1.)
                        }),
                );
            }
            grid = grid.child(row);
        }
        grid
    }

    // ===== 外观 =====

    // ===== 渲染 =====

    fn appearance_section(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<crate::screens::settings_appearance::AppearanceSection> {
        use crate::screens::settings_appearance::{AppearanceEvent, AppearanceSection, ThemeSelection};
        if let Some(s) = &self.appearance {
            return s.clone();
        }
        let ts = ThemeSelection {
            preset: self.prefs.theme_preset.clone(),
        };
        let s = cx.new(|cx| AppearanceSection::new(ts, window, cx));
        cx.subscribe(&s, |this, _view, ev: &AppearanceEvent, cx| match ev {
            AppearanceEvent::Theme(ts) => {
                this.prefs.theme_preset = ts.preset.clone();
                cx.emit(SettingsEvent::Retheme);
            }
            AppearanceEvent::Motion(m) => {
                this.prefs.motion = m.clone();
                crate::motion::set(m.clone(), cx);
                cx.emit(SettingsEvent::Retheme);
            }
        })
        .detach();
        self.appearance = Some(s.clone());
        s
    }

    fn render_tabs(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let mut menu = div().flex().flex_col().gap_1();
        for (i, tab) in Tab::ALL.iter().enumerate() {
            let active = self.tab == *tab;
            let hover = self.hover == Some(i);
            let bg = if active {
                p.primary_bg
            } else if hover {
                p.nav_hover()
            } else {
                hsla(0., 0., 0., 0.)
            };
            let fg = if active {
                p.primary
            } else if hover {
                p.text_primary
            } else {
                p.text_secondary
            };
            menu = menu.child(
                div()
                    .id(format!("tab-{i}"))
                    .flex()
                    .items_center()
                    .gap_3()
                    .h(px(38.))
                    .px(px(12.))
                    .rounded(px(RAD_MD))
                    .bg(bg)
                    .cursor_pointer()
                    .child(icon(tab.icon(), 16.).text_color(if active { p.primary } else if hover { p.text_primary } else { p.text_tertiary }))
                    .child(
                        text(tab.label())
                            .text_size(px(13.))
                            .font_weight(if active { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                            .text_color(fg),
                    )
                    .on_hover(cx.listener(move |this, hov: &bool, _, cx| {
                        let next = (*hov).then_some(i);
                        if this.hover != next {
                            this.hover = next;
                            cx.notify();
                        }
                    }))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        if this.tab != *tab {
                            this.tab = *tab;
                            cx.notify();
                        }
                    })),
            );
        }
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(196.))
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .px(px(12.))
                    .pt(px(6.))
                    .child(
                        text("设置")
                            .text_size(px(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary),
                    )
                    .child(
                        text(self.tab.label())
                            .text_size(px(12.))
                            .text_color(p.text_tertiary),
                    ),
            )
            .child(menu)
    }

    fn render_vault(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let name = self
            .state
            .vault
            .lock()
            .map(|v| v.vault_name.clone())
            .unwrap_or_default();
        let hello_ok = self.hello_ok;
        let hello_on = !name.is_empty() && crate::biometric::is_sealed(&name);

        // 当前保险库
        let info = div()
            .flex()
            .items_center()
            .gap_3()
            .px(px(14.))
            .py(px(12.))
            .rounded(px(RAD_MD))
            .border_1()
            .border_color(p.border_light)
            .bg(p.bg_input)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(34.))
                    .rounded(px(RAD_MD))
                    .bg(p.primary_bg)
                    .child(icon(IconName::Lock, 16.).text_color(p.primary)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .flex_1()
                    .child(
                        text(if name.is_empty() { "未解锁保险库".to_string() } else { name.clone() })
                            .text_size(px(14.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if name.is_empty() { p.text_tertiary } else { p.text_primary }),
                    )
                    .child(
                        text(if name.is_empty() { "解锁后可管理主密码与快速解锁" } else { "本地加密保险库" })
                            .mt(px(2.))
                            .text_size(px(12.))
                            .text_color(p.text_tertiary),
                    ),
            );

        // 快速解锁
        let bio_desc = if hello_ok {
            "启用后可用指纹 / 人脸 / PIN 快速解锁；凭据仅保存在当前 Windows 账户下。"
        } else {
            "当前设备未检测到可用的 Windows Hello（请先在系统设置中录入指纹、人脸或 PIN）。"
        };
        let bio = setting_row(
            p,
            "Windows Hello 快速解锁",
            Some(bio_desc.into()),
            switch(
                p,
                "bio-switch",
                hello_on,
                false,
                !hello_ok,
                cb0(cx, move |this, window, cx| {
                    this.toggle_biometric(!hello_on, window, cx);
                }),
            ),
        );

        // 修改主密码：入口收进弹窗
        let change_row = setting_row(
            p,
            "修改主密码",
            Some("需要同时包含大小写字母、数字和符号，至少 8 位；修改后需重新启用 Windows Hello 快速解锁。".into()),
            Button::new("open-change-pw", "修改主密码")
                .icon(IconName::KeyRound)
                .on_click(cb0(cx, |this, window, cx| this.open_change_password(window, cx))),
        );

        div()
            .flex()
            .flex_col()
            .w_full()
            .child(
                section(p, false)
                    .child(section_head(p, "当前保险库"))
                    .child(info),
            )
            .child(
                section(p, false)
                    .child(section_head(p, "快速解锁"))
                    .child(bio),
            )
            .child(
                section(p, true)
                    .child(section_head(p, "主密码"))
                    .child(change_row),
            )
    }

    fn render_storage(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let dir = vault::data_dir().to_string_lossy().to_string();
        let open_dir: Rc<dyn Fn(&mut Window, &mut App)> = Rc::new(|_w: &mut Window, _cx: &mut App| {
            crate::win32::open_path(&byte_pass_core::vault::data_dir().to_string_lossy());
        });
        let dir_row = div()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .h(px(36.))
                    .px(px(12.))
                    .rounded(px(RAD_MD))
                    .border_1()
                    .border_color(p.border_light)
                    .bg(p.bg_input)
                    .child(
                        ellipsis(dir)
                            .text_size(px(12.))
                            .font_family(MONO)
                            .text_color(p.text_secondary),
                    ),
            )
            .child(
                Button::new("open-data-dir", "打开目录")
                    .icon(IconName::FolderOpen)
                    .on_click(open_dir),
            );

        let export = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(warn_row(
                p,
                "JSON / CSV 导出文件包含明文密码，请妥善保管，不要随意外传或长期留在公共目录。",
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Button::new("do-export-json", "导出 JSON…")
                            .primary()
                            .icon(IconName::Download)
                            .on_click(cb0(cx, |this, window, cx| {
                                this.export_dialog(false, window, cx);
                            })),
                    )
                    .child(
                        Button::new("do-export-csv", "导出 CSV…")
                            .icon(IconName::FileText)
                            .on_click(cb0(cx, |this, window, cx| {
                                this.export_dialog(true, window, cx);
                            })),
                    ),
            )
            .child(hint_text(
                p,
                "选择保存位置后导出，完成后页面会提示导出的条目数与落点。",
            ));

        let import = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(hint_text(
                p,
                "支持 byte-pass 导出（JSON / CSV / 加密 JSON）、Chrome / Edge 浏览器导出的 CSV 与 Bitwarden 未加密 JSON。选择文件后先预览，确认无误再导入；加密导出会自动弹出密码框。",
            ))
            .child(
                div().flex().items_center().gap_2().child(
                    Button::new("pick-import", "选择文件并导入…")
                        .primary()
                        .icon(IconName::Upload)
                        .on_click(cb0(cx, |this, window, cx| {
                            this.import_dialog(window, cx);
                        })),
                ),
            );

        let security = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(tip_row(p, IconName::ShieldCheck, "密码加密保存在本机，打开需要主密码"))
            .child(tip_row(p, IconName::KeyRound, "主密码不落盘；忘记主密码将无法恢复数据"))
            .child(tip_row(p, IconName::HardDrive, "建议定期把数据目录备份到安全位置"));

        div()
            .flex()
            .flex_col()
            .w_full()
            .child(
                section(p, false)
                    .child(section_head(p, "数据目录"))
                    .child(dir_row)
                    .child(
                        hint_text(
                            p,
                            "所有保险库文件、配置与壁纸都保存在此目录；目录位置为兼容历史版本保持固定。",
                        )
                        .mt(px(8.)),
                    ),
            )
            .child(
                section(p, false)
                    .child(section_head(p, "导出条目"))
                    .child(export),
            )
            .child(
                section(p, false)
                    .child(section_head(p, "导入条目"))
                    .child(import),
            )
            .child(
                section(p, true)
                    .child(section_head(p, "安全说明"))
                    .child(security),
            )
    }

    fn render_preferences(&mut self, p: &Palette, _window: &mut Window, cx: &mut Context<Self>) -> Div {
        let lock_select = div()
            .w(px(150.))
            .child(single_select(&self.lock_select, "pref-lock"));
        let clip_select = div()
            .w(px(150.))
            .child(single_select(&self.clip_select, "pref-clip"));

        div()
            .flex()
            .flex_col()
            .w_full()
            .child(
                section(p, false).child(setting_row(
                    p,
                    "自动锁定",
                    Some("闲置超过该时间后自动锁定保险库；系统锁屏或睡眠时也会立即锁定。".into()),
                    lock_select,
                )),
            )
            .child(
                section(p, false)
                    .child(setting_row(
                        p,
                        "剪贴板自动清除",
                        Some("复制密码后，经过该时间自动清空剪贴板，避免被其他程序读取。".into()),
                        clip_select,
                    )),
            )
            .child(
                section(p, false).child(
                    setting_row(
                        p,
                        "关闭窗口时最小化到托盘",
                        Some("开启后点击关闭按钮只隐藏窗口，可从托盘菜单重新打开或退出；关闭后点关闭按钮直接退出应用。".into()),
                        switch(
                            p,
                            "tray-switch",
                            self.config.hide_to_tray,
                            false,
                            false,
                            cb0(cx, |this, window, cx| {
                                this.config.hide_to_tray = !this.config.hide_to_tray;
                                this.save_config_now(window, cx);
                                cx.notify();
                            }),
                        ),
                    ),
                ),
            )
            .child(
                section(p, true).child(setting_row(
                    p,
                    "内置文档",
                    Some(
                        "开启后侧栏显示「文档」入口，并启动本地文档服务与内置阅读器（需系统已安装 WebView2 运行时）；\
                         关闭后隐藏入口并停止文档服务与内嵌浏览器，可随时重新开启。"
                            .into(),
                    ),
                    switch(
                        p,
                        "docs-switch",
                        self.prefs.docs_enabled,
                        false,
                        false,
                        cb0(cx, |this, _window, cx| {
                            let next = !this.prefs.docs_enabled;
                            this.prefs.docs_enabled = next;
                            // 外壳负责落盘 + 启停文档服务 / 内嵌浏览器 + 侧栏入口
                            cx.emit(SettingsEvent::Docs(next));
                            cx.notify();
                        }),
                    ),
                )),
            )
    }

    fn render_shortcuts(&mut self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let icons = [
            (IconName::Search, "快速搜索", "呼出快速搜索窗口"),
            (IconName::Plus, "快速添加", "呼出快速添加窗口"),
            (IconName::Lock, "锁定保险库", "立即锁定当前保险库"),
            (IconName::AppWindow, "显示 / 隐藏主窗口", "切换主窗口的显示状态"),
        ];
        let mut rows = div().flex().flex_col().w_full();
        for (i, (ic, label, desc)) in icons.iter().enumerate() {
            let recording = self.recording == Some(i);
            let value = self.edits[i].clone();
            let conflict = !value.is_empty()
                && self
                    .edits
                    .iter()
                    .enumerate()
                    .any(|(j, v)| j != i && *v == value);
            let box_ = div()
                .id(format!("hk-{i}"))
                .flex()
                .items_center()
                .justify_center()
                .min_w(px(170.))
                .h(px(32.))
                .px(px(10.))
                .rounded(px(RAD_MD))
                .border_1()
                .border_color(if recording {
                    p.primary
                } else if conflict {
                    p.warning
                } else {
                    p.border_base
                })
                .bg(p.bg_input)
                .font_family(MONO)
                .text_size(px(12.))
                .text_color(if recording { p.primary } else { p.text_primary })
                .cursor_pointer()
                .hover(|s| s.border_color(p.primary_border))
                .child(text(if recording {
                    "按下快捷键…（Esc 取消）".to_string()
                } else if value.is_empty() {
                    "未设置".to_string()
                } else {
                    value.clone()
                }))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.recording = Some(i);
                    cx.notify();
                }));
            let control = div()
                .flex()
                .flex_col()
                .items_end()
                .gap_1()
                .child(box_)
                .when(conflict, |d| {
                    d.child(
                        text("与其他快捷键冲突")
                            .text_size(px(11.))
                            .text_color(p.warning),
                    )
                });
            rows = rows.child(
                row_sep(
                    p,
                    i == icons.len() - 1,
                    icon_setting_row(p, *ic, *label, *desc, control),
                ),
            );
        }

        div()
            .flex()
            .flex_col()
            .w_full()
            .child(
                section(p, false)
                    .child(section_head(p, "全局快捷键"))
                    .child(
                        hint_text(
                            p,
                            "点击右侧快捷键框后按下新的组合键，需带 Ctrl / Alt / Shift / Win；保存后立即重新注册。",
                        )
                        .mb(px(6.)),
                    )
                    .child(rows),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .pt(px(16.))
                    .child(
                        Button::new("reset-sc", "恢复默认")
                            .icon(IconName::RotateCcw)
                            .on_click(cb0(cx, |this, _w, cx| {
                                this.edits = [
                                    "Ctrl+Alt+Space".into(),
                                    "Ctrl+Alt+N".into(),
                                    "Ctrl+Alt+L".into(),
                                    "Ctrl+Alt+M".into(),
                                ];
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("save-sc", "保存并注册")
                            .primary()
                            .on_click(cb0(cx, |this, window, cx| this.save_shortcuts(window, cx))),
                    ),
            )
    }

    fn render_sync(&mut self, p: &Palette, _window: &mut Window, cx: &mut Context<Self>) -> Div {
        let running = self.state.sync_server.lock().map(|h| h.is_some()).unwrap_or(false);
        let (qr, key) = self.pairing_data().unwrap_or_default();

        let head = section(p, running)
            .child(
                setting_row(
                    p,
                    "局域网同步",
                    Some("同一局域网内的手机可配对同步，手机上需用主密码解锁。".into()),
                    switch(p, "sync-switch", running, false, false, cb0(cx, |this, window, cx| {
                        this.toggle_sync(window, cx);
                    })),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .mt(px(12.))
                        .child(
                            div()
                                .size(px(7.))
                                .rounded_full()
                                .bg(if running { p.success } else { p.text_disabled }),
                        )
                        .child(
                            text(self.sync_status.clone())
                                .flex_1()
                                .min_w_0()
                                .text_size(px(12.))
                                .text_color(if running { p.text_secondary } else { p.text_tertiary }),
                        ),
                ),
            )
            .when(!running, |d| {
                d.child(hint_text(p, "开启同步开关后，这里会显示配对二维码、配对串与核对码。").mt(px(8.)))
            })
            .child(
                div().mt(px(10.)).child(setting_row(
                    p,
                    "网络接口",
                    Some("选择移动端连接使用的本机网卡；配对二维码与配对串会使用该地址。".into()),
                    div().w(px(230.)).child(single_select(&self.nic_select, "sync-nic")),
                )),
            );

        let mut page = div().flex().flex_col().w_full().child(head);

        if running && !qr.is_empty() {
            let code = self.pairing_code().unwrap_or_default();
            let qr_card = div()
                .flex()
                .items_center()
                .gap_5()
                .p(px(16.))
                .rounded(px(RAD_LG))
                .border_1()
                .border_color(p.border_light)
                .bg(p.bg_input)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .flex_none()
                        .child(Self::qr_view(p, &qr))
                        .child(text("移动端扫码配对").text_size(px(11.)).text_color(p.text_tertiary)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(text("核对码").text_size(px(12.)).text_color(p.text_secondary))
                                .child(
                                    text(code)
                                        .text_size(px(30.))
                                        .font_family(MONO)
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(p.primary),
                                )
                                .child(
                                    hint_text(
                                        p,
                                        "移动端配对时显示的 6 位码应与此一致，不一致请取消配对。",
                                    ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(text("配对串").text_size(px(12.)).text_color(p.text_secondary))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .px(px(10.))
                                        .py(px(6.))
                                        .rounded(px(RAD_SM))
                                        .border_1()
                                        .border_color(p.border_light)
                                        .bg(p.bg_surface)
                                        .child(
                                            ellipsis(qr.clone())
                                                .font_family(MONO)
                                                .text_size(px(11.))
                                                .text_color(p.text_secondary),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    Button::new("copy-qr", "复制配对串")
                                        .small()
                                        .icon(IconName::Copy)
                                        .on_click(Rc::new({
                                            let qr = qr.clone();
                                            move |window: &mut Window, cx: &mut App| {
                                                clipboard::copy(&qr, 0);
                                                toast(window, cx, Toast::Success, "已复制配对串");
                                            }
                                        })),
                                )
                                .child(
                                    Button::new("copy-key", "仅复制密钥")
                                        .small()
                                        .icon(IconName::KeyRound)
                                        .on_click(Rc::new({
                                            let key = key.clone();
                                            move |window: &mut Window, cx: &mut App| {
                                                clipboard::copy(&key, 0);
                                                toast(window, cx, Toast::Success, "已复制密钥");
                                            }
                                        })),
                                ),
                        ),
                );
            page = page.child(
                section(p, false)
                    .child(section_head(p, "移动端配对"))
                    .child(qr_card),
            );

            let rows = self.paired_rows();
            let mut list = div().flex().flex_col().gap_1();
            if rows.is_empty() {
                list = list.child(
                    text("还没有已配对的设备")
                        .py(px(8.))
                        .text_size(px(12.))
                        .text_color(p.text_tertiary),
                );
            }
            for (i, (name, when)) in rows.iter().enumerate() {
                list = list.child(
                    div()
                        .id(format!("pair-dev-{i}"))
                        .flex()
                        .items_center()
                        .gap_3()
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(RAD_SM))
                        .bg(p.bg_input)
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .size(px(28.))
                                .rounded(px(RAD_MD))
                                .bg(p.bg_elevated)
                                .child(icon(IconName::Smartphone, 14.).text_color(p.text_secondary)),
                        )
                        .child(ellipsis(name.clone()).text_size(px(13.)).text_color(p.text_primary))
                        .child(text(when.clone()).flex_none().text_size(px(11.)).text_color(p.text_tertiary)),
                );
            }
            page = page.child(
                section(p, true)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .mb(px(10.))
                            .child(section_head(p, "已配对设备").mb(px(0.)))
                            .child(
                                Button::new("pair-refresh", "刷新")
                                    .small()
                                    .icon(IconName::RefreshCw)
                                    .on_click(cb0(cx, |this, _w, cx| {
                                        this.refresh_sync_status();
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(list),
            );
        }
        page
    }

    fn render_about(&self, p: &Palette) -> Div {
        let version = env!("CARGO_PKG_VERSION");
        let year = chrono::Local::now().format("%Y").to_string();
        let tech = |label: &'static str| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .px(px(10.))
                .py(px(3.))
                .rounded(px(RAD_SM))
                .border_1()
                .border_color(p.border_light)
                .bg(p.bg_input)
                .text_size(px(12.))
                .text_color(p.text_secondary)
                .child(label)
        };
        let link = |id: &'static str, ic: IconName, label: &'static str, url: &'static str| {
            div()
                .id(id)
                .flex()
                .flex_none()
                .items_center()
                .gap_2()
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.primary)
                .cursor_pointer()
                .hover(|s| s.opacity(0.75))
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    cx.stop_propagation();
                    crate::win32::open_url(url);
                })
                .child(icon(ic, 14.))
                .child(label)
        };

        div()
            .flex()
            .flex_col()
            .w_full()
            .child(
                section(p, false)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .justify_center()
                                    .size(px(56.))
                                    .rounded(px(RAD_LG))
                                    .border_1()
                                    .border_color(p.border_light)
                                    .bg(p.bg_input)
                                    .child(img(crate::assets::LOGO).size(px(40.)).object_fit(ObjectFit::Contain)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(
                                        text("byte-pass")
                                            .text_size(px(20.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(p.text_primary),
                                    )
                                    .child(
                                        text(format!("版本 v{version}"))
                                            .font_family(MONO)
                                            .text_size(px(12.))
                                            .text_color(p.text_tertiary),
                                    ),
                            ),
                    )
                    .child(
                        hint_text(p, "本机密码管理器，桌面端使用 Rust + GPUI 构建。")
                            .mt(px(14.)),
                    ),
            )
            .child(
                section(p, false)
                    .child(section_head(p, "技术栈"))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(tech("Rust"))
                            .child(tech("GPUI"))
                            .child(tech("WebView2")),
                    ),
            )
            .child(
                section(p, true)
                    .child(section_head(p, "开源与许可"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_5()
                            .child(link(
                                "about-gh",
                                IconName::Github,
                                "源代码",
                                "https://github.com/cicbyte/byte-pass",
                            ))
                            .child(link(
                                "about-license",
                                IconName::BadgeCheck,
                                "MIT License",
                                "https://github.com/cicbyte/byte-pass/blob/master/LICENSE",
                            )),
                    )
                    .child(
                        text(format!("© {year} cicbyte"))
                            .mt(px(12.))
                            .text_size(px(12.))
                            .text_color(p.text_tertiary),
                    ),
            )
    }

    fn render_content(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tab = self.tab;
        let body: AnyElement = match tab {
            Tab::Vault => self.render_vault(p, window, cx).into_any_element(),
            Tab::Storage => self.render_storage(p, window, cx).into_any_element(),
            Tab::Preferences => self.render_preferences(p, window, cx).into_any_element(),
            Tab::Shortcuts => self.render_shortcuts(p, cx).into_any_element(),
            Tab::Sync => self.render_sync(p, window, cx).into_any_element(),
            Tab::Appearance => {
                let s = self.appearance_section(window, cx);
                s.into_any_element()
            }
            Tab::About => self.render_about(p).into_any_element(),
        };
        let header = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                text(tab.label())
                    .text_size(px(18.))
                    .line_height(relative(1.4))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_primary),
            )
            .child(
                text(tab.desc())
                    .text_size(px(12.))
                    .text_color(p.text_tertiary),
            );
        let inner = div()
            .flex()
            .flex_col()
            .gap_5()
            .w_full()
            .max_w(px(920.))
            .px(px(32.))
            .py(px(24.))
            .child(header)
            .child(body);
        div()
            .id("settings-pane-wrap")
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("settings-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(inner),
            )
    }
}

impl Render for SettingsScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let preview = self.import_preview_view(&p, cx);
        let pw_modal = self.password_prompt_view(&p, window, cx);
        let change_modal = self.change_password_view(&p, window, cx);
        div()
            .id("settings-page")
            .size_full()
            .flex()
            .bg(p.bg_base)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(208.))
                    .h_full()
                    .p_3()
                    .border_r_1()
                    .border_color(p.border_light)
                    .child(self.render_tabs(&p, cx)),
            )
            .child(self.render_content(&p, window, cx))
            .children(preview)
            .children(pw_modal)
            .children(change_modal)
    }
}
