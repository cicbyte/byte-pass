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
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::clipboard;
use crate::events::AppEvent;
use crate::screens::entry_form::EntryEditor;
use crate::state::AppState;
use crate::style::*;
use crate::widgets::form::*;
use crate::widgets::*;

/// 卡片 / 列表共用的收藏钮：28×28 命中区、悬停描边、按下反馈、轻提示
fn favorite_button(
    p: &Palette,
    id: SharedString,
    favorite: bool,
    on_click: Rc<dyn Fn(&mut Window, &mut App)>,
) -> Stateful<Div> {
    let (bg, fg, border) = if favorite {
        (p.warning_bg, p.warning, p.warning.opacity(0.35))
    } else {
        (hsla(0., 0., 0., 0.), p.text_tertiary, hsla(0., 0., 0., 0.))
    };
    let (hbg, hfg, hborder) = if favorite {
        (p.warning_bg, p.warning, p.warning.opacity(0.55))
    } else {
        (p.bg_input, p.text_primary, p.primary_border)
    };
    let (abg, afg) = if favorite {
        (p.warning_bg, p.warning)
    } else {
        (p.primary_bg, p.primary)
    };
    div()
        .id(id)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded(px(RAD_SM))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_color(fg)
        .cursor_pointer()
        .hover(move |s| s.bg(hbg).text_color(hfg).border_color(hborder))
        .active(move |s| s.bg(abg).text_color(afg))
        .tooltip(move |window, cx| {
            Tooltip::new(if favorite { "取消收藏" } else { "收藏" }).build(window, cx)
        })
        .child(icon(if favorite { IconName::StarFill } else { IconName::Star }, 15.))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx);
        })
}

/// 列表行右侧的紧凑图标动作钮：同款 28×28 命中区 + 悬停 / 按下反馈 + 轻提示
fn row_icon_button(
    p: &Palette,
    id: SharedString,
    icon_name: IconName,
    tooltip: &'static str,
    enabled: bool,
    on_click: Rc<dyn Fn(&mut Window, &mut App)>,
) -> Stateful<Div> {
    let mut button = div()
        .id(id)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded(px(RAD_SM))
        .border_1()
        .border_color(hsla(0., 0., 0., 0.))
        .text_color(p.text_tertiary)
        .child(icon(icon_name, 14.));
    if enabled {
        button = button
            .cursor_pointer()
            .hover(move |s| s.bg(p.bg_input).text_color(p.primary).border_color(p.primary_border))
            .active(move |s| s.bg(p.primary_bg).text_color(p.primary))
            .tooltip(move |window, cx| Tooltip::new(tooltip).build(window, cx))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                on_click(window, cx);
            });
    } else {
        button = button.opacity(0.35).cursor_not_allowed();
    }
    button
}

/// 卡片底部的带文字复制动作：等宽铺满、悬停主色描边、按下主色浅底
fn copy_button(
    p: &Palette,
    id: SharedString,
    label: &'static str,
    enabled: bool,
    on_click: Rc<dyn Fn(&mut Window, &mut App)>,
) -> Stateful<Div> {
    let mut button = div()
        .id(id)
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.))
        .h(px(30.))
        .px(px(8.))
        .rounded(px(RAD_MD))
        .border_1()
        .border_color(p.border_light)
        .bg(p.bg_input)
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text_secondary);
    if enabled {
        button = button
            .cursor_pointer()
            .hover(move |s| s.bg(p.bg_surface).border_color(p.primary_border).text_color(p.primary))
            .active(move |s| s.bg(p.primary_bg).border_color(p.primary).text_color(p.primary))
            .child(icon(IconName::Copy, 13.))
            .child(text(label))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                on_click(window, cx);
            });
    } else {
        button = button.opacity(0.42).cursor_not_allowed().child(icon(IconName::Copy, 13.)).child(text(label));
    }
    button
}

// 列表视图列宽：标题 / 用户名 / 分类 / 标签与 TOTP / 操作固定，备注自适应剩余宽度
const COL_TITLE_W: f32 = 156.;
const COL_USER_W: f32 = 124.;
const COL_CATEGORY_W: f32 = 84.;
const COL_ATTRS_W: f32 = 128.;
const COL_ACTIONS_W: f32 = 96.;
const TABLE_MIN_W: f32 = 760.;

