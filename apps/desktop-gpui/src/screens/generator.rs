//! generator —— 工具箱：密码生成器 + TOTP 验证码（工具以弹窗打开）。

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use byte_pass_core::commands;
use byte_pass_core::model::{Entry, PasswordOptions};
use gpui_kit::assets::IconName;
use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::clipboard;
use crate::events::AppEvent;
use crate::state::AppState;
use crate::style::*;
use crate::widgets::form::*;
use crate::widgets::slider::{slider_fill, SliderState};
use crate::widgets::*;

// ===== 工具箱页 =====

pub struct ToolsScreen {
    state: Arc<AppState>,
}

impl EventEmitter<AppEvent> for ToolsScreen {}

impl ToolsScreen {
    pub fn new(state: Arc<AppState>, _window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self { state }
    }

    fn open_generator(&self, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.new(|cx| GeneratorTool::new(window, cx));
        open_modal(window, cx, view, 560.);
    }

    fn open_totp(&self, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.state.clone();
        let view = cx.new(|cx| TotpTool::new(state, window, cx));
        open_modal(window, cx, view, 560.);
    }
}

impl Render for ToolsScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let tool_card = |p: &Palette,
                        id: &'static str,
                        icon_name: IconName,
                        title: &'static str,
                        desc: &'static str,
                        on_click: Rc<dyn Fn(&mut Window, &mut App)>| {
            div()
                .id(id)
                .w(px(240.))
                .flex()
                .flex_col()
                .gap_2()
                .p_5()
                .rounded(px(RAD_LG))
                .border_1()
                .border_color(p.border_light)
                .bg(p.bg_elevated)
                .cursor_pointer()
                .hover(|s| s.border_color(p.primary_border))
                .child(
                    div()
                        .size(px(36.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(RAD_MD))
                        .bg(p.primary_bg)
                        .child(icon(icon_name, 18.).text_color(p.primary)),
                )
                .child(text(title).text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(p.text_primary))
                .child(text(desc).text_size(px(12.)).text_color(p.text_secondary))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    on_click(window, cx);
                })
        };
        div()
            .id("tools-page")
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_5()
            .child(
                text("工具箱")
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_primary),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_3()
                    .child(tool_card(
                        &p,
                        "tool-gen",
                        IconName::KeyRound,
                        "密码生成器",
                        "生成强密码 / 口令，一键复制",
                        cb0(cx, |this, window, cx| this.open_generator(window, cx)),
                    ))
                    .child(tool_card(
                        &p,
                        "tool-totp",
                        IconName::ShieldCheck,
                        "TOTP 验证码",
                        "查看所有条目的动态验证码",
                        cb0(cx, |this, window, cx| this.open_totp(window, cx)),
                    )),
            )
    }
}

// ===== 密码生成器 =====

pub struct GeneratorTool {
    /// false = 密码模式；true = 口令模式
    passphrase_mode: bool,
    length: Entity<SliderState>,
    words: Entity<SliderState>,
    lower: bool,
    upper: bool,
    digits: bool,
    symbols: bool,
    separator: String,
    result: String,
}

impl GeneratorTool {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let length = cx.new(|_| SliderState::new(8., 64., 1., 20.));
        let words = cx.new(|_| SliderState::new(3., 8., 1., 4.));
        let mut this = Self {
            passphrase_mode: false,
            length,
            words,
            lower: true,
            upper: true,
            digits: true,
            symbols: true,
            separator: "-".into(),
            result: String::new(),
        };
        this.regenerate(cx);
        this
    }

    fn regenerate(&mut self, cx: &App) {
        self.result = if self.passphrase_mode {
            let n = self.words.read(cx).value() as usize;
            commands::generate_passphrase(n, &self.separator)
        } else {
            let opts = PasswordOptions {
                length: self.length.read(cx).value() as usize,
                use_lowercase: self.lower,
                use_uppercase: self.upper,
                use_digits: self.digits,
                use_symbols: self.symbols,
                exclude_ambiguous: false,
            };
            commands::generate_password(&opts)
        };
    }

    fn charset_chip(&self, p: &Palette, id: &'static str, label: &'static str, on: bool, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id(id)
            .px(px(12.))
            .py(px(5.))
            .rounded(px(RAD_SM))
            .border_1()
            .border_color(if on { p.primary_border } else { p.border_light })
            .bg(if on { p.primary_bg } else { p.bg_input })
            .text_size(px(12.))
            .text_color(if on { p.primary } else { p.text_secondary })
            .cursor_pointer()
            .child(text(label))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                match id {
                    "g-lower" => this.lower = !this.lower,
                    "g-upper" => this.upper = !this.upper,
                    "g-digits" => this.digits = !this.digits,
                    "g-symbols" => this.symbols = !this.symbols,
                    _ => {}
                }
                // 至少保留一种字符集
                if !(this.lower || this.upper || this.digits || this.symbols) {
                    this.lower = true;
                }
                this.regenerate(cx);
                cx.notify();
            }))
    }
}

