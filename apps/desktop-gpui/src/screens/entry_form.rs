//! entry_form —— 新建 / 编辑条目（详情抽屉 = 编辑表单 + 复制 / TOTP / 收藏 / 归档 / 删除）。
//!
//! 对齐 Tauri 版「新建条目」抽屉与 EntryDetailDrawer：同一个实体承担两种模式。

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use byte_pass_core::commands;
use byte_pass_core::model::{Entry, EntryInput, PasswordOptions};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::clipboard;
use crate::state::AppState;
use crate::style::*;
use crate::widgets::form::*;
use crate::widgets::*;
use crate::widgets::select_single::{single_select, SingleSelect};
use crate::widgets::tag_input::TagInput;
use crate::widgets::slider::{slider_fill, SliderEvent, SliderState};

/// 条目编辑器：`entry_id = None` 新建
pub struct EntryEditor {
    state: Arc<AppState>,
    entry_id: Option<String>,
    title: Entity<InputState>,
    username: Entity<InputState>,
    /// 用户名输入框 + 常用资料前缀联想
    user_suggest: Entity<PrefixSuggest>,
    password: Entity<InputState>,
    url: Entity<InputState>,
    totp: Entity<InputState>,
    note: Entity<TextareaState>,
    category: Entity<SingleSelect>,
    tags: Entity<TagInput>,
    /// TOTP 活码（(code, 剩余秒)）
    totp_code: Option<(String, u64)>,
    totp_task: Option<Task<()>>,
    on_saved: Rc<dyn Fn(&mut Window, &mut App)>,
    /// 关闭抽屉（由调用方清掉编辑器实体）
    on_close: Rc<dyn Fn(&mut Window, &mut App)>,
    /// 密码 QR 弹窗（详情模式）
    show_qr: bool,
    /// 生成器选项面板展开（折叠在密码行下方）
    gen_open: bool,
    gen_length: Entity<SliderState>,
    gen_lower: bool,
    gen_upper: bool,
    gen_digits: bool,
    gen_symbols: bool,
    gen_ambiguous: bool,
    _subs: Vec<Subscription>,
}

impl EntryEditor {
    /// 新建条目
    pub fn create(
        state: Arc<AppState>,
        on_saved: Rc<dyn Fn(&mut Window, &mut App)>,
        on_close: Rc<dyn Fn(&mut Window, &mut App)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::build(state, None, None, on_saved, on_close, window, cx)
    }

    /// 查看 / 编辑已有条目
    pub fn detail(
        state: Arc<AppState>,
        entry: Entry,
        on_saved: Rc<dyn Fn(&mut Window, &mut App)>,
        on_close: Rc<dyn Fn(&mut Window, &mut App)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::build(state, Some(entry), None, on_saved, on_close, window, cx)
    }

    fn build(
        state: Arc<AppState>,
        entry: Option<Entry>,
        _preset: Option<EntryInput>,
        on_saved: Rc<dyn Fn(&mut Window, &mut App)>,
        on_close: Rc<dyn Fn(&mut Window, &mut App)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (e_title, e_user, e_pass, e_url, e_totp, e_note, e_cat, e_tags) = match &entry {
            Some(e) => (
                e.title.clone(),
                e.username.clone(),
                e.password.clone(),
                e.url.clone(),
                e.totp_secret.clone(),
                e.note.clone(),
                e.category.clone(),
                e.tags.clone(),
            ),
            None => (String::new(), String::new(), String::new(), String::new(), String::new(), String::new(), String::new(), Vec::new()),
        };
        let title = cx.new(|cx| InputState::new(window, cx).placeholder("标题，如 GitHub"));
        let username = cx.new(|cx| InputState::new(window, cx).placeholder("用户名 / 邮箱"));
        let user_suggest = cx.new(|cx| PrefixSuggest::new(state.clone(), username.clone(), window, cx));
        let password = cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("密码"));
        let url = cx.new(|cx| InputState::new(window, cx).placeholder("https://"));
        let totp = cx.new(|cx| InputState::new(window, cx).placeholder("Base32 密钥或 otpauth:// URI"));
        let note = cx.new(|cx| TextareaState::new(window, cx).placeholder("备注"));
        if !e_title.is_empty() {
            title.update(cx, |s, cx| s.set_value(e_title.clone(), window, cx));
        }
        if !e_user.is_empty() {
            username.update(cx, |s, cx| s.set_value(e_user.clone(), window, cx));
        }
        if !e_pass.is_empty() {
            password.update(cx, |s, cx| s.set_value(e_pass.clone(), window, cx));
        }
        if !e_url.is_empty() {
            url.update(cx, |s, cx| s.set_value(e_url.clone(), window, cx));
        }
        if !e_totp.is_empty() {
            totp.update(cx, |s, cx| s.set_value(e_totp.clone(), window, cx));
        }
        if !e_note.is_empty() {
            note.update(cx, |s, cx| s.set_value(e_note.clone(), window, cx));
        }
        // 分类下拉：已有分类 + 当前值
        let cats = {
            let v = state.vault.lock().unwrap();
            commands::get_all_categories(&v.categories, &v.entries)
        };
        let category = cx.new(|cx| {
            let sel = SingleSelect::new("选择分类").allow_clear(true);
            sel
        });
        category.update(cx, |s, cx| {
            s.set_options(
                cats.iter().map(|c| (c.clone(), c.clone())).collect::<Vec<_>>(),
                cx,
            );
            if !e_cat.is_empty() {
                s.set_selected(Some(&e_cat), cx);
            }
        });
        let tags = cx.new(|cx| TagInput::new(e_tags, "标签，回车添加", window, cx));

