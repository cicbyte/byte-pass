//! audit —— 健康审计（弱密码 / 重复使用 / HIBP 泄露检查）。

use std::rc::Rc;
use std::sync::Arc;
use std::sync::Mutex;

use byte_pass_core::commands;
use byte_pass_core::commands::audit::{AuditItem, AuditReport};
use gpui_kit::assets::IconName;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::events::AppEvent;
use crate::screens::entry_form::EntryEditor;
use crate::state::AppState;
use crate::style::*;
use crate::widgets::form::*;
use crate::widgets::*;

/// HIBP 批量检查进度
#[derive(Default)]
struct LeakScan {
    done: usize,
    total: usize,
    /// (AuditItem, 泄露次数)
    leaked: Vec<(AuditItem, u32)>,
    running: bool,
    error: Option<String>,
}

pub struct AuditScreen {
    state: Arc<AppState>,
    scan: Arc<Mutex<LeakScan>>,
    poll: Option<Task<()>>,
    editor: Option<Entity<EntryEditor>>,
}

impl EventEmitter<AppEvent> for AuditScreen {}

impl AuditScreen {
    pub fn new(state: Arc<AppState>, _window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            state,
            scan: Arc::new(Mutex::new(LeakScan::default())),
            poll: None,
            editor: None,
        }
    }

    fn report(&self) -> AuditReport {
        let v = self.state.vault.lock().unwrap();
        commands::audit_entries(&v.entries)
    }

    fn open_entry(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let entry = {
            let v = self.state.vault.lock().unwrap();
            v.entries.iter().find(|e| e.id == id).cloned()
        };
        let Some(entry) = entry else { return };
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

    fn start_leak_scan(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        {
            let mut s = self.scan.lock().unwrap();
            if s.running {
                return;
            }
            s.running = true;
            s.done = 0;
            s.leaked.clear();
            s.error = None;
        }
        // 收集去重后的密码（保留代表条目）
        let mut jobs: Vec<(String, AuditItem)> = Vec::new();
        {
            let v = self.state.vault.lock().unwrap();
            let mut seen = std::collections::HashSet::new();
            for e in v.entries.iter().filter(|e| !e.deleted) {
                if e.password.is_empty() || !seen.insert(e.password.clone()) {
                    continue;
                }
                jobs.push((
                    e.password.clone(),
                    AuditItem {
                        id: e.id.clone(),
                        title: e.title.clone(),
                        username: e.username.clone(),
                        detail: String::new(),
                    },
                ));
            }
        }
        self.scan.lock().unwrap().total = jobs.len();
        let scan = self.scan.clone();
        // 独立线程 + 一次性 tokio 运行时（HIBP 查询是 async）
        std::thread::spawn(move || {
            let rt = match tokio::runtime::Runtime::new() {
                Ok(rt) => rt,
                Err(e) => {
                    let mut s = scan.lock().unwrap();
                    s.running = false;
                    s.error = Some(format!("启动异步运行时失败：{e}"));
                    return;
                }
            };
            for (pw, item) in jobs {
                match rt.block_on(commands::check_password_leaked(&pw)) {
                    Ok((true, count)) => {
                        let mut s = scan.lock().unwrap();
                        s.leaked.push((item, count));
                    }
                    Ok((false, _)) => {}
                    Err(e) => {
                        let mut s = scan.lock().unwrap();
                        s.error = Some(e.to_string());
                        break;
                    }
                }
                let mut s = scan.lock().unwrap();
                s.done += 1;
            }
            scan.lock().unwrap().running = false;
        });
        // 轮询进度
        let wh = window.window_handle();
        self.poll = Some(cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_millis(400)).await;
            let cont = this
                .update(cx, |this, cx| {
                    let running = this.scan.lock().unwrap().running;
                    if !running {
                        let err = this.scan.lock().unwrap().error.take();
                        if let Some(e) = err {
                            toast_on(wh, cx, Toast::Error, format!("泄露检查失败：{e}"));
                        }
                    }
                    cx.notify();
                    running
                })
                .unwrap_or(false);
            if !cont {
                break;
            }
        }));
    }

    fn stat_card(p: &Palette, id: &'static str, icon_name: IconName, label: &str, value: &str, color: Hsla) -> impl IntoElement {
        div()
            .id(id)
            .flex_1()
            .min_w(px(160.))
            .flex()
            .flex_col()
            .gap_1()
            .p_4()
            .rounded(px(RAD_LG))
            .border_1()
            .border_color(p.border_light)
            .bg(p.bg_elevated)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon(icon_name, 14.).text_color(color))
                    .child(text(label).text_size(px(12.)).text_color(p.text_secondary)),
            )
            .child(text(value).text_size(px(22.)).font_weight(FontWeight::BOLD).text_color(color))
    }

    fn item_row(p: &Palette, id: String, item: &AuditItem, detail: String, cx: &mut Context<Self>) -> impl IntoElement {
        let entry_id = item.id.clone();
        div()
            .id(id)
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .h(px(40.))
            .rounded(px(RAD_SM))
            .border_b_1()
            .border_color(p.border_light)
            .cursor_pointer()
            .child(text(item.title.clone()).w(px(180.)).text_size(px(13.)).text_color(p.text_primary))
            .child(ellipsis(item.username.clone()).flex_1().text_size(px(12.)).text_color(p.text_secondary))
            .child(text(detail).text_size(px(11.)).text_color(p.danger))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.open_entry(entry_id.as_str(), window, cx);
            }))
    }

}