impl Render for GeneratorTool {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let result = self.result.clone();
        let (strength_label, strength_ok) = byte_pass_core::crypto::check_password_strength(&result);

        let mode_tabs = div()
            .flex()
            .gap_2()
            .child(
                Button::new("g-tab-pw", "密码")
                    .when(!self.passphrase_mode, |b| b.primary())
                    .on_click(cb0(cx, |this, _w, cx| {
                        this.passphrase_mode = false;
                        this.regenerate(cx);
                        cx.notify();
                    })),
            )
            .child(
                Button::new("g-tab-pp", "口令")
                    .when(self.passphrase_mode, |b| b.primary())
                    .on_click(cb0(cx, |this, _w, cx| {
                        this.passphrase_mode = true;
                        this.regenerate(cx);
                        cx.notify();
                    })),
            );

        let mut opts = div().flex().flex_col().gap_3();
        if self.passphrase_mode {
            let n = self.words.read(cx).value() as i32;
            opts = opts
                .child(form_label(&p, format!("词数：{n}"), false))
                .child(slider_fill(&self.words, "g-words"))
                .child(form_label(&p, "分隔符", false))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .children(["-", ".", "_", " "].map(|sep| {
                            let on = self.separator == sep;
                            let label = if sep == " " { "空格" } else { sep };
                            div()
                                .id(format!("g-sep-{sep}"))
                                .px(px(12.))
                                .py(px(5.))
                                .rounded(px(RAD_SM))
                                .border_1()
                                .border_color(if on { p.primary_border } else { p.border_light })
                                .bg(if on { p.primary_bg } else { p.bg_input })
                                .text_size(px(12.))
                                .text_color(if on { p.primary } else { p.text_secondary })
                                .cursor_pointer()
                                .child(text(label))
                                .on_mouse_down(MouseButton::Left, {
                                    let sep = sep.to_string();
                                    cx.listener(move |this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.separator = sep.clone();
                                        this.regenerate(cx);
                                        cx.notify();
                                    })
                                })
                        })),
                );
        } else {
            let len = self.length.read(cx).value() as i32;
            opts = opts
                .child(form_label(&p, format!("长度：{len}"), false))
                .child(slider_fill(&self.length, "g-len"))
                .child(form_label(&p, "字符集", false))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(self.charset_chip(&p, "g-lower", "小写", self.lower, cx))
                        .child(self.charset_chip(&p, "g-upper", "大写", self.upper, cx))
                        .child(self.charset_chip(&p, "g-digits", "数字", self.digits, cx))
                        .child(self.charset_chip(&p, "g-symbols", "符号", self.symbols, cx)),
                );
        }

        let copy_text = result.clone();
        shell_panel(&p, false, p.bg_surface)
            .p(px(24.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                text("密码生成器")
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_primary),
                            )
                            .child(mode_tabs),
                    )
                    // 结果区
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .p_3()
                            .rounded(px(RAD_MD))
                            .border_1()
                            .border_color(p.border_light)
                            .bg(p.bg_input)
                            .child(
                                text(result)
                                    .flex_1()
                                    .text_size(px(16.))
                                    .font_family(MONO)
                                    .text_color(p.text_primary),
                            )
                            .child(
                                div()
                                    .id("g-copy")
                                    .cursor_pointer()
                                    .child(icon(IconName::Copy, 15.).text_color(p.text_secondary))
                                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                        cx.stop_propagation();
                                        clipboard::copy(&copy_text, 20);
                                        toast(window, cx, Toast::Success, "已复制（20 秒后清除）");
                                    }),
                            )
                            .child(
                                div()
                                    .id("g-regen")
                                    .cursor_pointer()
                                    .child(icon(IconName::RotateCcw, 15.).text_color(p.text_secondary))
                                    .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.regenerate(cx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(text("强度").text_size(px(11.)).text_color(p.text_tertiary))
                            .child(
                                text(strength_label)
                                    .text_size(px(11.))
                                    .text_color(if strength_ok { p.success } else { p.danger }),
                            ),
                    )
                    .child(opts)
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .child(Button::new("g-close", "关闭").on_click(Rc::new(|window, cx| {
                                window.close_dialog(cx);
                            }))),
                    ),
            )
    }
}