/// 列表视图表头：与数据行共用列宽与内边距
fn table_header(p: &Palette) -> Div {
    div()
        .h(px(34.))
        .px(px(12.))
        .flex()
        .items_center()
        .gap_2()
        .bg(p.bg_elevated)
        .border_b_1()
        .border_color(p.border_light)
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_tertiary)
        .child(div().w(px(COL_TITLE_W)).pl(px(20.)).child(text("标题 / 网址")))
        .child(div().w(px(COL_USER_W)).child(text("用户名")))
        .child(div().w(px(COL_CATEGORY_W)).child(text("分类")))
        .child(div().flex_1().min_w_0().child(text("备注")))
        .child(div().w(px(COL_ATTRS_W)).child(text("标签 / TOTP")))
        .child(div().w(px(COL_ACTIONS_W)).flex().justify_end().child(text("操作")))
}

/// 视图记忆文件（数据目录下，键名对齐 Tauri 版 bp-list-view）
fn view_pref_path() -> std::path::PathBuf {
    byte_pass_core::vault::data_dir().join("bp-list-view")
}

pub struct ListScreen {
    state: Arc<AppState>,
    search: Entity<InputState>,
    category: Option<String>,
    /// 卡片 / 列表视图
    card_view: bool,
    hover_card: Option<usize>,
    /// 右侧抽屉：新建 / 详情
    editor: Option<Entity<EntryEditor>>,
    /// 右键菜单：(弹出位置, 条目 id)
    context_menu: Option<(Point<Pixels>, String)>,
    subs: Vec<Subscription>,
}

impl EventEmitter<AppEvent> for ListScreen {}

