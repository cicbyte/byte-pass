//! unlock —— 解锁页（全屏）：选库 / 解锁 / 首次创建 三模式，对齐 views/unlock/index.vue。

use std::sync::Arc;

use byte_pass_core::{crypto, vault};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::events::AppEvent;
use crate::state::AppState;
use crate::style::*;
use crate::widgets::form::*;
use crate::widgets::*;

/// 解锁页模式
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// 保险库列表（多个可选）
    Select,
    /// 输主密码解锁
    Unlock,
    /// 首次创建保险库
    Create,
}

pub struct UnlockScreen {
    state: Arc<AppState>,
    mode: Mode,
    /// 当前要解锁的保险库名
    vault_name: Option<String>,
    vaults: Vec<byte_pass_core::model::VaultEntry>,
    // 表单
    name: Entity<InputState>,
    password: Entity<InputState>,
    confirm: Entity<InputState>,
    hint: Entity<InputState>,
    import_name: Entity<InputState>,
    show_password: bool,
    auto_locked: bool,
    /// 本视图所在窗口（异步回调里弹 toast 用）
    wh: gpui_kit::AnyWindowHandle,
    /// Windows Hello 可用性（启动时查一次，避免每帧 WinRT 阻塞）
    hello_ok: bool,
    /// 进行中的 Hello 验证（UI 线程发起、轮询收结果）
    hello: Option<crate::biometric::HelloPrompt>,
    hello_vault: String,
    hello_task: Option<Task<()>>,
    /// 「新建 / 导入」弹窗
    modal: Option<Modal>,
    /// 文件选择框异步任务（Task 丢弃即取消，必须留住）
    import_task: Option<Task<()>>,
    /// 已选中的 .bps 路径（弹窗里展示，无需手输）
    import_file: Option<String>,
    /// 输入变化订阅（创建/确认密码实时刷新要求与强度）
    _subs: Vec<Subscription>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Modal {
    Create,
    Import,
}

impl EventEmitter<AppEvent> for UnlockScreen {}

impl UnlockScreen {
    pub fn new(
        state: Arc<AppState>,
        pending: Option<String>,
        mode: Mode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let vaults = vault::list_vaults();
        let auto_locked = state
            .vault
            .lock()
            .map(|v| !v.vault_name.is_empty())
            .unwrap_or(false);
        let vault_name = pending.or_else(|| {
            // 单库直接预选
            (vaults.len() == 1).then(|| vaults[0].name.clone())
        });
        let mode = match mode {
            Mode::Unlock if vault_name.is_none() && !vaults.is_empty() => Mode::Unlock,
            m => m,
        };
        let hint_text = vault_name
            .as_deref()
            .and_then(|n| vault::get_hint(n).ok())
            .unwrap_or_default();
        let mut this = Self {
            state,
            mode,
            vault_name,
            vaults,
            name: cx.new(|cx| InputState::new(window, cx).placeholder("保险库名称")),
            password: cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("主密码")),
            confirm: cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("确认主密码")),
            hint: cx.new(|cx| InputState::new(window, cx).placeholder(hint_text)),
            import_name: cx.new(|cx| InputState::new(window, cx).placeholder("导入后的名称")),
            show_password: false,
            auto_locked,
            wh: window.window_handle(),
            hello_ok: crate::biometric::hello_available(),
            hello: None,
            hello_vault: String::new(),
            hello_task: None,
            modal: None,
            import_task: None,
            import_file: None,
            _subs: Vec::new(),
        };
        let _ = this.password.read(cx);
        // 创建保险库：主密码 / 确认输入实时刷新要求清单与强度
        this._subs.push(cx.subscribe_in(&this.password, window, |_this, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        }));
        this._subs.push(cx.subscribe_in(&this.confirm, window, |_this, _, ev: &InputEvent, _, cx| {
            if matches!(ev, InputEvent::Change) {
                cx.notify();
            }
        }));
        this
    }

    fn set_mode(&mut self, mode: Mode, window: &mut Window, cx: &mut Context<Self>) {
        self.mode = mode;
        if mode == Mode::Select {
            self.vaults = vault::list_vaults();
        }
        let _ = window;
        cx.notify();
    }

    fn do_unlock(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.vault_name.clone() else {
            toast(window, cx, Toast::Error, "请先选择保险库");
            return;
        };
        let pw = self.password.read(cx).value().to_string();
        if pw.is_empty() {
            toast(window, cx, Toast::Error, "请输入主密码");
            return;
        }
        match vault::unlock_vault(&name, &pw) {
            Ok(res) => {
                {
                    let mut v = self.state.vault.lock().unwrap();
                    v.vault_name = name.clone();
                    v.entries = res.data.entries;
                    v.categories = res.data.categories;
                    v.tags = res.data.tags;
                    v.common_fields = res.data.common_fields;
                    v.master_key = Some(res.master_key);
                    v.is_locked = false;
                    v.record_activity();
                }
                self.password.update(cx, |s, cx| s.set_value("", window, cx));
                cx.emit(AppEvent::VaultUnlocked);
            }
            Err(e) => {
                toast(window, cx, Toast::Error, e.to_string());
            }
        }
    }

    /// Windows Hello 快速解锁
    fn do_hello(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.vault_name.clone() else { return };
        if !self.hello_ok {
            toast_on(self.wh, cx, Toast::Error, "Windows Hello 不可用");
            return;
        }
        if self.hello.is_some() {
            return; // 已在验证中
        }
        // 在 UI 线程发起（对话框依赖消息泵），结果用轮询收——绝不阻塞等待
        match crate::biometric::HelloPrompt::begin("解锁 byte-pass 保险库") {
            Ok(hp) => {
                self.hello = Some(hp);
                self.hello_vault = name;
                self.start_hello_poll(cx);
                cx.notify();
            }
            Err(e) => {
                toast_on(self.wh, cx, Toast::Error, e);
            }
        }
    }

    fn start_hello_poll(&mut self, cx: &mut Context<Self>) {
        self.hello_task = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_millis(150)).await;
            let done = this
                .update(cx, |this, cx| this.poll_hello(cx))
                .unwrap_or(true);
            if done {
                break;
            }
        }));
    }

    /// 返回 true 表示验证流程结束
    fn poll_hello(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(hp) = self.hello.as_ref() else { return true };
        // 验证弹窗不带属主，默认被主窗口挡住——只前置本次新弹出的
        crate::win32::raise_new_credential_dialog(hp.known_pids.as_slice());
        let Some(result) = hp.poll() else { return false };
        self.hello = None;
        self.hello_task = None;
        match result {
            Ok(true) => {
                let name = self.hello_vault.clone();
                match crate::biometric::unseal(&name) {
                    Ok(key) => self.apply_hello(Ok((name, key)), cx),
                    Err(e) => self.apply_hello(Err(e), cx),
                }
            }
            Ok(false) => {
                toast_on(self.wh, cx, Toast::Error, "验证未通过");
            }
            Err(e) => {
                toast_on(self.wh, cx, Toast::Error, e);
            }
        }
        true
    }

    /// 后台 Hello 解封完成后回到 UI 线程落地
    fn apply_hello(&mut self, result: Result<(String, Vec<u8>), String>, cx: &mut Context<Self>) {
        match result {
            Ok((name, key)) => match vault::unlock_vault_with_key(&name, &key) {
                Ok(data) => {
                    {
                        let mut v = self.state.vault.lock().unwrap();
                        v.vault_name = name;
                        v.entries = data.entries;
                        v.categories = data.categories;
                        v.tags = data.tags;
                        v.common_fields = data.common_fields;
                        v.master_key = Some(zeroize::Zeroizing::new(key));
                        v.is_locked = false;
                        v.record_activity();
                    }
                    cx.emit(AppEvent::VaultUnlocked);
                }
                Err(e) => {
                    // 封存密钥失效（如已改密）：清掉，回退主密码
                    crate::biometric::remove_sealed(&name);
                    toast_on(self.wh, cx, Toast::Error, format!("快速解锁失败：{e}"));
                }
            },
            Err(e) => {
                toast_on(self.wh, cx, Toast::Error, e);
            }
        }
    }

    fn do_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_string();
        let pw = self.password.read(cx).value().to_string();
        let pw2 = self.confirm.read(cx).value().to_string();
        let hint = self.hint.read(cx).value().trim().to_string();
        if name.is_empty() {
            toast(window, cx, Toast::Error, "请输入保险库名称");
            return;
        }
        if !crypto::meets_password_policy(&pw) {
            toast(
                window,
                cx,
                Toast::Error,
                "主密码需至少 8 位，且同时包含大小写字母、数字和符号",
            );
            return;
        }
        if pw != pw2 {
            toast(window, cx, Toast::Error, "两次输入的密码不一致");
            return;
        }
        match vault::create_vault(&name, &pw, &hint) {
            Ok(()) => {
                self.modal = None;
                self.vault_name = Some(name);
                self.do_unlock(window, cx);
            }
            Err(e) => {
                toast(window, cx, Toast::Error, e.to_string());
            }
        }
    }

    /// 系统文件选择框选 .bps（对齐 Tauri 版 open({ filters: bps })）：选中后填名称、开确认弹窗
    fn pick_import_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui_kit::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("选择保险库文件（.bps）".into()),
        });
        let win = window.window_handle();
        self.import_task = Some(cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let Some(file) = paths.into_iter().next() else { return };
            let _ = win.update(cx, |_root, window, cx| {
                this.update(cx, |this, cx| {
                    let path = file.to_string_lossy().to_string();
                    let stem = file
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    this.import_file = Some(path);
                    this.import_name.update(cx, |s, cx| s.set_value(stem, window, cx));
                    this.modal = Some(Modal::Import);
                    cx.notify();
                })
                .ok();
            });
        }));
        cx.notify();
    }

    fn do_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let path = self.import_file.clone().unwrap_or_default();
        let name = self.import_name.read(cx).value().trim().to_string();
        if path.is_empty() || name.is_empty() {
            toast(window, cx, Toast::Error, "请选择文件并填写名称");
            return;
        }
        match vault::import_vault(&path, &name) {
            Ok(()) => {
                self.modal = None;
                self.vaults = vault::list_vaults();
                self.vault_name = Some(name);
                self.mode = Mode::Unlock;
                toast(window, cx, Toast::Info, "保险库已导入");
                cx.notify();
            }
            Err(e) => {
                toast(window, cx, Toast::Error, e.to_string());
            }
        }
    }

    fn delete_vault(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let name = name.to_string();
        let this = cx.entity();
        let view = this.clone();
        confirm_dialog(
            &view,
            window,
            cx,
            "删除保险库",
            format!("确定删除「{name}」？此操作不可恢复。"),
            ("删除", true),
            "取消",
            {
                let name = name.clone();
                move |this, window, cx| {
                    if let Err(e) = vault::delete_vault(&name) {
                        toast(window, cx, Toast::Error, e.to_string());
                    } else {
                        this.vaults = vault::list_vaults();
                        if this.vault_name.as_deref() == Some(name.as_str()) {
                            this.vault_name = None;
                        }
                        toast(window, cx, Toast::Success, format!("已删除保险库「{name}」"));
                    }
                    cx.notify();
                }
            },
        );
    }

    // ===== 渲染 =====

    fn strength_bar(&self, p: &Palette, password: &str) -> Div {
        let (label, ok) = crypto::check_password_strength(password);
        let color = if password.is_empty() {
            p.border_light
        } else if ok {
            match label.as_str() {
                "中" => p.warning,
                "强" => p.success,
                "非常强" => p.primary,
                _ => p.danger,
            }
        } else {
            p.danger
        };
        let frac = if password.is_empty() {
            0.05
        } else {
            match label.as_str() {
                "弱" => 0.25,
                "中" => 0.5,
                "强" => 0.75,
                _ => 1.0,
            }
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .w_full()
                    .h(px(4.))
                    .rounded(px(RAD_XS))
                    .bg(p.bg_input)
                    .child(div().w(px(240. * frac)).h_full().rounded(px(RAD_XS)).bg(color)),
            )
            .when(!password.is_empty(), |d| {
                d.child(text(format!("强度：{label}")).text_size(px(11.)).text_color(color))
            })
    }

    fn brand_panel(&self, p: &Palette) -> impl IntoElement {
        let bullet = |icon_name: IconName, t: &'static str| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(icon(icon_name, 14.).text_color(p.primary))
                .child(text(t).text_size(px(13.)).text_color(p.text_secondary))
        };
        div()
            .id("brand-panel")
            .flex_1()
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap_4()
            .child(img(crate::assets::LOGO).size(px(72.)).object_fit(ObjectFit::Contain))
            .child(
                text("byte-pass")
                    .text_size(px(28.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(p.text_primary),
            )
            .child(text("本机密码管理器").text_size(px(14.)).text_color(p.text_secondary))
            .child(
                div()
                    .mt_4()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(bullet(IconName::ShieldCheck, "数据保存在本机，不上传云端"))
                    .child(bullet(IconName::Lock, "主密码解锁，锁屏自动上锁"))
                    .child(bullet(IconName::KeyRound, "多保险库、验证码、回收站")),
            )
    }

    fn select_body(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = div().id("select-list").flex().flex_col().gap_2().max_h(px(320.)).overflow_y_scroll();
        for v in self.vaults.clone() {
            let name = v.name.clone();
            let hint = v.hint.clone();
            list = list.child(
                div()
                    .id(format!("v-{name}"))
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_3()
                    .py(px(10.))
                    .rounded(px(RAD_MD))
                    .border_1()
                    .border_color(p.border_light)
                    .cursor_pointer()
                    .child(icon(IconName::Lock, 16.).text_color(p.text_tertiary))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(text(name.clone()).text_size(px(14.)).text_color(p.text_primary))
                            .when(!hint.is_empty(), |d| {
                                d.child(text(hint).text_size(px(11.)).text_color(p.text_tertiary))
                            }),
                    )
                    .child(
                        div()
                            .id(format!("del-{name}"))
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(24.))
                            .rounded(px(RAD_SM))
                            .text_color(p.text_secondary)
                            .cursor_pointer()
                            .child(icon(IconName::Trash, 12.))
                            .hover(|s| s.bg(p.danger).text_color(hsla(0., 0., 1., 1.)))
                            .on_mouse_down(MouseButton::Left, cx.listener({
                                let name = name.clone();
                                move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.delete_vault(&name, window, cx);
                                }
                            })),
                    )
                    .hover(|s| s.bg(p.hover))
                    .on_mouse_down(MouseButton::Left, cx.listener({
                        let name = name.clone();
                        move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.vault_name = Some(name.clone());
                            this.mode = Mode::Unlock;
                            let _ = window;
                            cx.notify();
                        }
                    })),
            );
        }
        div()
            .id("select-body")
            .flex()
            .flex_col()
            .gap_3()
            .child(text("选择保险库").text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).text_color(p.text_primary))
            .child(list)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .pt_2()
                    .child(Button::new("btn-new-vault", "新建保险库").primary().on_click(cb0(cx, |this, _window, cx| {
                        this.modal = Some(Modal::Create);
                        cx.notify();
                    })))
                    .child(Button::new("btn-import-vault", "导入保险库").on_click(cb0(cx, |this, window, cx| {
                        this.pick_import_file(window, cx);
                    }))),
            )
    }

    fn unlock_body(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = self.vault_name.clone().unwrap_or_default();
        let hint = vault::get_hint(&name).unwrap_or_default();
        let hello = crate::biometric::is_sealed(&name) && self.hello_ok;
        div()
            .id("unlock-body")
            .flex()
            .flex_col()
            .gap_3()
            .child(
                // 库名可点 → 回选库界面（切换 / 新建 / 导入入口）
                div()
                    .id("unlock-vault-switch")
                    .flex()
                    .items_center()
                    .gap_1()
                    .cursor_pointer()
                    .child(
                        text(if name.is_empty() { "解锁保险库".to_string() } else { name.clone() })
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary),
                    )
                    .child(icon(IconName::ChevronDown, 12.).text_color(p.text_tertiary))
                    .hover(|s| s.text_color(p.primary))
                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                        cx.stop_propagation();
                        this.vaults = vault::list_vaults();
                        this.set_mode(Mode::Select, window, cx);
                    })),
            )
            .when(self.auto_locked, |d| {
                d.child(text("已自动锁定").text_size(px(12.)).text_color(p.warning))
            })
            .when(!hint.is_empty(), |d| {
                d.child(text(format!("提示：{hint}")).text_size(px(12.)).text_color(p.text_tertiary))
            })
            .when(hello, |d| {
                d.child(
                    Button::new("btn-hello", "使用 Windows Hello 解锁")
                        .block()
                        .icon(IconName::ShieldCheck)
                        .on_click(cb0(cx, |this, window, cx| this.do_hello(window, cx))),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .my_1()
                        .child(div().flex_1().h(px(1.)).bg(p.border_light))
                        .child(text("或").text_size(px(11.)).text_color(p.text_disabled))
                        .child(div().flex_1().h(px(1.)).bg(p.border_light)),
                )
            })
            .child(form_label(&p, "主密码", true))
            .child(cx.new(|cx| TextInput::new(self.password.clone(), window, cx).mask_toggle()))
            .child(
                Button::new("btn-unlock", "解锁")
                    .primary()
                    .block()
                    .on_click(cb0(cx, |this, window, cx| this.do_unlock(window, cx))),
            )
            .child(
                Button::new("btn-back-select", "切换保险库")
                    .block()
                    .on_click(cb0(cx, |this, window, cx| {
                        this.vaults = vault::list_vaults();
                        this.set_mode(Mode::Select, window, cx);
                    })),
            )
    }

    fn create_body(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pw = self.password.read(cx).value().to_string();
        div()
            .id("create-body")
            .flex()
            .flex_col()
            .gap_3()
            .child(text("创建保险库").text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).text_color(p.text_primary))
            .child(form_label(&p, "名称", true))
            .child(cx.new(|cx| TextInput::new(self.name.clone(), window, cx)))
            .child(form_label(&p, "主密码", true))
            .child(cx.new(|cx| TextInput::new(self.password.clone(), window, cx).mask_toggle()))
            .child(self.strength_bar(&p, &pw))
            .child(crate::screens::settings_common::password_rules(&p, &pw))
            .child(form_label(&p, "确认主密码", true))
            .child(cx.new(|cx| TextInput::new(self.confirm.clone(), window, cx).mask_toggle()))
            .child(form_label(&p, "提示（可选）", false))
            .child(cx.new(|cx| TextInput::new(self.hint.clone(), window, cx)))
            .child(
                Button::new("btn-create", "创建并解锁")
                    .primary()
                    .block()
                    .on_click(cb0(cx, |this, window, cx| this.do_create(window, cx))),
            )
    }

    fn modal_view(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (title, body) = match self.modal? {
            Modal::Create => {
                let pw = self.password.read(cx).value().to_string();
                let body = div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(form_label(&p, "名称", true))
                    .child(cx.new(|cx| TextInput::new(self.name.clone(), window, cx)))
                    .child(form_label(&p, "主密码", true))
                    .child(cx.new(|cx| TextInput::new(self.password.clone(), window, cx).mask_toggle()))
                    .child(self.strength_bar(&p, &pw))
                    .child(crate::screens::settings_common::password_rules(&p, &pw))
                    .child(form_label(&p, "确认主密码", true))
                    .child(cx.new(|cx| TextInput::new(self.confirm.clone(), window, cx).mask_toggle()))
                    .child(form_label(&p, "提示（可选）", false))
                    .child(cx.new(|cx| TextInput::new(self.hint.clone(), window, cx)));
                ("新建保险库", body)
            }
            Modal::Import => {
                let file_display = self.import_file.clone().unwrap_or_default();
                let body = div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(form_label(&p, "保险库文件", true))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .h(px(32.))
                                    .px(px(10.))
                                    .flex()
                                    .items_center()
                                    .rounded(px(RAD_MD))
                                    .border_1()
                                    .border_color(p.border_light)
                                    .bg(p.bg_input)
                                    .child(
                                        ellipsis(file_display)
                                            .font_family(MONO)
                                            .text_size(px(12.))
                                            .text_color(p.text_secondary),
                                    ),
                            )
                            .child(
                                Button::new("btn-repick-import", "重新选择…")
                                    .small()
                                    .on_click(cb0(cx, |this, window, cx| {
                                        this.pick_import_file(window, cx);
                                    })),
                            ),
                    )
                    .child(form_label(&p, "导入后的名称", true))
                    .child(cx.new(|cx| TextInput::new(self.import_name.clone(), window, cx)));
                ("导入保险库", body)
            }
        };
        let on_ok = match self.modal? {
            Modal::Create => cb0(cx, |this, window, cx| this.do_create(window, cx)),
            Modal::Import => cb0(cx, |this, window, cx| this.do_import(window, cx)),
        };
        let footer = div()
            .flex()
            .justify_end()
            .gap_2()
            .pt_2()
            .child(Button::new("m-cancel", "取消").on_click(cb0(cx, |this, _w, cx| {
                this.modal = None;
                cx.notify();
            })))
            .child(Button::new("m-ok", "确定").primary().on_click(on_ok));
        let card = shell_panel(p, false, p.bg_surface)
            .w(px(420.))
            .p(px(24.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(text(title).text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).text_color(p.text_primary))
                    .child(body)
                    .child(footer),
            );
        // 自绘遮罩弹窗：点遮罩关闭
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(hsla(0., 0., 0., 0.45))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.modal = None;
                    cx.notify();
                }))
                .child(
                    div()
                        .id("unlock-modal-card")
                        .child(card)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                )
                .into_any_element(),
        )
    }
}

impl Render for UnlockScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let card = match self.mode {
            Mode::Select => self.select_body(&p, window, cx).into_any_element(),
            Mode::Unlock => self.unlock_body(&p, window, cx).into_any_element(),
            Mode::Create => self.create_body(&p, window, cx).into_any_element(),
        };
        let modal = self.modal_view(&p, window, cx);
        div()
            .id("unlock-page")
            .size_full()
            .flex()
            .items_stretch()
            .gap_6()
            .px(px(48.))
            .py(px(24.))
            .child(self.brand_panel(&p))
            .child(
                div()
                    .w(px(380.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .child(
                        shell_panel(&p, false, p.bg_surface)
                            .w_full()
                            .p_6()
                            .child(card),
                    ),
            )
            .children(modal)
    }
}
