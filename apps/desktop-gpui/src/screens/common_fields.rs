//! common_fields —— 常用资料管理：保存常用邮箱、手机号、用户名、姓名、地址等，
//! 供条目表单 / 快速添加的用户名输入框做前缀联想（数据加密保存在 VaultData 内）。

use std::sync::Arc;

use byte_pass_core::commands;
use byte_pass_core::model::{COMMON_FIELD_KINDS, CommonField, CommonFieldInput, common_kind_label};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::events::AppEvent;
use crate::state::AppState;
use crate::style::*;
use crate::widgets::form::*;
use crate::widgets::select_single::{SingleSelect, single_select};
use crate::widgets::*;

#[derive(Clone)]
enum Modal {
    Create,
    Edit(CommonField),
}

pub struct CommonFieldsScreen {
    state: Arc<AppState>,
    modal: Option<Modal>,
    kind: Entity<SingleSelect>,
    label: Entity<InputState>,
    value: Entity<InputState>,
    _subs: Vec<Subscription>,
}

impl EventEmitter<AppEvent> for CommonFieldsScreen {}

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

impl CommonFieldsScreen {
    pub fn new(state: Arc<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let kind = cx.new(|_| SingleSelect::new("选择类型"));
        kind.update(cx, |s, cx| {
            s.set_options(
                COMMON_FIELD_KINDS
                    .iter()
                    .map(|(key, label)| ((*key).to_string(), (*label).to_string()))
                    .collect::<Vec<_>>(),
                cx,
            );
            s.set_selected(Some("username"), cx);
        });
        let value = cx.new(|cx| {
            InputState::new(window, cx).placeholder("邮箱、手机号、用户名、姓名或地址")
        });
        let label = cx.new(|cx| InputState::new(window, cx).placeholder("备注（可选），如 个人 / 工作"));
        let mut subs = Vec::new();
        for input in [&value, &label] {
            subs.push(cx.subscribe_in(input, window, |this, _, ev: &InputEvent, window, cx| {
                if matches!(ev, InputEvent::PressEnter { .. }) && this.modal.is_some() {
                    this.commit(window, cx);
                }
            }));
        }
        Self { state, modal: None, kind, label, value, _subs: subs }
    }

    fn items(&self) -> Vec<CommonField> {
        let v = self.state.vault.lock().unwrap();
        commands::list_common_fields(&v.common_fields)
    }

    fn open_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.modal = Some(Modal::Create);
        self.kind.update(cx, |s, cx| s.set_selected(Some("username"), cx));
        self.label.update(cx, |s, cx| s.set_value("", window, cx));
        self.value.update(cx, |s, cx| s.set_value("", window, cx));
        let fh = self.value.focus_handle(cx);
        window.focus(&fh, cx);
        cx.notify();
    }

    fn open_edit(&mut self, field: &CommonField, window: &mut Window, cx: &mut Context<Self>) {
        let kind = if COMMON_FIELD_KINDS.iter().any(|(key, _)| *key == field.kind) {
            field.kind.clone()
        } else {
            "other".to_string()
        };
        self.modal = Some(Modal::Edit(field.clone()));
        self.kind.update(cx, |s, cx| s.set_selected(Some(&kind), cx));
        self.label.update(cx, |s, cx| s.set_value(field.label.clone(), window, cx));
        self.value.update(cx, |s, cx| s.set_value(field.value.clone(), window, cx));
        let fh = self.value.focus_handle(cx);
        window.focus(&fh, cx);
        cx.notify();
    }

    fn close_modal(&mut self, cx: &mut Context<Self>) {
        self.modal = None;
        cx.notify();
    }

    fn commit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(modal) = self.modal.clone() else { return };
        let input = CommonFieldInput {
            kind: self.kind.read(cx).selected().unwrap_or("other").to_string(),
            label: self.label.read(cx).value().to_string(),
            value: self.value.read(cx).value().to_string(),
        };
        let result = {
            let mut v = self.state.vault.lock().unwrap();
            match modal {
                Modal::Create => commands::add_common_field(&mut v.common_fields, input).map(|_| ()),
                Modal::Edit(field) => commands::update_common_field(&mut v.common_fields, &field.id, input),
            }
        };
        match result {
            Ok(()) => {
                if let Err(e) = self.state.save_now() {
                    toast(window, cx, Toast::Error, format!("保存文件失败：{e}"));
                    return;
                }
                self.modal = None;
                cx.notify();
            }
            Err(e) => {
                toast(window, cx, Toast::Error, e.to_string());
            }
        }
    }

    fn delete(&mut self, field: CommonField, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity();
        let id = field.id.clone();
        let value = field.value.clone();
        confirm_dialog(
            &this,
            window,
            cx,
            "删除常用资料",
            format!("确定删除「{value}」？已填入条目的内容不会受影响。"),
            ("删除", true),
            "取消",
            move |this, window, cx| {
                let result = {
                    let mut v = this.state.vault.lock().unwrap();
                    commands::delete_common_field(&mut v.common_fields, &id)
                };
                if let Err(e) = result {
                    toast(window, cx, Toast::Error, e.to_string());
                    return;
                }
                if let Err(e) = this.state.save_now() {
                    toast(window, cx, Toast::Error, format!("保存文件失败：{e}"));
                    return;
                }
                cx.notify();
            },
        );
    }

    fn modal_view(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let modal = self.modal.clone()?;
        let title = match modal {
            Modal::Create => "新建常用资料",
            Modal::Edit(_) => "编辑常用资料",
        };
        let card = shell_panel(p, false, p.bg_surface)
            .w(px(420.))
            .p(px(24.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(text(title).text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).text_color(p.text_primary))
                    .child(form_label(p, "类型", true))
                    .child(single_select(&self.kind, "cf-kind"))
                    .child(form_label(p, "内容", true))
                    .child(cx.new(|cx| TextInput::new(self.value.clone(), window, cx)))
                    .child(form_label(p, "备注（可选）", false))
                    .child(cx.new(|cx| TextInput::new(self.label.clone(), window, cx)))
                    .child(hint(p, "保存后，在条目表单或快速添加的「用户名」输入框输入前缀即可匹配选择。"))
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .pt_2()
                            .child(Button::new("cf-cancel", "取消").on_click(cb0(cx, |this, _w, cx| this.close_modal(cx))))
                            .child(Button::new("cf-save", "保存").primary().on_click(cb0(cx, |this, window, cx| {
                                this.commit(window, cx);
                            }))),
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
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.close_modal(cx)))
                .child(
                    div()
                        .id("cf-modal-card")
                        .child(card)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()),
                )
                .into_any_element(),
        )
    }
}