impl ListScreen {
    pub fn new(state: Arc<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // 视图记忆：bp-list-view（card|list，与 Tauri 版 localStorage 同名）
        let card_view = std::fs::read_to_string(view_pref_path())
            .map(|s| s.trim() != "list")
            .unwrap_or(true);
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("搜索标题 / 用户名 / 网址 / 备注…"));
        let mut subs = Vec::new();
        subs.push(cx.subscribe_in(&search, window, |this, _, _ev: &InputEvent, _window, cx| {
            cx.notify();
        }));
        Self {
            state,
            search,
            category: None,
            card_view,
            hover_card: None,
            editor: None,
            context_menu: None,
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

    /// 右键菜单（对齐 Tauri 版卡片 ContextMenu）
    fn context_menu_view(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (pos, id) = self.context_menu.clone()?;
        let entry = {
            let v = self.state.vault.lock().unwrap();
            v.entries.iter().find(|e| e.id == id).cloned()
        }?;
        let weak = cx.entity().downgrade();
        let mk = |f: Box<dyn Fn(&mut Self, &mut Window, &mut Context<Self>)>| {
            let weak = weak.clone();
            Rc::new(move |window: &mut Window, cx: &mut App| {
                weak.update(cx, |this, cx| {
                    this.context_menu = None;
                    f(this, window, cx);
                })
                .ok();
            })
        };
        let e = entry.clone();
        let view = mk(Box::new(move |this, window, cx| {
            this.open_editor(Some(e.clone()), window, cx);
        }));
        let e = entry.clone();
        let copy_user = mk(Box::new(move |this, _window, cx| {
            let _ = this;
            clipboard::copy(&e.username, 20);
        }));
        let e = entry.clone();
        let copy_pass = mk(Box::new(move |this, _window, cx| {
            let _ = this;
            clipboard::copy(&e.password, 20);
        }));
        let fid = entry.id.clone();
        let fav = mk(Box::new(move |this, _window, cx| this.toggle_favorite(&fid, cx)));
        let aid = entry.id.clone();
        let arch = mk(Box::new(move |this, _window, cx| {
            {
                let mut v = this.state.vault.lock().unwrap();
                let _ = commands::toggle_archive(&mut v.entries, &aid);
            }
            let _ = this.state.save_now();
            cx.notify();
        }));
        let did = entry.id.clone();
        let del = mk(Box::new(move |this, window, cx| {
            this.confirm_delete(&did, window, cx);
        }));
        let items = vec![
            MenuEntry::new("查看详情", view).icon(IconName::Eye),
            MenuEntry::new("复制用户名", copy_user).icon(IconName::User),
            MenuEntry::new("复制密码", copy_pass).icon(IconName::KeyRound),
            MenuEntry::new("设置 TOTP", {
                let e = entry.clone();
                let weak = weak.clone();
                Rc::new(move |window: &mut Window, cx: &mut App| {
                    weak.update(cx, |this, cx| {
                        this.context_menu = None;
                        this.open_editor(Some(e.clone()), window, cx);
                    })
                    .ok();
                })
            })
            .icon(IconName::ShieldCheck)
            .divider(),
            MenuEntry::new(if entry.favorite { "取消收藏" } else { "收藏" }, fav).icon(IconName::Star),
            MenuEntry::new(if entry.archived { "移出归档" } else { "归档" }, arch).icon(IconName::Inbox),
            MenuEntry::new("删除", del).icon(IconName::Trash).danger().divider(),
        ];
        Some(menu_popup(&cx.palette(), "card-menu", pos, items))
    }

    /// 删除确认（进回收站）
    fn confirm_delete(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let id = id.to_string();
        let this = cx.entity();
        confirm_dialog(
            &this,
            window,
            cx,
            "删除条目",
            "删除后进入回收站，可随时恢复。",
            ("删除", true),
            "取消",
            move |this, _window, cx| {
                {
                    let mut v = this.state.vault.lock().unwrap();
                    if commands::delete_entry(&mut v.entries, &id).is_err() {
                        return;
                    }
                }
                let _ = this.state.save_now();
                cx.notify();
            },
        );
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
        let favorite = e.favorite;
        let has_totp = !e.totp_secret.is_empty();
        let user = e.username.clone();
        let pass = e.password.clone();
        let can_copy_user = !user.trim().is_empty();
        let can_copy_pass = !pass.is_empty();
        let hover = self.hover_card == Some(ix);
        let fav_click = cb0(cx, {
            let id = e.id.clone();
            move |this, _window, cx| this.toggle_favorite(&id, cx)
        });
        let user_click = cb0(cx, {
            let user = user.clone();
            move |_this, window, cx| {
                clipboard::copy(&user, 20);
                toast(window, cx, Toast::Success, "已复制用户名");
            }
        });
        let pass_click = cb0(cx, {
            let pass = pass.clone();
            move |_this, window, cx| {
                clipboard::copy(&pass, 20);
                toast(window, cx, Toast::Success, "已复制密码");
            }
        });

        // 元信息区始终占满剩余高度（最多两行标签），空分类给「未分类」占位，卡片高度固定不塌陷
        let mut chips = div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_wrap()
            .items_start()
            .gap_1()
            .overflow_hidden();
        let category = if e.category.trim().is_empty() {
            "未分类".to_string()
        } else {
            e.category.clone()
        };
        chips = chips.child(tag(p, format!("chip-c-{ix}"), category, true));
        if has_totp {
            chips = chips.child(
                div()
                    .id(format!("chip-totp-{ix}"))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(4.))
                    .h(px(22.))
                    .px(px(7.))
                    .rounded(px(RAD_SM))
                    .bg(p.primary_bg)
                    .text_color(p.primary)
                    .child(icon(IconName::ShieldCheck, 11.))
                    .child(text("TOTP").text_size(px(10.)).font_weight(FontWeight::MEDIUM)),
            );
        }
        for (ti, t) in e.tags.iter().take(2).enumerate() {
            chips = chips.child(tag(p, format!("chip-t-{ix}-{ti}"), t.clone(), true));
        }
        if e.tags.len() > 2 {
            chips = chips.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .h(px(22.))
                    .px(px(6.))
                    .rounded(px(RAD_SM))
                    .border_1()
                    .border_color(p.border_light)
                    .bg(p.bg_input)
                    .text_size(px(11.))
                    .text_color(p.text_tertiary)
                    .child(text(format!("+{}", e.tags.len() - 2))),
            );
        }

