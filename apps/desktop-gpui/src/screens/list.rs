//! list —— 密码列表（分类边栏 + 搜索 + 条目卡片 + 详情 / 新建）。
//!
//! 对齐 views/list/index.vue：左侧分类菜单（含计数），右侧搜索 + 卡片列表；
//! 卡片上快捷收藏 / 复制用户名 / 复制密码，点击开详情（EntryEditor）。

use std::rc::Rc;
use std::sync::Arc;

use byte_pass_core::commands;
use byte_pass_core::model::{Entry, SearchQuery};
use gpui_kit::assets::IconName;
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

pub struct ListScreen {
    state: Arc<AppState>,
    search: Entity<InputState>,
    category: Option<String>,
    /// 卡片 / 列表视图
    card_view: bool,
    hover_card: Option<usize>,
    /// 右侧抽屉：新建 / 详情
    editor: Option<Entity<EntryEditor>>,
    subs: Vec<Subscription>,
}

impl EventEmitter<AppEvent> for ListScreen {}

impl ListScreen {
    pub fn new(state: Arc<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索标题 / 用户名 / 网址 / 备注…"));
        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(&search, window, |this, _, _ev: &InputEvent, _window, cx| {
            cx.notify();
        }));
        Self {
            state,
            search,
            category: None,
            card_view: true,
            hover_card: None,
            editor: None,
            subs,
        }
    }

    fn entries(&self, cx: &App) -> (Vec<Entry>, Vec<(String, usize)>) {
        let v = self.state.vault.lock().unwrap();
        let keyword = self.search.read(cx).value().trim().to_string();
        let query = SearchQuery {
            keyword,
            category: self.category.clone(),
            include_archived: false,
        };
        let items = commands::search_entries(&v.entries, &query);
        let mut counts: Vec<(String, usize)> = Vec::new();
        for c in commands::get_all_categories(&v.categories, &v.entries) {
            let n = v
                .entries
                .iter()
                .filter(|e| !e.deleted && !e.archived && e.category == c)
                .count();
            counts.push((c, n));
        }
        let total = v.entries.iter().filter(|e| !e.deleted && !e.archived).count();
        counts.insert(0, (String::new(), total));
        (items, counts)
    }

    fn open_editor(&mut self, entry: Option<Entry>, window: &mut Window, cx: &mut Context<Self>) {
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
        self.editor = Some(cx.new(|cx| match entry {
            Some(e) => EntryEditor::detail(state, e, on_saved, on_close, window, cx),
            None => EntryEditor::create(state, on_saved, on_close, window, cx),
        }));
        cx.notify();
    }

    fn toggle_favorite(&mut self, id: &str, cx: &mut Context<Self>) {
        {
            let mut v = self.state.vault.lock().unwrap();
            if commands::toggle_favorite(&mut v.entries, id).is_err() {
                return;
            }
        }
        let _ = self.state.save_now();
        cx.notify();
    }

    fn category_menu(&self, p: &Palette, counts: &[(String, usize)], cx: &mut Context<Self>) -> Div {
        let mut menu = div().flex().flex_col().gap_1();
        for (name, n) in counts {
            let active = self.category.as_deref() == (if name.is_empty() { None } else { Some(name.as_str()) });
            let label = if name.is_empty() { "全部".to_string() } else { name.clone() };
            let target = if name.is_empty() { None } else { Some(name.clone()) };
            menu = menu.child(
                div()
                    .id(format!("cat-{label}"))
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(px(30.))
                    .px_3()
                    .rounded(px(RAD_LG))
                    .bg(if active { p.nav_active() } else { hsla(0., 0., 0., 0.) })
                    .cursor_pointer()
                    .child(
                        text(label)
                            .text_size(px(13.))
                            .text_color(if active { p.text_primary } else { p.text_secondary }),
                    )
                    .child(text(format!("{n}")).text_size(px(11.)).text_color(p.text_tertiary))
                    .hover(move |s| s.bg(p.nav_hover()))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.category = target.clone();
                        cx.notify();
                    })),
            );
        }
        menu
    }

    fn entry_card(&self, p: &Palette, ix: usize, e: &Entry, cx: &mut Context<Self>) -> impl IntoElement {
        let id = e.id.clone();
        let favorite = e.favorite;
        let has_totp = !e.totp_secret.is_empty();
        let user = e.username.clone();
        let pass = e.password.clone();
        let hover = self.hover_card == Some(ix);
        let mut chips = div().flex().flex_wrap().gap_1();
        if !e.category.is_empty() {
            chips = chips.child(tag(p, format!("chip-c-{ix}"), e.category.clone(), true));
        }
        if has_totp {
            chips = chips.child(
                div()
                    .flex()
                    .items_center()
                    .h(px(18.))
                    .px(px(6.))
                    .rounded(px(RAD_SM))
                    .bg(p.primary_bg)
                    .child(text("TOTP").text_size(px(10.)).text_color(p.primary)),
            );
        }
        for t in e.tags.iter().take(2) {
            chips = chips.child(tag(p, format!("chip-t-{ix}-{t}"), t.clone(), true));
        }

        div()
            .id(format!("card-{ix}"))
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded(px(RAD_LG))
            .border_1()
            .border_color(if hover { p.primary_border } else { p.border_light })
            .bg(p.bg_elevated)
            .cursor_pointer()
            .on_hover(cx.listener(move |this, hov: &bool, _, cx| {
                this.hover_card = (*hov).then_some(ix);
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Left, cx.listener({
                let e = e.clone();
                move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.open_editor(Some(e.clone()), window, cx);
                }
            }))
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(text(e.title.clone()).text_size(px(14.)).font_weight(FontWeight::MEDIUM).text_color(p.text_primary))
                            .when(!e.username.is_empty(), |d| {
                                d.child(ellipsis(e.username.clone()).text_size(px(12.)).text_color(p.text_secondary))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                div()
                                    .id(format!("fav-{ix}"))
                                    .cursor_pointer()
                                    .child(icon(IconName::Star, 14.).text_color(if favorite { p.warning } else { p.text_disabled }))
                                    .on_mouse_down(MouseButton::Left, cx.listener({
                                        let id = id.clone();
                                        move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.toggle_favorite(&id, cx);
                                        }
                                    })),
                            )
                            .child(
                                div()
                                    .id(format!("cu-{ix}"))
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
                                    .id(format!("cp-{ix}"))
                                    .cursor_pointer()
                                    .child(icon(IconName::KeyRound, 13.).text_color(p.text_disabled))
                                    .hover(|s| s.text_color(p.primary))
                                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                        cx.stop_propagation();
                                        clipboard::copy(&pass, 20);
                                        toast(window, cx, Toast::Success, "已复制密码");
                                    }),
                            ),
                    ),
            )
            .child(chips)
    }

    fn entry_row(&self, p: &Palette, ix: usize, e: &Entry, cx: &mut Context<Self>) -> impl IntoElement {
        let e2 = e.clone();
        let id = e.id.clone();
        let user = e.username.clone();
        let pass = e.password.clone();
        div()
            .id(format!("row-{ix}"))
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .h(px(44.))
            .rounded(px(RAD_MD))
            .border_b_1()
            .border_color(p.border_light)
            .cursor_pointer()
            .child(icon(IconName::KeyRound, 14.).text_color(p.text_tertiary))
            .child(ellipsis(e.title.clone()).w(px(180.)).text_size(px(13.)).text_color(p.text_primary))
            .child(ellipsis(e.username.clone()).flex_1().text_size(px(12.)).text_color(p.text_secondary))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .id(format!("rfav-{ix}"))
                            .cursor_pointer()
                            .child(icon(IconName::Star, 13.).text_color(if e.favorite { p.warning } else { p.text_disabled }))
                            .on_mouse_down(MouseButton::Left, cx.listener({
                                let id = id.clone();
                                move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.toggle_favorite(&id, cx);
                                }
                            })),
                    )
                    .child(
                        div()
                            .id(format!("rcu-{ix}"))
                            .cursor_pointer()
                            .child(icon(IconName::Copy, 13.).text_color(p.text_disabled))
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                clipboard::copy(&user, 20);
                                toast(window, cx, Toast::Success, "已复制用户名");
                            }),
                    )
                    .child(
                        div()
                            .id(format!("rcp-{ix}"))
                            .cursor_pointer()
                            .child(icon(IconName::KeyRound, 13.).text_color(p.text_disabled))
                            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                cx.stop_propagation();
                                clipboard::copy(&pass, 20);
                                toast(window, cx, Toast::Success, "已复制密码");
                            }),
                    ),
            )
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.open_editor(Some(e2.clone()), window, cx);
            }))
    }
}

