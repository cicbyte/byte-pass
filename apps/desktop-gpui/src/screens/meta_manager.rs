//! meta_manager —— 分类管理 / 标签管理（同一骨架：卡片 + 新建 / 重命名 / 删除）。

use std::sync::Arc;

use byte_pass_core::commands;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::events::AppEvent;
use crate::state::AppState;
use crate::style::*;
use crate::widgets::form::*;
use crate::widgets::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MetaKind {
    Category,
    Tag,
}

impl MetaKind {
    fn label(self) -> &'static str {
        match self {
            MetaKind::Category => "分类",
            MetaKind::Tag => "标签",
        }
    }
}

pub struct MetaManagerScreen {
    state: Arc<AppState>,
    kind: MetaKind,
    /// 编辑弹窗：None 关闭；Some((目标名, 是否改名))。目标名为空串 = 新建
    modal: Option<(String, bool)>,
    name_input: Entity<InputState>,
    error: Option<String>,
}

impl EventEmitter<AppEvent> for MetaManagerScreen {}

impl MetaManagerScreen {
    pub fn new(state: Arc<AppState>, kind: MetaKind, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name_input = cx.new(|cx| InputState::new(window, cx).placeholder("名称"));
        Self {
            state,
            kind,
            modal: None,
            name_input,
            error: None,
        }
    }

    /// (名称, 关联条目数) 列表
    fn items(&self, cx: &App) -> Vec<(String, usize)> {
        let v = self.state.vault.lock().unwrap();
        let names = match self.kind {
            MetaKind::Category => commands::get_all_categories(&v.categories, &v.entries),
            MetaKind::Tag => commands::get_all_tags(&v.tags, &v.entries),
        };
        names
            .into_iter()
            .map(|n| {
                let count = match self.kind {
                    MetaKind::Category => v.entries.iter().filter(|e| !e.deleted && e.category == n).count(),
                    MetaKind::Tag => v.entries.iter().filter(|e| !e.deleted && e.tags.contains(&n)).count(),
                };
                (n, count)
            })
            .collect()
    }

    fn open_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.modal = Some((String::new(), false));
        self.error = None;
        self.name_input.update(cx, |s, cx| s.set_value("", window, cx));
        cx.notify();
    }

    fn open_rename(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.modal = Some((name.to_string(), true));
        self.error = None;
        self.name_input.update(cx, |s, cx| s.set_value(name, window, cx));
        cx.notify();
    }

    fn commit_modal(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let Some((target, is_rename)) = self.modal.clone() else { return };
        let new_name = self.name_input.read(cx).value().trim().to_string();
        if new_name.is_empty() {
            self.error = Some("名称不能为空".into());
            cx.notify();
            return;
        }
        let result = {
            let mut guard = self.state.vault.lock().unwrap();
            let v = &mut *guard;
            match (self.kind, is_rename) {
                (MetaKind::Category, false) => commands::add_category(&mut v.categories, &new_name),
                (MetaKind::Category, true) => {
                    let (cats, entries) = (&mut v.categories, &mut v.entries);
                    commands::rename_category(cats, entries, &target, &new_name)
                }
                (MetaKind::Tag, false) => commands::add_tag(&mut v.tags, &new_name),
                (MetaKind::Tag, true) => {
                    let (tags, entries) = (&mut v.tags, &mut v.entries);
                    commands::rename_tag(tags, entries, &target, &new_name)
                }
            }
        };
        match result {
            Ok(()) => {
                let _ = self.state.save_now();
                self.modal = None;
                cx.notify();
            }
            Err(e) => {
                self.error = Some(e.to_string());
                cx.notify();
            }
        }
    }

    fn delete(&mut self, name: &str, count: usize, window: &mut Window, cx: &mut Context<Self>) {
        let name = name.to_string();
        let kind = self.kind;
        let warn = match kind {
            MetaKind::Category => format!("删除后，{count} 条关联条目将移除「{name}」分类。"),
            MetaKind::Tag => format!("{count} 条关联条目将移除该标签。"),
        };
        let this = cx.entity();
        confirm_dialog(
            &this,
            window,
            cx,
            format!("删除{}「{name}」", kind.label()),
            warn,
            ("删除", true),
            "取消",
            move |this, _window, cx| {
                {
                    let mut guard = this.state.vault.lock().unwrap();
                    let v = &mut *guard;
                    let r = match kind {
                        MetaKind::Category => {
                            let (cats, entries) = (&mut v.categories, &mut v.entries);
                            commands::delete_category(cats, entries, &name)
                        }
                        MetaKind::Tag => {
                            let (tags, entries) = (&mut v.tags, &mut v.entries);
                            commands::delete_tag(tags, entries, &name)
                        }
                    };
                    if let Err(e) = r {
                        this.error = Some(e.to_string());
                        cx.notify();
                        return;
                    }
                }
                let _ = this.state.save_now();
                cx.notify();
            },
        );
    }

    fn modal_view(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (_target, is_rename) = self.modal.clone()?;
        let title = if is_rename {
            format!("重命名{}", self.kind.label())
        } else {
            format!("新建{}", self.kind.label())
        };
        let body = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(form_label(p, "名称", true))
            .child(cx.new(|cx| TextInput::new(self.name_input.clone(), window, cx)))
            .when_some(self.error.clone(), |d, e| {
                d.child(text(e).text_size(px(12.)).text_color(p.danger))
            })
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .pt_2()
                    .child(Button::new("meta-cancel", "取消").on_click(cb0(cx, |this, _w, cx| {
                        this.modal = None;
                        cx.notify();
                    })))
                    .child(Button::new("meta-ok", "保存").primary().on_click(cb0(cx, |this, window, cx| {
                        this.commit_modal(window, cx);
                    }))),
            );
        let card = shell_panel(p, false, p.bg_surface)
            .w(px(380.))
            .p(px(24.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(text(title).text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).text_color(p.text_primary))
                    .child(body),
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
                    this.modal = None;
                    cx.notify();
                }))
                .child(
                    div()
                        .id("meta-modal-card")
                        .child(card)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                )
                .into_any_element(),
        )
    }
}

