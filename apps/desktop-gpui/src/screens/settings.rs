//! settings —— 设置页：左侧 180px 标签菜单 + 右侧内容（对齐 views/settings/index.vue）。
//!
//! 分区：保险库 / 数据 / 偏好 / 快捷键 / 同步 / 外观 / 关于 / 开发。

use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use byte_pass_core::commands;
use byte_pass_core::commands::export::{self, ExportFormat};
use byte_pass_core::model::Config;
use byte_pass_core::vault;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::clipboard;
use crate::events::AppEvent;
use crate::prefs::Prefs;
use crate::state::{AppState, SyncServerHandle};
use crate::style::*;
use crate::theme;
use crate::theme_colors::ThemeColors;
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
    error: Option<String>,
    info: Option<String>,
    // 改密表单
    old_pw: Entity<InputState>,
    new_pw: Entity<InputState>,
    new_pw2: Entity<InputState>,
    // 导出 / 导入
    export_path: Entity<InputState>,
    import_path: Entity<InputState>,
    import_password: Entity<InputState>,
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
        let data_dir = vault::data_dir();
        let date = chrono::Local::now().format("%Y%m%d").to_string();
        let export_path = data_dir.join(format!("byte-pass-export-{date}.json"));
        let mut this = Self {
            state,
            prefs,
            tab: Tab::Vault,
            hover: None,
            appearance: None,
            error: None,
            info: None,
            old_pw: cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("当前主密码")),
            new_pw: cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("新主密码")),
            new_pw2: cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("确认新主密码")),
            export_path: cx.new(|cx| {
                let mut s = InputState::new(window, cx).placeholder("导出文件路径");
                s.set_value(export_path.to_string_lossy().to_string(), window, cx);
                s
            }),
            import_path: cx.new(|cx| InputState::new(window, cx).placeholder("导入文件路径")),
            import_password: cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("加密导出的密码（如有）")),
            config,
            sync_status: String::new(),
            hello_ok: crate::biometric::hello_available(),
            bio_prompt: None,
            bio_task: None,
            import_preview: None,
            io_task: None,
            recording: None,
            edits: [
                sc0, sc1, sc2, sc3,
            ],
        };
        this.refresh_sync_status();
        // 快捷键录制：record 期间截获组合键；Esc 取消
        cx.observe_keystrokes(|this, ev: &KeystrokeEvent, _window, cx| {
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
                        this.error = Some(format!("「{combo}」与「{}」冲突", labels[j]));
                    } else {
                        this.edits[idx] = combo;
                        this.error = None;
                        this.info = None;
                    }
                    this.recording = None;
                }
                None => {
                    this.error = Some("请使用带 Ctrl / Alt / Win 的组合键".into());
                    this.recording = None;
                }
            }
            cx.notify();
        })
        .detach();
        this
    }

    fn save_shortcuts(&mut self, cx: &mut Context<Self>) {
        let mut cfg = vault::load_config();
        cfg.shortcuts.quick_search = self.edits[0].clone();
        cfg.shortcuts.quick_add = self.edits[1].clone();
        cfg.shortcuts.lock = self.edits[2].clone();
        cfg.shortcuts.toggle_window = self.edits[3].clone();
        if let Err(e) = vault::save_config(&cfg) {
            self.error = Some(e.to_string());
            cx.notify();
            return;
        }
        // 重新注册全局快捷键并收集失败警告
        if let Some(m) = crate::quick::get(cx) {
            m.update(cx, |m, _| m.reload_shortcuts());
        }
        let warnings = self.state.take_shortcut_warnings();
        if warnings.is_empty() {
            self.error = None;
            self.info = Some("快捷键已保存并注册".into());
        } else {
            self.info = None;
            self.error = Some(format!("部分快捷键注册失败：{}", warnings.join("；")));
        }
        cx.notify();
    }

    pub fn prefs(&self) -> &Prefs {
        &self.prefs
    }

    fn save_config_now(&mut self) {
        if let Err(e) = vault::save_config(&self.config) {
            self.error = Some(e.to_string());
        } else {
            self.info = Some("设置已保存".into());
        }
    }

    // ===== 保险库 =====

    fn change_password(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let old = self.old_pw.read(cx).value().to_string();
        let new = self.new_pw.read(cx).value().to_string();
        let new2 = self.new_pw2.read(cx).value().to_string();
        if new.chars().count() < 8 {
            self.error = Some("新主密码至少 8 位".into());
            cx.notify();
            return;
        }
        if new != new2 {
            self.error = Some("两次输入的新密码不一致".into());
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
            self.error = Some("未解锁保险库".into());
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
                self.error = None;
                self.info = Some("主密码已修改，快速解锁需重新启用".into());
                cx.notify();
            }
            Err(e) => {
                self.error = Some(e.to_string());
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
            self.error = Some("未解锁保险库".into());
            cx.notify();
            return;
        }
        if enable {
            let key = {
                let v = self.state.vault.lock().unwrap();
                v.master_key.as_ref().map(|k| k.to_vec())
            };
            let Some(key) = key else {
                self.error = Some("主密钥不可用".into());
                cx.notify();
                return;
            };
            // UI 线程发起 Hello（对话框依赖消息泵），轮询完成后 DPAPI 封存
            match crate::biometric::HelloPrompt::begin("启用快速解锁") {
                Ok(hp) => {
                    self.bio_prompt = Some((hp, key));
                    self.start_bio_poll(cx);
                }
                Err(e) => {
                    self.error = Some(e);
                    cx.notify();
                }
            }
        } else {
            crate::biometric::remove_sealed(&name);
            self.info = Some("已关闭快速解锁".into());
        }
        let _ = window;
        cx.notify();
    }

    fn start_bio_poll(&mut self, cx: &mut Context<Self>) {
        self.bio_task = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_millis(150)).await;
            let done = this
                .update(cx, |this, cx| this.poll_bio(cx))
                .unwrap_or(true);
            if done {
                break;
            }
        }));
    }

    fn poll_bio(&mut self, cx: &mut Context<Self>) -> bool {
        let Some((hp, _)) = self.bio_prompt.as_ref() else { return true };
        // 验证弹窗不带属主，默认被主窗口挡住——只前置本次新弹出的
        crate::win32::raise_new_credential_dialog(hp.known_pids.as_slice());
        let Some(result) = hp.poll() else { return false };
        let (name, key) = {
            let (_, key) = self.bio_prompt.take().unwrap();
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
                Ok(()) => {
                    self.error = None;
                    self.info = Some("已启用 Windows Hello 快速解锁".into());
                }
                Err(e) => {
                    self.error = Some(e);
                    self.info = None;
                }
            },
            Ok(false) => {
                self.error = Some("验证未通过".into());
                self.info = None;
            }
            Err(e) => {
                self.error = Some(e);
                self.info = None;
            }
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
                let _ = window;
                this.update(cx, |this, cx| match done {
                    Ok(msg) => {
                        this.error = None;
                        this.info = Some(msg);
                    }
                    Err(e) => {
                        this.info = None;
                        this.error = Some(format!("导出失败：{e}"));
                    }
                })
                .ok();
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
                    let s = file.to_string_lossy().to_string();
                    this.import_path.update(cx, |s2, cx| s2.set_value(s, window, cx));
                    this.do_import(window, cx);
                })
                .ok();
            });
        }));
    }

    fn do_export(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let path = self.export_path.read(cx).value().trim().to_string();
        if path.is_empty() {
            self.error = Some("请填写导出路径".into());
            cx.notify();
            return;
        }
        let entries = {
            let v = self.state.vault.lock().unwrap();
            v.entries.clone()
        };
        let fmt = if path.to_lowercase().ends_with(".csv") {
            ExportFormat::Csv
        } else {
            ExportFormat::Json
        };
        match commands::export::export_entries(&entries, fmt, std::path::Path::new(&path), None) {
            Ok(n) => {
                self.error = None;
                self.info = Some(format!("已导出 {n} 条到 {path}"));
            }
            Err(e) => self.error = Some(e.to_string()),
        }
        cx.notify();
    }

    fn do_import(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let path = self.import_path.read(cx).value().trim().to_string();
        if path.is_empty() {
            self.error = Some("请填写导入路径".into());
            cx.notify();
            return;
        }
        let pw = self.import_password.read(cx).value().to_string();
        let pw = if pw.is_empty() { None } else { Some(pw) };
        match commands::export::parse_import_entries(std::path::Path::new(&path), pw.as_deref()) {
            Ok(items) => {
                // 预览：空标题 / 文件内重复 / 与库内条目重复 → Skipped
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
                if rows.is_empty() {
                    self.info = Some("文件里没有可导入的条目".into());
                } else {
                    self.import_preview = Some(rows);
                    self.error = None;
                    self.info = None;
                }
            }
            Err(e) => {
                let msg = e.to_string();
                self.error = Some(if msg.contains(byte_pass_core::commands::export::ERR_NEED_PASSWORD) {
                    "该文件为加密导出，请填写导出密码后重试".into()
                } else {
                    msg
                });
            }
        }
        cx.notify();
    }

    /// 确认导入（只导未跳过的）
    fn commit_import(&mut self, cx: &mut Context<Self>) {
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
        self.info = Some(format!("已导入 {n} 条"));
        cx.emit(SettingsEvent::App(AppEvent::DataChanged));
        cx.notify();
    }

    /// 导入预览弹窗
    fn import_preview_view(&mut self, p: &Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        let rows = self.import_preview.as_ref()?;
        let importable = rows.iter().filter(|r| r.reason.is_none()).count();
        let mut list = div().id("import-rows").flex().flex_col().gap_1().max_h(px(360.)).overflow_y_scroll();
        for r in rows.iter() {
            let (label, color) = match &r.reason {
                None => ("导入".to_string(), p.success),
                Some(why) => (format!("跳过：{why}"), p.text_tertiary),
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py(px(6.))
                    .rounded(px(RAD_SM))
                    .bg(p.bg_input)
                    .child(ellipsis(r.input.title.clone()).w(px(200.)).text_size(px(12.)).text_color(p.text_primary))
                    .child(ellipsis(r.input.username.clone()).flex_1().text_size(px(12.)).text_color(p.text_secondary))
                    .child(text(label).text_size(px(11.)).text_color(color)),
            );
        }
        let body = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(text("导入预览").text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).text_color(p.text_primary))
            .child(text(format!("共 {} 条，可导入 {importable} 条", rows.len())).text_size(px(12.)).text_color(p.text_secondary))
            .child(list)
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(Button::new("imp-cancel", "取消").on_click(cb0(cx, |this, _w, cx| {
                        this.import_preview = None;
                        cx.notify();
                    })))
                    .child(
                        Button::new("imp-ok", format!("导入 {importable} 条"))
                            .primary()
                            .enabled(importable > 0)
                            .on_click(cb0(cx, |this, _w, cx| this.commit_import(cx))),
                    ),
            );
        let card = shell_panel(p, false, p.bg_surface).w(px(560.)).p(px(24.)).child(body);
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
                let ip = crate::sync_server::get_local_ip()
                    .map(|ip| ip.to_string())
                    .unwrap_or_else(|| "127.0.0.1".into());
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

    fn toggle_sync(&mut self, cx: &mut Context<Self>) {
        let mut handle = self.state.sync_server.lock().unwrap();
        if handle.is_some() {
            if let Some(h) = handle.take() {
                h.shutdown.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            self.info = Some("同步服务已停止".into());
        } else {
            let port = 8765u16;
            let server = Arc::new(crate::sync_server::SyncServer::new());
            let shutdown = Arc::new(AtomicBool::new(false));
            let app_state = self.state.clone();
            let server2 = server.clone();
            let shutdown2 = shutdown.clone();
            std::thread::spawn(move || {
                let _ = crate::sync_server::start_sync_server_with_shutdown(
                    server2, app_state, port, shutdown2,
                );
            });
            // 配对 QR 数据存到 sync server
            *handle = Some(SyncServerHandle {
                port,
                shutdown,
                server,
            });
            self.info = Some(format!("同步服务已启动（端口 {port}）"));
        }
        drop(handle);
        self.refresh_sync_status();
        cx.notify();
    }

    fn pairing_data(&self) -> Option<(String, String)> {
        let handle = self.state.sync_server.lock().unwrap();
        let h = handle.as_ref()?;
        let ip = crate::sync_server::get_local_ip()
            .map(|ip| ip.to_string())
            .unwrap_or_else(|| "127.0.0.1".into());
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

    fn set_mode(&mut self, mode: &str, cx: &mut Context<Self>) {
        self.prefs.mode = mode.to_string();
        cx.emit(SettingsEvent::Retheme);
        cx.notify();
    }

    fn set_preset(&mut self, preset: &str, cx: &mut Context<Self>) {
        self.prefs.theme_preset = preset.to_string();
        cx.emit(SettingsEvent::Retheme);
        cx.notify();
    }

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
            custom_light: self.prefs.custom_light.clone(),
            custom_dark: self.prefs.custom_dark.clone(),
            mode: Some(self.prefs.mode.clone()),
            regions: self.prefs.regions.clone(),
        };
        let s = cx.new(|cx| AppearanceSection::new(ts, window, cx));
        cx.subscribe(&s, |this, _view, ev: &AppearanceEvent, cx| match ev {
            AppearanceEvent::Theme(ts) => {
                this.prefs.theme_preset = ts.preset.clone();
                this.prefs.custom_light = ts.custom_light.clone();
                this.prefs.custom_dark = ts.custom_dark.clone();
                this.prefs.regions = ts.regions.clone();
                if let Some(m) = &ts.mode {
                    this.prefs.mode = m.clone();
                }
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
        let mut menu = div().w(px(180.)).flex_none().flex().flex_col().gap_1().p_2();
        for (i, tab) in Tab::ALL.iter().enumerate() {
            let active = self.tab == *tab;
            let hover = self.hover == Some(i);
            menu = menu.child(
                div()
                    .id(format!("tab-{i}"))
                    .flex()
                    .items_center()
                    .gap_2()
                    .h(px(34.))
                    .px_3()
                    .rounded(px(RAD_LG))
                    .bg(if active { p.nav_active() } else if hover { p.nav_hover() } else { hsla(0., 0., 0., 0.) })
                    .cursor_pointer()
                    .child(icon(tab.icon(), 15.).text_color(if active || hover { p.text_primary } else { p.text_tertiary }))
                    .child(
                        text(tab.label())
                            .text_size(px(13.))
                            .text_color(if active || hover { p.text_primary } else { p.text_secondary }),
                    )
                    .on_hover(cx.listener(move |this, hov: &bool, _, cx| {
                        this.hover = (*hov).then_some(i);
                        cx.notify();
                    }))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.tab = *tab;
                        cx.notify();
                    })),
            );
        }
        shell_panel(p, false, p.bg_surface).child(menu)
    }

    fn toast_line(&self, p: &Palette) -> Div {
        let mut line = div().flex().flex_col().gap_1();
        if let Some(e) = &self.error {
            line = line.child(text(e.clone()).text_size(px(12.)).text_color(p.danger));
        }
        if let Some(i) = &self.info {
            line = line.child(text(i.clone()).text_size(px(12.)).text_color(p.success));
        }
        line
    }

    fn section_title(p: &Palette, t: &str) -> Div {
        text(t)
            .text_size(px(14.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.text_primary)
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
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(Self::section_title(p, "当前保险库"))
            .child(text(name.clone()).text_size(px(16.)).text_color(p.primary))
            .child(Self::section_title(p, "Windows Hello 快速解锁"))
            .child(
                text(if hello_ok {
                    "启用后可用指纹 / 人脸 / PIN 快速解锁（主密钥经 DPAPI 封存，受账户保护）"
                } else {
                    "当前设备不支持 Windows Hello"
                })
                .text_size(px(12.))
                .text_color(p.text_secondary),
            )
            .child(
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
            )
            .child(Self::section_title(p, "修改主密码"))
            .child(form_label(p, "当前密码", true))
            .child(cx.new(|cx| TextInput::new(self.old_pw.clone(), window, cx)))
            .child(form_label(p, "新密码", true))
            .child(cx.new(|cx| TextInput::new(self.new_pw.clone(), window, cx).mask_toggle()))
            .child(form_label(p, "确认新密码", true))
            .child(cx.new(|cx| TextInput::new(self.new_pw2.clone(), window, cx).mask_toggle()))
            .child(
                Button::new("change-pw", "修改密码")
                    .primary()
                    .on_click(cb0(cx, |this, window, cx| this.change_password(window, cx))),
            )
    }

    fn render_storage(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let dir = vault::data_dir().to_string_lossy().to_string();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Self::section_title(p, "数据目录"))
            .child(text(dir).text_size(px(12.)).text_color(p.text_secondary))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(Button::new("open-data-dir", "打开目录").small().on_click(std::rc::Rc::new(|_w: &mut Window, _cx: &mut App| { crate::win32::open_url(&byte_pass_core::vault::data_dir().to_string_lossy().as_ref()); }))),
            )
            .child(
                text("加密采用 Argon2id 派生 + XChaCha20-Poly1305；导出文件为明文，请妥善保管。")
                    .text_size(px(11.))
                    .text_color(p.text_tertiary),
            )
            .child(Self::section_title(p, "导出条目"))
            .child(form_label(p, "导出路径（.json / .csv）", true))
            .child(cx.new(|cx| TextInput::new(self.export_path.clone(), window, cx)))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(Button::new("do-export", "导出").primary().on_click(cb0(cx, |this, window, cx| {
                        this.do_export(window, cx);
                    })))
                    .child(Button::new("do-export-json", "导出 JSON…").on_click(cb0(cx, |this, window, cx| {
                        this.export_dialog(false, window, cx);
                    })))
                    .child(Button::new("do-export-csv", "导出 CSV…").on_click(cb0(cx, |this, window, cx| {
                        this.export_dialog(true, window, cx);
                    }))),
            )
            .child(Self::section_title(p, "导入条目"))
            .child(form_label(p, "导入路径", true))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(div().flex_1().child(cx.new(|cx| TextInput::new(self.import_path.clone(), window, cx))))
                    .child(Button::new("pick-import", "选择文件…").on_click(cb0(cx, |this, window, cx| {
                        this.import_dialog(window, cx);
                    }))),
            )
            .child(form_label(p, "加密导出密码（如有）", false))
            .child(cx.new(|cx| TextInput::new(self.import_password.clone(), window, cx).mask_toggle()))
            .child(
                Button::new("do-import", "导入").primary().on_click(cb0(cx, |this, window, cx| {
                    this.do_import(window, cx);
                })),
            )
    }

    fn render_preferences(&mut self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let mins = self.config.auto_lock_minutes;
        let clip = self.config.clipboard_clear_seconds;
        let chip = |p: &Palette, id: String, label: String, on: bool, on_click: Rc<dyn Fn(&mut Window, &mut App)>| {
            div()
                .id(id)
                .px(px(10.))
                .py(px(4.))
                .rounded(px(RAD_SM))
                .border_1()
                .border_color(if on { p.primary_border } else { p.border_light })
                .bg(if on { p.primary_bg } else { p.bg_input })
                .text_size(px(12.))
                .text_color(if on { p.primary } else { p.text_secondary })
                .cursor_pointer()
                .child(text(label))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    on_click(window, cx);
                })
        };
        let mut lock_row = div().flex().flex_wrap().gap_2();
        for m in [0u32, 1, 5, 10, 15, 30, 60] {
            let label = if m == 0 { "禁用".to_string() } else { format!("{m} 分钟") };
            lock_row = lock_row.child(chip(
                p,
                format!("lock-{m}"),
                label,
                mins == m,
                cb0(cx, move |this, _w, cx| {
                    this.config.auto_lock_minutes = m;
                    this.save_config_now();
                    cx.notify();
                }),
            ));
        }
        let mut clip_row = div().flex().flex_wrap().gap_2();
        for s in [10u32, 20, 30, 60, 120] {
            clip_row = clip_row.child(chip(
                p,
                format!("clip-{s}"),
                format!("{s} 秒"),
                clip == s,
                cb0(cx, move |this, _w, cx| {
                    this.config.clipboard_clear_seconds = s;
                    this.save_config_now();
                    cx.notify();
                }),
            ));
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Self::section_title(p, "自动锁定"))
            .child(lock_row)
            .child(Self::section_title(p, "剪贴板清除"))
            .child(clip_row)
            .child(Self::section_title(p, "关闭窗口"))
            .child(
                switch(
                    p,
                    "tray-switch",
                    self.config.hide_to_tray,
                    false,
                    false,
                    cb0(cx, |this, _w, cx| {
                        this.config.hide_to_tray = !this.config.hide_to_tray;
                        this.save_config_now();
                        cx.notify();
                    }),
                ),
            )
            .child(text("开启后点关闭按钮最小化到托盘，可从托盘菜单退出").text_size(px(11.)).text_color(p.text_tertiary))
    }

    fn render_shortcuts(&mut self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let labels = ["快速搜索", "快速添加", "锁定保险库", "显示 / 隐藏主窗口"];
        let mut rows = div().flex().flex_col().gap_2();
        for i in 0..4 {
            let recording = self.recording == Some(i);
            let value = if recording {
                "按下快捷键…（Esc 取消）".to_string()
            } else {
                self.edits[i].clone()
            };
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(text(labels[i]).w(px(140.)).text_size(px(13.)).text_color(p.text_secondary))
                    .child(
                        div()
                            .id(format!("hk-{i}"))
                            .px_3()
                            .py(px(4.))
                            .rounded(px(RAD_SM))
                            .border_1()
                            .border_color(if recording { p.primary } else { p.border_light })
                            .bg(p.bg_input)
                            .font_family(MONO)
                            .text_size(px(12.))
                            .text_color(if recording { p.primary } else { p.text_primary })
                            .cursor_pointer()
                            .child(text(value))
                            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.recording = Some(i);
                                this.error = None;
                                this.info = None;
                                cx.notify();
                            })),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Self::section_title(p, "全局快捷键"))
            .child(text("点右侧输入框后按下新组合键；需带 Ctrl / Alt / Win。保存后立即重新注册。").text_size(px(11.)).text_color(p.text_tertiary))
            .child(rows)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(Button::new("reset-sc", "恢复默认").on_click(cb0(cx, |this, _w, cx| {
                        this.edits = [
                            "Ctrl+Alt+Space".into(),
                            "Ctrl+Alt+N".into(),
                            "Ctrl+Alt+L".into(),
                            "Ctrl+Alt+M".into(),
                        ];
                        this.error = None;
                        cx.notify();
                    })))
                    .child(Button::new("save-sc", "保存并注册").primary().on_click(cb0(cx, |this, _w, cx| {
                        this.save_shortcuts(cx);
                    }))),
            )
    }

    fn render_sync(&mut self, p: &Palette, _window: &mut Window, cx: &mut Context<Self>) -> Div {
        let running = self.state.sync_server.lock().map(|h| h.is_some()).unwrap_or(false);
        let (qr, key) = self.pairing_data().unwrap_or_default();
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Self::section_title(p, "局域网同步（供移动端配对）"))
            .child(
                text("桌面端作为同步服务器，移动端扫码或粘贴配对串连接；传输密文，保险库本身端到端加密。")
                    .text_size(px(12.))
                    .text_color(p.text_secondary),
            )
            .child(
                switch(p, "sync-switch", running, false, false, cb0(cx, |this, _w, cx| {
                    this.toggle_sync(cx);
                })),
            )
            .child(text(self.sync_status.clone()).text_size(px(12.)).text_color(p.text_tertiary))
            .when(running && !qr.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .gap_4()
                        .child(Self::qr_view(p, &qr))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .w(px(320.))
                                .child(Self::section_title(p, "配对串"))
                                .child(
                                    ellipsis(qr.clone())
                                        .text_size(px(11.))
                                        .font_family(MONO)
                                        .text_color(p.text_secondary),
                                )
                                .child(
                                    div().flex().gap_2()
                                        .child(Button::new("copy-qr", "复制配对串").small().on_click(Rc::new({
                                            let qr = qr.clone();
                                            move |window: &mut Window, cx: &mut App| {
                                                clipboard::copy(&qr, 0);
                                                toast(window, cx, Toast::Success, "已复制配对串");
                                            }
                                        })))
                                        .child(Button::new("copy-key", "仅复制密钥").small().on_click(Rc::new({
                                            let key = key.clone();
                                            move |window: &mut Window, cx: &mut App| {
                                                clipboard::copy(&key, 0);
                                                toast(window, cx, Toast::Success, "已复制密钥");
                                            }
                                        }))),
                                ),
                        ),
                )
            })
            .when(running, |d| {
                // 核对码：手机端配对成功后目视比对
                let code = self.pairing_code().unwrap_or_default();
                d.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(Self::section_title(p, "核对码"))
                        .child(
                            text(code)
                                .text_size(px(28.))
                                .font_family(MONO)
                                .font_weight(FontWeight::BOLD)
                                .text_color(p.primary),
                        )
                        .child(
                            text("配对成功后与手机端显示的 6 位码比对，一致才继续。")
                                .text_size(px(11.))
                                .text_color(p.text_tertiary),
                        ),
                )
            })
            .when(running, |d| {
                let rows = self.paired_rows();
                let mut list = div().id("pair-list").flex().flex_col().gap_1();
                if rows.is_empty() {
                    list = list.child(text("还没有已配对的设备").text_size(px(12.)).text_color(p.text_tertiary));
                }
                for (i, (name, when)) in rows.iter().enumerate() {
                    list = list.child(
                        div()
                            .id(format!("pair-dev-{i}"))
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py(px(6.))
                            .rounded(px(RAD_SM))
                            .bg(p.bg_input)
                            .child(icon(IconName::Smartphone, 13.).text_color(p.text_tertiary))
                            .child(ellipsis(name.clone()).flex_1().text_size(px(12.)).text_color(p.text_primary))
                            .child(text(when.clone()).text_size(px(11.)).text_color(p.text_tertiary)),
                    );
                }
                d.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(Self::section_title(p, "已配对设备"))
                                .child(
                                    Button::new("pair-refresh", "刷新")
                                        .small()
                                        .on_click(cb0(cx, |this, _w, cx| {
                                            this.refresh_sync_status();
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(list),
                )
            })
    }

    fn render_about(&self, p: &Palette) -> Div {
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .py_6()
            .child(img(crate::assets::LOGO).size(px(64.)).object_fit(ObjectFit::Contain))
            .child(
                text("byte-pass")
                    .text_size(px(20.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(p.text_primary),
            )
            .child(text(format!("版本 {}", env!("CARGO_PKG_VERSION"))).text_size(px(12.)).text_color(p.text_secondary))
            .child(text("本地优先 · 零知识 · 端到端加密密码管理器").text_size(px(12.)).text_color(p.text_tertiary))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(Button::new("about-gh", "GitHub").small().on_click(std::rc::Rc::new(|_w: &mut Window, _cx: &mut App| {
                        crate::win32::open_url("https://github.com/cicbyte/byte-pass");
                    })))
                    .child(Button::new("about-license", "MIT License").small().on_click(std::rc::Rc::new(|_w: &mut Window, _cx: &mut App| {
                        crate::win32::open_url("https://github.com/cicbyte/byte-pass/blob/master/LICENSE");
                    }))),
            )
    }

    fn render_content(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.tab {
            Tab::Vault => self.render_vault(p, window, cx),
            Tab::Storage => self.render_storage(p, window, cx),
            Tab::Preferences => self.render_preferences(p, cx),
            Tab::Shortcuts => self.render_shortcuts(p, cx),
            Tab::Sync => self.render_sync(p, window, cx),
            Tab::Appearance => {
                let s = self.appearance_section(window, cx);
                div().w_full().h_full().child(s)
            }
            Tab::About => self.render_about(p),
        };
        // 外观分区自带 pane_title，不再重复标题
        let title = match self.tab {
            Tab::Appearance => None,
            t => Some(t.label()),
        };
        let preview = self.import_preview_view(&p, cx);
        div()
            .id("settings-pane-wrap")
            .flex_1()
            .min_w_0()
            .flex()
            .child(
                shell_panel(p, false, p.bg_surface)
                    .flex_1()
                    .min_w_0()
                    .p_6()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .children(title.map(|t| {
                                text(t)
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_primary)
                            }))
                            .child(self.toast_line(p))
                            .child(body),
                    ),
            )
            .children(preview)
    }
}

impl Render for SettingsScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        // 外观区取色板需要亮暗判断
        let _ = theme::palette_for(&self.prefs);
        div()
            .id("settings-page")
            .size_full()
            .flex()
            .gap_4()
            .p_4()
            .child(self.render_tabs(&p, cx))
            .child(self.render_content(&p, window, cx))
    }
}
