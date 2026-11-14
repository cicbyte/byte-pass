//! suggestions —— 带「常用资料」前缀联想的单行输入框。
//!
//! 聚焦输入时把保险库里的常用资料（邮箱 / 手机 / 用户名 / 姓名 / 地址等）按当前内容做
//! 大小写不敏感的前缀匹配，用窗口级 deferred 浮层贴在输入框下方；点选即填入并保持焦点。

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use byte_pass_core::commands;
use byte_pass_core::model::{CommonField, common_kind_label};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::state::AppState;
use crate::style::*;
use crate::widgets::form::tag;
use crate::widgets::{TextInput, ellipsis, icon, popover_below, text, track_bounds};

const MAX_ROWS: usize = 8;

fn kind_icon(kind: &str) -> IconName {
    match kind {
        "email" => IconName::AtSign,
        "phone" => IconName::Smartphone,
        "address" => IconName::MapPin,
        "name" => IconName::Contact,
        "username" => IconName::UserRound,
        _ => IconName::IdCard,
    }
}

pub struct PrefixSuggest {
    vault: Arc<AppState>,
    state: Entity<InputState>,
    input: Entity<TextInput>,
    focus: bool,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// 刚点选的值：输入框仍等于它时收起联想，继续输入/修改后恢复
    suppressed: Option<String>,
    _sub: Subscription,
}

impl PrefixSuggest {
    pub fn new(
        vault: Arc<AppState>,
        state: Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| TextInput::new(state.clone(), window, cx));
        let sub = cx.subscribe_in(&state, window, |this, _, ev: &InputEvent, _, cx| {
            match ev {
                InputEvent::Focus => this.focus = true,
                InputEvent::Blur => this.focus = false,
                InputEvent::Change => {}
                _ => return,
            }
            cx.notify();
        });
        Self {
            vault,
            state,
            input,
            focus: false,
            bounds: Rc::new(Cell::new(None)),
            suppressed: None,
            _sub: sub,
        }
    }

    fn pick(&mut self, value: String, window: &mut Window, cx: &mut Context<Self>) {
        let v = value.clone();
        self.state.update(cx, |s, cx| {
            s.set_value(v, window, cx);
            s.focus(window, cx);
        });
        self.suppressed = Some(value);
        self.focus = true;
        cx.notify();
    }

    fn matches(&self, current: &str) -> Vec<CommonField> {
        let Ok(v) = self.vault.vault.lock() else {
            return Vec::new();
        };
        let mut found = commands::match_common_fields_prefix(&v.common_fields, current, MAX_ROWS + 1);
        // 当前内容已经完整等于某条资料时不再把它自己列在下面
        found.retain(|f| !f.value.eq_ignore_ascii_case(current.trim()));
        found.truncate(MAX_ROWS);
        found
    }

    fn suggestion_layer(&self, p: &Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.focus {
            return None;
        }
        let b = self.bounds.get()?;
        let current = self.state.read(cx).value().to_string();
        if self.suppressed.as_deref() == Some(current.as_str()) {
            return None;
        }
        let found = self.matches(&current);
        if found.is_empty() {
            return None;
        }
        let anchor = Bounds {
            origin: point(b.origin.x, b.bottom() + px(4.)),
            size: size(b.size.width, px(0.)),
        };
        let mut menu = div()
            .id("prefix-suggest-menu")
            .w(b.size.width)
            .py(px(4.))
            .rounded(px(RAD_MD))
            .border_1()
            .border_color(p.border_light)
            .bg(p.bg_elevated)
            .shadow(p.shadow_md());
        for f in found {
            let value = f.value.clone();
            let label = f.label.clone();
            menu = menu.child(
                div()
                    .id(SharedString::from(format!("prefix-suggest-{}", f.id)))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px(px(10.))
                    .py(px(6.))
                    .cursor_pointer()
                    .hover(|s| s.bg(p.hover))
                    .child(icon(kind_icon(&f.kind), 12.).text_color(p.text_tertiary))
                    .child(
                        ellipsis(f.value.clone())
                            .text_size(px(13.))
                            .text_color(p.text_primary),
                    )
                    .when(!label.is_empty(), |d| {
                        d.child(
                            text(label)
                                .flex_none()
                                .text_size(px(11.))
                                .text_color(p.text_tertiary),
                        )
                    })
                    .child(tag(
                        p,
                        SharedString::from(format!("prefix-kind-{}", f.id)),
                        common_kind_label(&f.kind),
                        true,
                    ))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.pick(value.clone(), window, cx);
                    })),
            );
        }
        Some(popover_below(anchor, menu))
    }
}

impl Render for PrefixSuggest {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let layer = self.suggestion_layer(&p, cx);
        div()
            .w_full()
            .on_children_prepainted(track_bounds(&self.bounds))
            .child(self.input.clone())
            .children(layer)
    }
}
