//! trash —— 回收站（软删除条目的恢复 / 彻底删除 / 清空）。

use std::sync::Arc;

use byte_pass_core::commands;
use byte_pass_core::model::Entry;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::clipboard;
use crate::events::AppEvent;
use crate::state::AppState;
use crate::style::*;
use crate::widgets::form::*;
use crate::widgets::*;

pub struct TrashScreen {
    state: Arc<AppState>,
    search: Entity<InputState>,
}

impl EventEmitter<AppEvent> for TrashScreen {}

impl TrashScreen {
    pub fn new(state: Arc<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索标题 / 用户名 / 网址…"));
        cx.subscribe_in(&search, window, |this, _, _ev: &InputEvent, _window, cx| {
            cx.notify();
        })
        .detach();
        Self { state, search }
    }

    fn entries(&self, cx: &App) -> Vec<Entry> {
        let v = self.state.vault.lock().unwrap();
        let kw = self.search.read(cx).value().trim().to_lowercase();
        let mut items: Vec<Entry> = commands::list_trash(&v.entries)
            .into_iter()
            .filter(|e| {
                kw.is_empty()
                    || e.title.to_lowercase().contains(&kw)
                    || e.username.to_lowercase().contains(&kw)
                    || e.url.to_lowercase().contains(&kw)
            })
            .collect();
        items.sort_by(|a, b| b.deleted_at.unwrap_or(0).cmp(&a.deleted_at.unwrap_or(0)));
        items
    }

    fn restore(&mut self, id: &str, cx: &mut Context<Self>) {
        {
            let mut v = self.state.vault.lock().unwrap();
            if commands::restore_entry(&mut v.entries, id).is_err() {
                return;
            }
        }
        let _ = self.state.save_now();
        cx.notify();
    }

    fn purge(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let id = id.to_string();
        let this = cx.entity();
        confirm_dialog(
            &this,
            window,
            cx,
            "彻底删除",
            "彻底删除后无法恢复，确定继续？",
            ("彻底删除", true),
            "取消",
            move |this, _window, cx| {
                {
                    let mut v = this.state.vault.lock().unwrap();
                    if commands::purge_entry(&mut v.entries, &id).is_err() {
                        return;
                    }
                }
                let _ = this.state.save_now();
                cx.notify();
            },
        );
    }

    fn empty_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let n = self.entries(cx).len();
        let this = cx.entity();
        confirm_dialog(
            &this,
            window,
            cx,
            "清空回收站",
            format!("将彻底删除回收站中的 {n} 个条目，无法恢复。"),
            ("清空", true),
            "取消",
            move |this, _window, cx| {
                {
                    let mut v = this.state.vault.lock().unwrap();
                    commands::empty_trash(&mut v.entries);
                }
                let _ = this.state.save_now();
                cx.notify();
            },
        );
    }

    fn fmt_deleted_at(ts: i64) -> String {
        // Unix 秒 → 简单本地化字符串（不引额外时间库）
        let dt = chrono::DateTime::from_timestamp(ts, 0);
        match dt {
            Some(d) => d.format("%Y-%m-%d %H:%M").to_string(),
            None => String::new(),
        }
    }

    fn row(&self, p: &Palette, ix: usize, e: &Entry, cx: &mut Context<Self>) -> impl IntoElement {
        let id = e.id.clone();
        let pass = e.password.clone();
        let when = Self::fmt_deleted_at(e.deleted_at.unwrap_or(0));
        div()
            .id(format!("trash-{ix}"))
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .h(px(48.))
            .rounded(px(RAD_MD))
            .border_1()
            .border_color(p.border_light)
            .bg(p.bg_elevated)
            .child(icon(IconName::Trash, 14.).text_color(p.text_disabled))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(text(e.title.clone()).text_size(px(13.)).text_color(p.text_primary))
                    .child(
                        text(format!("{} · 删除于 {when}", e.username))
                            .text_size(px(11.))
                            .text_color(p.text_tertiary),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .id(format!("trash-restore-{ix}"))
                            .cursor_pointer()
                            .child(icon(IconName::RotateCcw, 14.).text_color(p.success))
                            .hover(|s| s.bg(p.hover))
                            .tooltip(move |window, cx| Tooltip::new("恢复").build(window, cx))
                            .on_mouse_down(MouseButton::Left, cx.listener({
                                let id = id.clone();
                                move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.restore(&id, cx);
                                }
                            })),
                    )
                    .child(
                        div()
                            .id(format!("trash-copy-{ix}"))
                            .cursor_pointer()
                            .child(icon(IconName::Copy, 13.).text_color(p.text_disabled))
                            .hover(|s| s.text_color(p.primary))
                            .tooltip(move |window, cx| Tooltip::new("复制密码").build(window, cx))
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                clipboard::copy(&pass, 20);
                                toast(window, cx, Toast::Success, "已复制密码");
                            }),
                    )
                    .child(
                        div()
                            .id(format!("trash-purge-{ix}"))
                            .cursor_pointer()
                            .child(icon(IconName::X, 13.).text_color(p.danger))
                            .hover(|s| s.bg(p.danger))
                            .tooltip(move |window, cx| Tooltip::new("彻底删除").build(window, cx))
                            .on_mouse_down(MouseButton::Left, cx.listener({
                                let id = id.clone();
                                move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.purge(&id, window, cx);
                                }
                            })),
                    ),
            )
    }
}

impl Render for TrashScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let entries = self.entries(cx);
        let n = entries.len();
        let mut list = div().flex().flex_col().gap_2();
        if n == 0 {
            list = list.child(empty_state_act(
                &p,
                "trash-empty",
                Some(IconName::Trash),
                "回收站是空的",
                Some("删除的条目会先放在这里，可以恢复".to_string()),
                ("去密码列表", cb0(cx, |_this, _window, cx| {
                    cx.emit(AppEvent::Navigate(crate::route::Route::List));
                })),
                cx,
            ));
        } else {
            for (ix, e) in entries.iter().enumerate() {
                list = list.child(self.row(&p, ix, e, cx));
            }
        }
        div()
            .id("trash-page")
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        text("回收站")
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary),
                    )
                    .child(tag(&p, "trash-count", format!("{n}"), true))
                    .child(div().flex_1())
                    .child(
                        div().w(px(240.)).child(cx.new(|cx| TextInput::new(self.search.clone(), window, cx))),
                    )
                    .when(n > 0, |d| {
                        d.child(
                            Button::new("btn-empty", "清空回收站")
                                .kind(BtnKind::Danger)
                                .small()
                                .on_click(cb0(cx, |this, window, cx| this.empty_all(window, cx))),
                        )
                    }),
            )
            .child(list)
    }
}