impl Render for AuditScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let report = self.report();
        let score_color = match report.score {
            0..=39 => p.danger,
            40..=69 => p.warning,
            _ => p.success,
        };
        let score_label = match report.score {
            0..=39 => "较差",
            40..=69 => "一般",
            _ => "良好",
        };
        let scan = self.scan.lock().unwrap();
        let scan_running = scan.running;
        let scan_done = scan.done;
        let scan_total = scan.total;
        let leaked = scan.leaked.clone();
        drop(scan);

        // 弱密码 / 重复使用列表
        let mut weak_list = div().flex().flex_col();
        for (i, item) in report.weak.iter().enumerate() {
            weak_list = weak_list.child(Self::item_row(
                &p,
                format!("w{i}"),
                item,
                item.detail.clone(),
                cx,
            ));
        }
        let mut reuse_list = div().flex().flex_col();
        for (gi, g) in report.reused.iter().enumerate() {
            reuse_list = reuse_list.child(
                div()
                    .px_4()
                    .pt_3()
                    .child(
                        text(format!("被 {} 个条目共用", g.usage))
                            .text_size(px(12.))
                            .text_color(p.text_tertiary),
                    ),
            );
            for (i, item) in g.entries.iter().enumerate() {
                reuse_list = reuse_list.child(Self::item_row(&p, format!("r{gi}-{i}"), item, String::new(), cx));
            }
        }

        let mut leak_list = div().flex().flex_col();
        for (i, (item, count)) in leaked.iter().enumerate() {
            leak_list = leak_list.child(Self::item_row(
                &p,
                format!("l{i}"),
                item,
                format!("已泄露 {count} 次"),
                cx,
            ));
        }

        let section = |title: &'static str, body: AnyElement, extra: Option<AnyElement>| {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .p_4()
                .rounded(px(RAD_LG))
                .border_1()
                .border_color(p.border_light)
                .bg(p.bg_surface)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            text(title)
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text_primary),
                        )
                        .children(extra),
                )
                .child(body)
        };

        let body = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(Self::stat_card(&p, "st-total", IconName::KeyRound, "参与审计", format!("{}", report.total).as_str(), p.text_primary))
                    .child(Self::stat_card(&p, "st-score", IconName::Gauge, format!("健康分 {score_label}").as_str(), format!("{}", report.score).as_str(), score_color))
                    .child(Self::stat_card(&p, "st-weak", IconName::TriangleAlert, "弱密码", format!("{}", report.weak.len()).as_str(), if report.weak.is_empty() { p.success } else { p.danger }))
                    .child(Self::stat_card(&p, "st-reuse", IconName::Copy, "重复使用", format!("{}", report.reused.len()).as_str(), if report.reused.is_empty() { p.success } else { p.warning })),
            )
            .child(section(
                "弱密码",
                if report.weak.is_empty() {
                    empty_state_ok(&p, "weak-ok", Some(IconName::CircleCheck), "没有弱密码", Some("所有条目的密码强度都达标".to_string()), cx).into_any_element()
                } else {
                    weak_list.into_any_element()
                },
                None,
            ))
            .child(section(
                "重复使用的密码",
                if report.reused.is_empty() {
                    empty_state_ok(&p, "reuse-ok", Some(IconName::CircleCheck), "没有重复使用的密码", Some("每个账号各用各的密码，单点泄露不连坐".to_string()), cx).into_any_element()
                } else {
                    reuse_list.into_any_element()
                },
                None,
            ))
            .child(section(
                "密码泄露检查（HIBP）",
                if leaked.is_empty() && !scan_running {
                    empty_state(
                        &p,
                        "leak-idle",
                        Some(IconName::ShieldCheck),
                        "还没有检查过泄露",
                        Some("点右上「开始检查」，逐条比对公开泄露库".to_string()),
                        cx,
                    )
                    .into_any_element()
                } else {
                    leak_list.into_any_element()
                },
                Some(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            Button::new(
                                "leak-scan",
                                if scan_running {
                                    format!("检查中 {scan_done}/{scan_total}")
                                } else {
                                    "开始检查".to_string()
                                },
                            )
                            .small()
                            .primary()
                            .enabled(!scan_running)
                            .on_click(cb0(cx, |this, window, cx| this.start_leak_scan(window, cx))),
                        )
                        .into_any_element(),
                ),
            ));

        div()
            .id("audit-page")
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_5()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        text("健康审计")
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("audit-refresh", "刷新")
                            .small()
                            .icon(IconName::RotateCcw)
                            .on_click(cb0(cx, |this, _, cx| {
                                this.report();
                                cx.notify();
                            })),
                    ),
            )
            .child(div().id("audit-scroll").flex_1().min_h_0().overflow_y_scroll().child(body))
            .children(self.editor.clone())
    }
}