        div()
            .id(format!("card-{ix}"))
            .flex()
            .flex_col()
            .gap_2()
            .h(px(160.))
            .p_3()
            .rounded(px(RAD_LG))
            .border_1()
            .border_color(if hover { p.primary_border } else { p.border_light })
            .bg(p.bg_elevated)
            .when(hover, |d| d.shadow(p.shadow_md()))
            .cursor_pointer()
            .on_hover(cx.listener(move |this, hov: &bool, _, cx| {
                this.hover_card = (*hov).then_some(ix);
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Right, cx.listener({
                let id = e.id.clone();
                move |this, ev: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.context_menu = Some((ev.position, id.clone()));
                    cx.notify();
                }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener({
                let e = e.clone();
                move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.open_editor(Some(e.clone()), window, cx);
                }
            }))
            // 头部：标题 + 用户名（固定高度保持栅格对齐），右上角独立收藏钮
            .child(
                div()
                    .h(px(38.))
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
                            .gap(px(2.))
                            .child(
                                text(e.title.clone())
                                    .min_w_0()
                                    .overflow_hidden()
                                    .truncate()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text_primary),
                            )
                            .when(!e.username.is_empty(), |d| {
                                d.child(
                                    text(e.username.clone())
                                        .min_w_0()
                                        .overflow_hidden()
                                        .truncate()
                                        .text_size(px(12.))
                                        .text_color(p.text_secondary),
                                )
                            }),
                    )
                    .child(favorite_button(p, SharedString::from(format!("fav-{ix}")), favorite, fav_click)),
            )
            .child(chips)
            // 底部快捷动作：带文字、完整命中区、悬停描边与按下反馈
            .child(
                div()
                    .h(px(32.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(copy_button(
                        p,
                        SharedString::from(format!("cu-{ix}")),
                        "复制用户名",
                        can_copy_user,
                        user_click,
                    ))
                    .child(copy_button(
                        p,
                        SharedString::from(format!("cp-{ix}")),
                        "复制密码",
                        can_copy_pass,
                        pass_click,
                    )),
            )
    }

    fn entry_row(&self, p: &Palette, ix: usize, e: &Entry, last: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let e2 = e.clone();
        let favorite = e.favorite;
        let can_copy_user = !e.username.trim().is_empty();
        let can_copy_pass = !e.password.is_empty();
        let row_hover_bg = p.bg_input;
        let has_totp = !e.totp_secret.is_empty();
        let fav_click = cb0(cx, {
            let id = e.id.clone();
            move |this, _window, cx| this.toggle_favorite(&id, cx)
        });
        let user_click = cb0(cx, {
            let user = e.username.clone();
            move |_this, window, cx| {
                clipboard::copy(&user, 20);
                toast(window, cx, Toast::Success, "已复制用户名");
            }
        });
        let pass_click = cb0(cx, {
            let pass = e.password.clone();
            move |_this, window, cx| {
                clipboard::copy(&pass, 20);
                toast(window, cx, Toast::Success, "已复制密码");
            }
        });

        let url = e.url.trim().to_string();
        let username = e.username.trim().to_string();
        // 备注压成单行：换行 / 连续空白折叠，避免撑高表格行
        let note = e.note.split_whitespace().collect::<Vec<_>>().join(" ");
        let category = if e.category.trim().is_empty() {
            "未分类".to_string()
        } else {
            e.category.clone()
        };
        let tags_text = e.tags.iter().map(|t| format!("#{t}")).collect::<Vec<_>>().join(" ");

        // 标题 / 网址列：两行紧凑显示，标题为主、网址弱化
        let title_text = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(1.))
            .child(
                text(e.title.clone())
                    .min_w_0()
                    .overflow_hidden()
                    .truncate()
                    .text_size(px(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_primary),
            )
            .when(!url.is_empty(), |d| {
                d.child(
                    text(url)
                        .min_w_0()
                        .overflow_hidden()
                        .truncate()
                        .text_size(px(11.))
                        .text_color(p.text_tertiary),
                )
            });
        let title_cell = div()
            .w(px(COL_TITLE_W))
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(icon(IconName::KeyRound, 13.).text_color(p.text_tertiary))
            .child(title_text);

        // 标签 / TOTP 列：存在验证码时显示小徽标，标签以 #标签 文本单行省略
        let mut attrs = div().w(px(COL_ATTRS_W)).min_w_0().flex().items_center().gap_1();
        if has_totp {
            attrs = attrs.child(
                div()
                    .id(format!("row-totp-{ix}"))
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(3.))
                    .h(px(20.))
                    .px(px(6.))
                    .rounded(px(RAD_SM))
                    .bg(p.primary_bg)
                    .text_color(p.primary)
                    .child(icon(IconName::ShieldCheck, 10.))
                    .child(text("TOTP").text_size(px(10.)).font_weight(FontWeight::MEDIUM)),
            );
        }
        if tags_text.is_empty() {
            if !has_totp {
                attrs = attrs.child(text("—").text_size(px(12.)).text_color(p.text_disabled));
            }
        } else {
            attrs = attrs.child(ellipsis(tags_text).text_size(px(11.)).text_color(p.text_secondary));
        }

        div()
            .id(format!("row-{ix}"))
            .flex()
            .items_center()
            .gap_2()
            .px(px(12.))
            .h(px(48.))
            .when(!last, |d| d.border_b_1().border_color(p.border_light))
            .hover(move |s| s.bg(row_hover_bg))
            .cursor_pointer()
            .child(title_cell)
            .child(
                div().w(px(COL_USER_W)).min_w_0().flex().items_center().child(
                    ellipsis(if username.is_empty() { "—".to_string() } else { username })
                        .text_size(px(12.))
                        .text_color(if can_copy_user { p.text_secondary } else { p.text_disabled }),
                ),
            )
            .child(
                div().w(px(COL_CATEGORY_W)).min_w_0().flex().items_center().child(
                    tag(p, format!("row-cat-{ix}"), category, true).max_w(px(COL_CATEGORY_W)),
                ),
            )
            .child(
                div().flex_1().min_w_0().flex().items_center().child(
                    ellipsis(if note.is_empty() { "—".to_string() } else { note })
                        .text_size(px(12.))
                        .text_color(if e.note.trim().is_empty() { p.text_disabled } else { p.text_secondary }),
                ),
            )
            .child(attrs)
            .child(
                div()
                    .w(px(COL_ACTIONS_W))
                    .flex()
                    .justify_end()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .child(favorite_button(
                                p,
                                SharedString::from(format!("rfav-{ix}")),
                                favorite,
                                fav_click,
                            ))
                            .child(row_icon_button(
                                p,
                                SharedString::from(format!("rcu-{ix}")),
                                IconName::Copy,
                                "复制用户名",
                                can_copy_user,
                                user_click,
                            ))
                            .child(row_icon_button(
                                p,
                                SharedString::from(format!("rcp-{ix}")),
                                IconName::Copy,
                                "复制密码",
                                can_copy_pass,
                                pass_click,
                            )),
                    ),
            )
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.open_editor(Some(e2.clone()), window, cx);
            }))
            .on_mouse_down(MouseButton::Right, cx.listener({
                let id = e.id.clone();
                move |this, ev: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.context_menu = Some((ev.position, id.clone()));
                    cx.notify();
                }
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
            let kw = self.search.read(cx).value().trim().to_string();
            let searching = !kw.is_empty() || self.category.is_some();
            list = if searching {
                // 筛完为空：引导清空筛选
                let hint = if kw.is_empty() {
                    "换个分类，或清空筛选看看全部".to_string()
                } else {
                    format!("「{kw}」没有命中标题 / 用户名 / 网址，换个关键词试试")
                };
                list.child(empty_state_act(
                    &p,
                    "list-none",
                    Some(IconName::Search),
                    "没有匹配的条目",
                    Some(hint),
                    ("清空筛选", cb0(cx, |this, window, cx| {
                        this.search.update(cx, |s, cx| s.set_value("", window, cx));
                        this.category = None;
                        cx.notify();
                    })),
                    cx,
                ))
            } else {
                // 首次为空：引导创建
                list.child(empty_state_act(
                    &p,
                    "list-empty",
                    Some(IconName::KeyRound),
                    "还没有条目",
                    Some("创建第一条密码，之后随时可搜、可复制、可加验证码".to_string()),
                    ("新建条目", cb0(cx, |this, window, cx| this.open_editor(None, window, cx))),
                    cx,
                ))
            };
        } else if self.card_view {
            let mut grid = div().flex().flex_wrap().gap_3();
            for (ix, e) in entries.iter().enumerate() {
                grid = grid.child(div().w(px(260.)).child(self.entry_card(&p, ix, e, cx)));
            }
            list = list.child(grid);
        } else {
            let total = entries.len();
            let mut rows = div().flex().flex_col();
            for (ix, e) in entries.iter().enumerate() {
                rows = rows.child(self.entry_row(&p, ix, e, ix + 1 == total, cx));
            }
            // 真正的表格：带表头、列对齐；窄窗口下横向滚动而不是挤压字段
            let table = div()
                .id("list-table")
                .w_full()
                .min_w(px(TABLE_MIN_W))
                .flex()
                .flex_col()
                .rounded(px(RAD_LG))
                .border_1()
                .border_color(p.border_light)
                .overflow_hidden()
                .bg(p.bg_surface)
                .child(table_header(&p))
                .child(rows);
            list = list.child(div().id("list-table-scroll").w_full().overflow_x_scroll().child(table));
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
                                let _ = std::fs::write(
                                    view_pref_path(),
                                    if this.card_view { "card" } else { "list" },
                                );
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
            .children(self.context_menu_view(cx))
    }
}