        let gen_length = cx.new(|_| SliderState::new(8., 64., 1., 20.));
        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(&gen_length, window, |this, _, ev: &SliderEvent, window, cx| {
            if matches!(ev, SliderEvent::Release(_)) && this.gen_open {
                this.fill_password(window, cx);
            }
        }));
        let entry_id = entry.as_ref().map(|e| e.id.clone());
        let mut this = Self {
            state,
            entry_id,
            title,
            username,
            user_suggest,
            password,
            url,
            totp,
            note,
            category,
            tags,
            totp_code: None,
            totp_task: None,
            on_saved,
            on_close,
            show_qr: false,
            gen_open: false,
            gen_length,
            gen_lower: true,
            gen_upper: true,
            gen_digits: true,
            gen_symbols: true,
            gen_ambiguous: false,
            _subs: subs,
        };
        this.refresh_totp(cx);
        this
    }

    fn fill_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let opts = PasswordOptions {
            length: self.gen_length.read(cx).value() as usize,
            use_lowercase: self.gen_lower,
            use_uppercase: self.gen_upper,
            use_digits: self.gen_digits,
            use_symbols: self.gen_symbols,
            exclude_ambiguous: self.gen_ambiguous,
        };
        let pw = commands::generate_password(&opts);
        self.password.update(cx, |s, cx| s.set_value(pw, window, cx));
        cx.notify();
    }

    fn is_detail(&self) -> bool {
        self.entry_id.is_some()
    }

    fn entry(&self, cx: &App) -> Option<Entry> {
        let id = self.entry_id.clone()?;
        let v = self.state.vault.lock().unwrap();
        v.entries.iter().find(|e| e.id == id).cloned()
    }

    // ===== TOTP 活码 =====

    fn refresh_totp(&mut self, cx: &mut Context<Self>) {
        let secret = self.totp.read(cx).value().trim().to_string();
        self.totp_code = if secret.is_empty() {
            None
        } else {
            crate::screens::totp::code_now(&secret)
        };
        if self.totp_code.is_some() && self.totp_task.is_none() {
            let weak = cx.entity().downgrade();
            self.totp_task = Some(cx.spawn(async move |this, cx| loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                if this.update(cx, |this, cx| this.refresh_totp(cx)).is_err() {
                    break;
                }
            }));
        }
    }

    // ===== 动作 =====

    fn collect(&self, cx: &App) -> Result<EntryInput, String> {
        let title = self.title.read(cx).value().trim().to_string();
        if title.is_empty() {
            return Err("标题不能为空".into());
        }
        Ok(EntryInput {
            title,
            username: self.username.read(cx).value().trim().to_string(),
            password: self.password.read(cx).value().to_string(),
            url: self.url.read(cx).value().trim().to_string(),
            note: self.note.read(cx).value().to_string(),
            totp_secret: self.totp.read(cx).value().trim().to_string(),
            category: self.category.read(cx).selected().unwrap_or("").to_string(),
            tags: self.tags.read(cx).tags().to_vec(),
            favorite: false,
        })
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = match self.collect(cx) {
            Ok(i) => i,
            Err(e) => {
                toast(window, cx, Toast::Error, e);
                return;
            }
        };
        let result = {
            let mut v = self.state.vault.lock().unwrap();
            match &self.entry_id {
                None => commands::add_entry(&mut v.entries, input).map(|_| ()),
                Some(id) => commands::update_entry(&mut v.entries, id, input),
            }
        };
        match result {
            Ok(_) => {
                if let Err(e) = self.state.save_now() {
                    toast(window, cx, Toast::Error, format!("保存文件失败：{e}"));
                    return;
                }
                (self.on_saved)(window, cx);
                (self.on_close)(window, cx);
            }
            Err(e) => {
                toast(window, cx, Toast::Error, e.to_string());
            }
        }
    }

    fn delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.entry_id.clone() else { return };
        let this = cx.entity();
        confirm_dialog(
            &this,
            window,
            cx,
            "删除条目",
            "删除后进入回收站，可随时恢复。",
            ("删除", true),
            "取消",
            move |this, window, cx| {
                {
                    let mut v = this.state.vault.lock().unwrap();
                    if let Err(e) = commands::delete_entry(&mut v.entries, &id) {
                        toast(window, cx, Toast::Error, e.to_string());
                        return;
                    }
                }
                if let Err(e) = this.state.save_now() {
                    toast(window, cx, Toast::Error, format!("保存文件失败：{e}"));
                    return;
                }
                (this.on_saved)(window, cx);
                (this.on_close)(window, cx);
            },
        );
    }

    fn toggle_favorite(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.entry_id.clone() else { return };
        {
            let mut v = self.state.vault.lock().unwrap();
            if commands::toggle_favorite(&mut v.entries, &id).is_err() {
                return;
            }
        }
        let _ = self.state.save_now();
        cx.notify();
    }

    fn toggle_archive(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.entry_id.clone() else { return };
        {
            let mut v = self.state.vault.lock().unwrap();
            if commands::toggle_archive(&mut v.entries, &id).is_err() {
                return;
            }
        }
        let _ = self.state.save_now();
        cx.notify();
    }

    // ===== 渲染 =====

    fn field_row(
        &self,
        p: &Palette,
        label: &'static str,
        required: bool,
        input: impl IntoElement,
        copy_text: Option<String>,
        cx: &mut Context<Self>,
    ) -> Div {
        // 底部对齐：输入框外层 36 高（input_shell 32 + 上下 2px 内边距），右侧控件统一放进 36 高容器
        let mut row = div()
            .flex()
            .items_end()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(form_label(p, label, required))
                    .child(input),
            );
        if let Some(t) = copy_text {
            let copy_secs = if label == "密码" || label == "TOTP" { 20 } else { 0 };
            row = row.child(
                div().h(px(36.)).flex().items_center().child(
                    div()
                        .id(format!("copy-{label}"))
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(28.))
                        .rounded(px(RAD_SM))
                        .text_color(p.text_secondary)
                        .cursor_pointer()
                        .child(icon(IconName::Copy, 13.))
                        .hover(|s| s.bg(p.bg_elevated).text_color(p.primary))
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            cx.stop_propagation();
                            clipboard::copy(&t, copy_secs);
                            toast(window, cx, Toast::Success, "已复制");
                        }),
                ),
            );
        }
        row
    }

    fn gen_options(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let len = self.gen_length.read(cx).value() as i32;
        let chip = |id: &'static str,
                    label: &'static str,
                    on: bool,
                    toggle: fn(&mut EntryEditor),
                    cx: &mut Context<EntryEditor>| {
            div()
                .id(id)
                .px(px(10.))
                .py(px(5.))
                .rounded(px(RAD_SM))
                .border_1()
                .border_color(if on { p.primary_border } else { p.border_base })
                .bg(if on { p.primary_bg } else { p.bg_input })
                .text_size(px(12.))
                .text_color(if on { p.primary } else { p.text_secondary })
                .cursor_pointer()
                .hover(|s| s.border_color(p.primary_border))
                .child(text(label))
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    toggle(this);
                    // 至少保留一种字符集
                    if !(this.gen_lower || this.gen_upper || this.gen_digits || this.gen_symbols) {
                        this.gen_lower = true;
                    }
                    this.fill_password(window, cx);
                }))
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .rounded(px(RAD_LG))
            .border_1()
            .border_color(p.border_light)
            .bg(p.bg_input)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        text(format!("长度 {len}"))
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text_secondary),
                    )
                    .child(
                        text("拖动调整后自动重新生成")
                            .text_size(px(11.))
                            .text_color(p.text_tertiary),
                    ),
            )
            .child(slider_fill(&self.gen_length, "ed-gen-length"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(text("字符集").text_size(px(12.)).text_color(p.text_secondary))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(chip("ed-gen-lower", "小写 a–z", self.gen_lower, |t| t.gen_lower = !t.gen_lower, cx))
                            .child(chip("ed-gen-upper", "大写 A–Z", self.gen_upper, |t| t.gen_upper = !t.gen_upper, cx))
                            .child(chip("ed-gen-digits", "数字 0–9", self.gen_digits, |t| t.gen_digits = !t.gen_digits, cx))
                            .child(chip("ed-gen-symbols", "符号 !@#$", self.gen_symbols, |t| t.gen_symbols = !t.gen_symbols, cx)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(text("排除易混淆字符").text_size(px(12.)).text_color(p.text_secondary))
                            .child(text("避免 l I 1 O 0 混淆").text_size(px(11.)).text_color(p.text_tertiary)),
                    )
                    .child(switch(
                        p,
                        "ed-gen-ambiguous",
                        self.gen_ambiguous,
                        true,
                        false,
                        cb0(cx, |this, window, cx| {
                            this.gen_ambiguous = !this.gen_ambiguous;
                            this.fill_password(window, cx);
                        }),
                    )),
            )
    }

    fn totp_block(&self, p: &Palette) -> Div {
        match &self.totp_code {
            Some((code, remain)) => {
                let total = 30.0;
                let frac = (*remain as f32 / total).clamp(0.0, 1.0);
                let urgent = *remain <= 5;
                let color = if urgent { p.danger } else { p.primary };
                let code = code.clone();
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_3()
                    .rounded(px(RAD_MD))
                    .border_1()
                    .border_color(p.border_light)
                    .bg(p.bg_elevated)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                text(code.clone())
                                    .text_size(px(22.))
                                    .font_family(MONO)
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(color),
                            )
                            .child(
                                div()
                                    .id("totp-copy")
                                    .cursor_pointer()
                                    .child(text(format!("{remain}s")).text_size(px(12.)).text_color(p.text_secondary))
                                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                        cx.stop_propagation();
                                        clipboard::copy(&code, 30);
                                        toast(window, cx, Toast::Success, "已复制验证码");
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .h(px(3.))
                            .rounded(px(RAD_XS))
                            .bg(p.bg_input)
                            .child(div().w(px(200. * frac)).h_full().rounded(px(RAD_XS)).bg(color)),
                    )
            }
            None => div(),
        }
    }
}