impl Render for CommonFieldsScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let items = self.items();
        let modal = self.modal_view(&p, window, cx);

        let header = div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        text("常用资料")
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary),
                    )
                    .child(
                        text("保存常用邮箱、手机号、用户名等；填写条目时输入前缀即可自动匹配。")
                            .text_size(px(12.))
                            .text_color(p.text_tertiary),
                    ),
            )
            .child(div().flex_1())
            .child(
                Button::new("cf-new", "新建资料")
                    .primary()
                    .icon(IconName::Plus)
                    .on_click(cb0(cx, |this, window, cx| this.open_create(window, cx))),
            );

        let mut page = div()
            .id("common-fields-page")
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .child(header);

        if items.is_empty() {
            page = page.child(empty_state_act(
                &p,
                "common-empty",
                Some(IconName::IdCard),
                "还没有常用资料",
                Some("把常用的邮箱、手机号、用户名存进来，下次填条目时输入前缀就能直接选".to_string()),
                ("新建资料", cb0(cx, |this, window, cx| this.open_create(window, cx))),
                cx,
            ));
        } else {
            let mut list = div().id("cf-list").flex().flex_col().gap_2();
            for field in items {
                let edit_field = field.clone();
                let delete_field = field.clone();
                let copy_value = field.value.clone();
                list = list.child(
                    div()
                        .id(SharedString::from(format!("cf-row-{}", field.id)))
                        .flex()
                        .items_center()
                        .gap_3()
                        .px(px(14.))
                        .py(px(10.))
                        .rounded(px(RAD_LG))
                        .border_1()
                        .border_color(p.border_light)
                        .bg(p.bg_elevated)
                        .child(icon(kind_icon(&field.kind), 15.).text_color(p.primary))
                        .child(tag(
                            &p,
                            SharedString::from(format!("cf-kind-{}", field.id)),
                            common_kind_label(&field.kind),
                            true,
                        ))
                        .child(
                            ellipsis(field.value.clone())
                                .text_size(px(13.))
                                .text_color(p.text_primary),
                        )
                        .when(!field.label.is_empty(), |d| {
                            d.child(
                                text(field.label.clone())
                                    .flex_none()
                                    .text_size(px(11.))
                                    .text_color(p.text_tertiary),
                            )
                        })
                        .child(
                            Button::new(SharedString::from(format!("cf-copy-{}", field.id)), "复制")
                                .small()
                                .on_click(cb0(cx, move |_this, window, cx| {
                                    crate::clipboard::copy(&copy_value, 0);
                                    toast(window, cx, Toast::Success, "已复制");
                                })),
                        )
                        .child(
                            Button::new(SharedString::from(format!("cf-edit-{}", field.id)), "编辑")
                                .small()
                                .on_click(cb0(cx, move |this, window, cx| this.open_edit(&edit_field, window, cx))),
                        )
                        .child(
                            Button::new(SharedString::from(format!("cf-del-{}", field.id)), "删除")
                                .small()
                                .kind(BtnKind::Danger)
                                .on_click(cb0(cx, move |this, window, cx| this.delete(delete_field.clone(), window, cx))),
                        ),
                );
            }
            page = page.child(list);
        }

        page.children(modal)
    }
}
