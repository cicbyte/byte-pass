//! flag_list —— 收藏夹 / 归档（同一骨架，两种过滤）。

use std::rc::Rc;
use std::sync::Arc;

use byte_pass_core::commands;
use byte_pass_core::model::Entry;
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::clipboard;
use crate::events::AppEvent;
use crate::screens::entry_form::EntryEditor;
use crate::state::AppState;
use crate::style::*;
use crate::widgets::form::*;
use crate::widgets::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FlagKind {
    Favorites,
    Archive,
}

pub struct FlagListScreen {
    state: Arc<AppState>,
    kind: FlagKind,
    search: Entity<InputState>,
    editor: Option<Entity<EntryEditor>>,
    subs: Vec<Subscription>,
}

impl EventEmitter<AppEvent> for FlagListScreen {}

impl FlagListScreen {
    pub fn new(state: Arc<AppState>, kind: FlagKind, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索…"));
        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(&search, window, |this, _, _ev: &InputEvent, _window, cx| {
            cx.notify();
        }));
        Self { state, kind, search, editor: None, subs }
    }

    fn entries(&self, cx: &App) -> Vec<Entry> {
        let v = self.state.vault.lock().unwrap();
        let kw = self.search.read(cx).value().trim().to_lowercase();
        let mut items: Vec<Entry> = v
            .entries
            .iter()
            .filter(|e| match self.kind {
                FlagKind::Favorites => e.favorite && !e.deleted && !e.archived,
                FlagKind::Archive => e.archived && !e.deleted,
            })
            .filter(|e| {
                kw.is_empty()
                    || e.title.to_lowercase().contains(&kw)
                    || e.username.to_lowercase().contains(&kw)
                    || e.url.to_lowercase().contains(&kw)
            })
            .cloned()
            .collect();
        items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        items
    }

    fn open_editor(&mut self, entry: Entry, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.state.clone();
        let weak = cx.entity().downgrade();
        let on_saved: Rc<dyn Fn(&mut Window, &mut App)> = Rc::new(move |_window, cx| {
            weak.update(cx, |_, cx| cx.notify()).ok();
        });
        let weak2 = cx.entity().downgrade();
        let on_close: Rc<dyn Fn(&mut Window, &mut App)> = Rc::new(move |_window, cx| {
            weak2.update(cx, |this, cx| {
                this.editor = None;
                cx.notify();
            })
            .ok();
        });
        self.editor = Some(cx.new(|cx| EntryEditor::detail(state, entry, on_saved, on_close, window, cx)));
        cx.notify();
    }

    /// 收藏夹：取消收藏；归档：移出归档
    fn unflag(&mut self, id: &str, cx: &mut Context<Self>) {
        {
            let mut v = self.state.vault.lock().unwrap();
            let _ = match self.kind {
                FlagKind::Favorites => commands::toggle_favorite(&mut v.entries, id),
                FlagKind::Archive => commands::toggle_archive(&mut v.entries, id),
            };
        }
        let _ = self.state.save_now();
        cx.notify();
    }

    fn row(&self, p: &Palette, ix: usize, e: &Entry, cx: &mut Context<Self>) -> impl IntoElement {
        let e2 = e.clone();
        let id = e.id.clone();
        let user = e.username.clone();
        let pass = e.password.clone();
        let (unflag_icon, unflag_tip) = match self.kind {
            FlagKind::Favorites => (IconName::Star, "取消收藏"),
            FlagKind::Archive => (IconName::Inbox, "移出归档"),
        };
        div()
            .id(format!("flag-row-{ix}"))
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .h(px(48.))
            .rounded(px(RAD_MD))
            .border_1()
            .border_color(p.border_light)
            .bg(p.bg_elevated)
            .cursor_pointer()
            .child(icon(IconName::KeyRound, 15.).text_color(p.text_tertiary))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(text(e.title.clone()).text_size(px(13.)).text_color(p.text_primary))
                    .when(!e.username.is_empty(), |d| {
                        d.child(ellipsis(e.username.clone()).text_size(px(11.)).text_color(p.text_secondary))
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .id(format!("flag-un-{ix}"))
                            .cursor_pointer()
                            .child(icon(unflag_icon, 14.).text_color(p.warning))
                            .hover(|s| s.bg(p.hover))
                            .on_mouse_down(MouseButton::Left, cx.listener({
                                let id = id.clone();
                                move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.unflag(&id, cx);
                                }
                            })),
                    )
                    .child(
                        div()
                            .id(format!("flag-cu-{ix}"))
                            .cursor_pointer()
                            .child(icon(IconName::User, 13.).text_color(p.text_disabled))
                            .hover(|s| s.text_color(p.primary))
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                clipboard::copy(&user, 20);
                                toast(window, cx, Toast::Success, "已复制用户名");
                            }),
                    )
                    .child(
                        div()
                            .id(format!("flag-cp-{ix}"))
                            .cursor_pointer()
                            .child(icon(IconName::KeyRound, 13.).text_color(p.text_disabled))
                            .hover(|s| s.text_color(p.primary))
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                clipboard::copy(&pass, 20);
                                toast(window, cx, Toast::Success, "已复制密码");
                            }),
                    ),
            )
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.open_editor(e2.clone(), window, cx);
            }))
            .tooltip(move |window, cx| Tooltip::new(unflag_tip).build(window, cx))
    }
}

impl Render for FlagListScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let entries = self.entries(cx);
        let title = match self.kind {
            FlagKind::Favorites => "收藏夹",
            FlagKind::Archive => "归档",
        };
        let mut list = div().flex().flex_col().gap_2();
        if entries.is_empty() {
            let kw = self.search.read(cx).value().trim().to_string();
            list = if !kw.is_empty() {
                list.child(empty_state_act(
                    &p,
                    "flag-none",
                    Some(IconName::Search),
                    "没有匹配的条目",
                    Some(format!("「{kw}」换个关键词试试")),
                    ("清空搜索", cb0(cx, |this, window, cx| {
                        this.search.update(cx, |s, cx| s.set_value("", window, cx));
                        cx.notify();
                    })),
                    cx,
                ))
            } else {
                let (ic, label, hint) = match self.kind {
                    FlagKind::Favorites => (
                        IconName::Star,
                        "还没有收藏",
                        "常用的账号点一下星标，就会固定到这里",
                    ),
                    FlagKind::Archive => (
                        IconName::Inbox,
                        "没有归档的条目",
                        "不常用的账号可以归档，让列表保持清爽",
                    ),
                };
                list.child(empty_state_act(
                    &p,
                    "flag-empty",
                    Some(ic),
                    label,
                    Some(hint.to_string()),
                    ("去密码列表", cb0(cx, |_this, _window, cx| {
                        cx.emit(AppEvent::Navigate(crate::route::Route::List));
                    })),
                    cx,
                ))
            };
        } else {
            for (ix, e) in entries.iter().enumerate() {
                list = list.child(self.row(&p, ix, e, cx));
            }
        }
        div()
            .id("flag-page")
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
                        text(title)
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary),
                    )
                    .child(text(format!("{}", entries.len())).text_size(px(12.)).text_color(p.text_tertiary))
                    .child(div().flex_1())
                    .child(
                        div().w(px(240.)).child(cx.new(|cx| TextInput::new(self.search.clone(), window, cx))),
                    ),
            )
            .child(div().id("flag-scroll").flex_1().min_h_0().overflow_y_scroll().child(list))
            .children(self.editor.clone())
    }
}