impl EntryEditor {
    /// 密码二维码弹窗（含肩窥警示，对齐 Tauri 版）
    fn qr_overlay(&self, p: &Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.show_qr {
            return None;
        }
        let pw = self.password.read(cx).value().to_string();
        if pw.is_empty() {
            return None;
        }
        let card = shell_panel(p, false, p.bg_surface)
            .w(px(340.))
            .p(px(24.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .items_center()
                    .child(
                        text("密码二维码")
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary),
                    )
                    .child(crate::screens::settings::SettingsScreen::qr_view(p, &pw))
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap_2()
                            .child(icon(IconName::TriangleAlert, 14.).text_color(p.warning))
                            .child(
                                text("扫码即可获得明文密码，请确认周围无他人窥屏，用完即关。")
                                    .text_size(px(12.))
                                    .text_color(p.warning)
                                    .max_w(px(240.)),
                            ),
                    )
                    .child(
                        Button::new("qr-close", "关闭").on_click(cb0(cx, |this, _w, cx| {
                            this.show_qr = false;
                            cx.notify();
                        })),
                    ),
            );
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(hsla(0., 0., 0., 0.45))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.show_qr = false;
                    cx.notify();
                }))
                .child(
                    div()
                        .id("qr-modal-card")
                        .child(card)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                )
                .into_any_element(),
        )
    }
}