impl Render for ListScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let (entries, counts) = self.entries(cx);

        // 左侧分类边栏
        let sider = div()
            .w(px(200.))
            .flex_none()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                Button::new("btn-new-entry", "新建条目")
                    .primary()
                    .block()
                    .icon(IconName::Plus)
                    .on_click(cb0(cx, |this, window, cx| this.open_editor(None, window, cx))),
            )
            .child(self.category_menu(&p, &counts, cx));

        // 右侧内容
        let mut list = div().flex().flex_col().gap_2();
        if entries.is_empty() {
            list = list.child(empty_state(
                &p,
                "list-empty",
                Some(IconName::Search),
                if self.search.read(cx).value().trim().is_empty() {
                    "还没有条目，点「新建条目」添加第一个"
                } else {
                    "没有匹配的条目"
                },
                None,
                cx,
            ));
        } else if self.card_view {
            let mut grid = div().flex().flex_wrap().gap_3();
            for (ix, e) in entries.iter().enumerate() {
                grid = grid.child(div().w(px(260.)).child(self.entry_card(&p, ix, e, cx)));
            }
            list = list.child(grid);
        } else {
            for (ix, e) in entries.iter().enumerate() {
                list = list.child(self.entry_row(&p, ix, e, cx));
            }
        }

        let content = div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .child(cx.new(|cx| TextInput::new(self.search.clone(), window, cx))),
                    )
                    .child(
                        toggle_btn(&p, "btn-view", if self.card_view { IconName::LayoutGrid } else { IconName::List })
                            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.card_view = !this.card_view;
                                cx.notify();
                            })),
                    ),
            )
            .child(div().id("list-scroll").flex_1().min_h_0().overflow_y_scroll().child(list));

        div()
            .id("list-page")
            .size_full()
            .flex()
            .gap_4()
            .p_4()
            .child(sider)
            .child(content)
            .children(self.editor.clone())
    }
}