// ===== TOTP 验证码 =====

struct TotpRow {
    title: String,
    username: String,
    code: String,
    remain: u64,
}

pub struct TotpTool {
    state: Arc<AppState>,
    rows: Vec<TotpRow>,
    _task: Option<Task<()>>,
}

impl TotpTool {
    pub fn new(state: Arc<AppState>, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut this = Self { state, rows: Vec::new(), _task: None };
        this.refresh(cx);
        this._task = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            if this.update(cx, |this, cx| this.refresh(cx)).is_err() {
                break;
            }
        }));
        this
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let entries: Vec<Entry> = {
            let v = self.state.vault.lock().unwrap();
            v.entries
                .iter()
                .filter(|e| !e.deleted && !e.archived && !e.totp_secret.is_empty())
                .cloned()
                .collect()
        };
        self.rows = entries
            .iter()
            .filter_map(|e| {
                let (code, remain) = crate::screens::totp::code_now(&e.totp_secret)?;
                Some(TotpRow {
                    title: e.title.clone(),
                    username: e.username.clone(),
                    code,
                    remain,
                })
            })
            .collect();
        cx.notify();
    }
}

impl Render for TotpTool {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let mut list = div().flex().flex_col().gap_2();
        if self.rows.is_empty() {
            list = list.child(empty_state(
                &p,
                "totp-empty",
                Some(IconName::ShieldCheck),
                "还没有配置 TOTP 的条目",
                Some("在条目里填入 Base32 密钥或 otpauth:// URI，验证码会集中显示在这里".to_string()),
                cx,
            ));
        }
        for row in &self.rows {
            let code = row.code.clone();
            let frac = (row.remain as f32 / 30.0).clamp(0.0, 1.0);
            let urgent = row.remain <= 5;
            let color = if urgent { p.danger } else { p.primary };
            list = list.child(
                div()
                    .id(format!("totp-{}", row.title))
                    .flex()
                    .items_center()
                    .gap_3()
                    .p_3()
                    .rounded(px(RAD_MD))
                    .border_1()
                    .border_color(p.border_light)
                    .bg(p.bg_elevated)
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(text(row.title.clone()).text_size(px(13.)).text_color(p.text_primary))
                            .when(!row.username.is_empty(), |d| {
                                d.child(text(row.username.clone()).text_size(px(11.)).text_color(p.text_tertiary))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .gap_1()
                            .child(
                                div()
                                    .id(format!("totp-copy-{}", row.title))
                                    .cursor_pointer()
                                    .child(
                                        text(row.code.clone())
                                            .text_size(px(18.))
                                            .font_family(MONO)
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(color),
                                    )
                                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                        cx.stop_propagation();
                                        clipboard::copy(&code, 30);
                                        toast(window, cx, Toast::Success, "已复制验证码");
                                    }),
                            )
                            .child(
                                div()
                                    .w(px(72.))
                                    .h(px(3.))
                                    .rounded(px(RAD_XS))
                                    .bg(p.bg_input)
                                    .child(div().w(px(72. * frac)).h_full().rounded(px(RAD_XS)).bg(color)),
                            )
                            .child(text(format!("{}s", row.remain)).text_size(px(10.)).text_color(p.text_tertiary)),
                    ),
            );
        }

        shell_panel(&p, false, p.bg_surface)
            .p(px(24.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                text("TOTP 验证码")
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_primary),
                            )
                            .child(Button::new("totp-close", "关闭").on_click(Rc::new(|window, cx| {
                                window.close_dialog(cx);
                            }))),
                    )
                    .child(list),
            )
    }
}