impl Render for EntryEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let detail = self.is_detail();
        let entry = self.entry(cx);
        let favorite = entry.as_ref().map(|e| e.favorite).unwrap_or(false);
        let archived = entry.as_ref().map(|e| e.archived).unwrap_or(false);

        let title_input = cx.new(|cx| TextInput::new(self.title.clone(), window, cx));
        let user_input = self.user_suggest.clone();
        let pass_input = cx.new(|cx| TextInput::new(self.password.clone(), window, cx).mask_toggle());
        let url_input = cx.new(|cx| TextInput::new(self.url.clone(), window, cx));
        let totp_input = cx.new(|cx| TextInput::new(self.totp.clone(), window, cx));
        let note_input = cx.new(|cx| TextareaInput::new(self.note.clone(), window, cx));

        let copy_user = detail.then(|| self.username.read(cx).value().to_string());
        let copy_pass = detail.then(|| self.password.read(cx).value().to_string());

        // 标题栏（详情模式带收藏 / 归档）
        let mut header = div().flex().items_center().justify_between().child(
            text(if detail { "条目详情" } else { "新建条目" })
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary),
        );
        if detail {
            header = header.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("ed-fav")
                            .cursor_pointer()
                            .child(icon(if favorite { IconName::Star } else { IconName::Star }, 16.).text_color(if favorite { p.warning } else { p.text_tertiary }))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.toggle_favorite(cx))),
                    )
                    .child(
                        div()
                            .id("ed-arch")
                            .cursor_pointer()
                            .child(icon(IconName::Inbox, 16.).text_color(if archived { p.primary } else { p.text_tertiary }))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.toggle_archive(cx))),
                    )
                    .child(
                        div()
                            .id("ed-qr")
                            .cursor_pointer()
                            .child(icon(IconName::QrCode, 16.).text_color(p.text_tertiary))
                            .tooltip(move |window, cx| Tooltip::new("密码二维码").build(window, cx))
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.show_qr = true;
                                cx.notify();
                            })),
                    ),
            );
        }

        // 保存 / 取消 / 删除
        let mut footer = div().flex().justify_between().pt_2();
        if detail {
            footer = footer.child(
                Button::new("ed-del", "删除").kind(BtnKind::Danger).on_click(cb0(cx, |this, window, cx| {
                    this.delete(window, cx);
                })),
            );
        } else {
            footer = footer.child(div());
        }
        footer = footer.child(
            div()
                .flex()
                .gap_2()
                .child(Button::new("ed-cancel", "取消").on_click(self.on_close.clone()))
                .child(Button::new("ed-save", "保存").primary().on_click(cb0(cx, |this, window, cx| {
                    this.save(window, cx);
                }))),
        );

        let body = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.field_row(&p, "标题", true, title_input, None, cx))
            .child(self.field_row(&p, "用户名", false, user_input, copy_user, cx))
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap_2()
                    .child(div().flex_1().min_w_0().child(self.field_row(&p, "密码", false, pass_input, copy_pass, cx)))
                    .child(
                        div().h(px(36.)).flex().items_center().gap_1()
                            .child(
                                Button::new("ed-gen", "生成")
                                    .icon(IconName::Sparkles)
                                    .height(36.)
                                    .on_click(cb0(cx, |this, window, cx| {
                                        this.fill_password(window, cx);
                                    })),
                            )
                            .child(
                                div()
                                    .id("ed-gen-opts")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(36.))
                                    .rounded(px(RAD_MD))
                                    .border_1()
                                    .border_color(if self.gen_open { p.primary_border } else { p.border_base })
                                    .bg(if self.gen_open { p.primary_bg } else { p.bg_input })
                                    .text_color(if self.gen_open { p.primary } else { p.text_secondary })
                                    .cursor_pointer()
                                    .hover(|s| s.bg(p.bg_elevated).text_color(p.text_primary))
                                    .child(icon(IconName::SlidersHorizontal, 14.))
                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.gen_open = !this.gen_open;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .children(self.gen_open.then(|| self.gen_options(&p, cx)))
            .child(self.field_row(&p, "网址", false, url_input, None, cx))
            .child(form_label(&p, "分类", false))
            .child(single_select(&self.category, "ed-cat"))
            .child(form_label(&p, "TOTP 密钥", false))
            .child(totp_input)
            .children(detail.then(|| self.totp_block(&p)))
            .child(form_label(&p, "标签", false))
            .child(self.tags.clone())
            .child(form_label(&p, "备注", false))
            .child(note_input);

        // 表单区可滚动（小窗口下也能滚到「保存」）；头部与底部按钮固定
        let form = div()
            .id("entry-form-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_3()
            .child(body);

        // 右侧抽屉：遮罩点按关闭，面板右贴边全高（对齐 Tauri 版 Drawer）
        let on_close = self.on_close.clone();
        div()
            .id("entry-drawer-overlay")
            .absolute()
            .inset_0()
            .flex()
            .justify_end()
            .child(
                div()
                    .id("entry-drawer-scrim")
                    .absolute()
                    .inset_0()
                    .bg(hsla(0., 0., 0., 0.35))
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        on_close(window, cx);
                    }),
            )
            .child(
                div()
                    .id("entry-drawer-panel")
                    .w(px(if detail { 520. } else { 480. }))
                    .h_full()
                    .flex_none()
                    .child(
                        shell_panel(&p, false, p.bg_surface)
                            .w_full()
                            .h_full()
                            .p(px(24.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .h_full()
                                    .min_h_0()
                                    .child(header)
                                    .child(form)
                                    .child(footer),
                            ),
                    )
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
            )
            .children(self.qr_overlay(&p, cx))
    }
}