impl Render for MetaManagerScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let items = self.items(cx);
        let kind = self.kind;
        let mut grid = div().flex().flex_wrap().gap_3();
        if items.is_empty() {
            let (ic, label, hint, act) = match kind {
                MetaKind::Category => (
                    IconName::FolderTree,
                    "还没有分类",
                    "用分类给条目分组，查找更快",
                    "新建分类",
                ),
                MetaKind::Tag => (
                    IconName::Tags,
                    "还没有标签",
                    "标签是横跨分类的另一种组织方式，按项目、按环境随你打",
                    "新建标签",
                ),
            };
            grid = grid.child(empty_state_act(
                &p,
                "meta-empty",
                Some(ic),
                label,
                Some(hint.to_string()),
                (act, cb0(cx, |this, window, cx| this.open_create(window, cx))),
                cx,
            ));
        }
        for (name, count) in items {
            let n = name.clone();
            let n2 = name.clone();
            grid = grid.child(
                div()
                    .id(format!("meta-{name}"))
                    .w(px(220.))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_4()
                    .rounded(px(RAD_LG))
                    .border_1()
                    .border_color(p.border_light)
                    .bg(p.bg_elevated)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                text(name.clone())
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(p.text_primary),
                            )
                            .child(text(format!("{count} 条")).text_size(px(11.)).text_color(p.text_tertiary)),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(
                                Button::new(format!("rename-{name}"), "重命名").small().on_click(cb0(cx, {
                                    let n = n.clone();
                                    move |this, window, cx| this.open_rename(&n, window, cx)
                                })),
                            )
                            .child(
                                Button::new(format!("del-{name}"), "删除")
                                    .small()
                                    .kind(BtnKind::Danger)
                                    .on_click(cb0(cx, {
                                        move |this, window, cx| this.delete(&n2, count, window, cx)
                                    })),
                            ),
                    ),
            );
        }

        let modal = self.modal_view(&p, window, cx);
        div()
            .id("meta-page")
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
                        text(match kind {
                            MetaKind::Category => "分类管理",
                            MetaKind::Tag => "标签管理",
                        })
                        .text_size(px(16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_primary),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("meta-new", format!("新建{}", kind.label()))
                            .primary()
                            .icon(IconName::Plus)
                            .on_click(cb0(cx, |this, window, cx| this.open_create(window, cx))),
                    ),
            )
            .child(grid)
            .children(modal)
    }
}
