//! docs —— 文档页：打开 VitePress 文档站（本地静态服务 + 系统浏览器）。
//!
//! 文档源在 `apps/docs`（VitePress），构建产物在 `apps/docs/.vitepress/dist`，构建时拷到 exe 旁 `docs/`；
//! GPUI 无 webview，故经 `docs_server` 以 `/docs/` 基路径提供，浏览器中阅读。

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::docs_server;
use crate::events::AppEvent;
use crate::style::*;
use crate::widgets::*;

pub struct DocsScreen {
    /// 打开结果提示
    info: Option<String>,
    error: Option<String>,
}

impl EventEmitter<AppEvent> for DocsScreen {}

impl DocsScreen {
    pub fn new(_window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {
            info: None,
            error: None,
        }
    }

    fn open_page(&mut self, page: &str, cx: &mut Context<Self>) {
        match docs_server::open_page(page) {
            Ok(msg) => {
                self.info = Some(msg);
                self.error = None;
            }
            Err(e) => {
                self.error = Some(e);
                self.info = None;
            }
        }
        cx.notify();
    }

    fn open_home(&mut self, cx: &mut Context<Self>) {
        match docs_server::open_docs() {
            Ok(msg) => {
                self.info = Some(msg);
                self.error = None;
            }
            Err(e) => {
                self.error = Some(e);
                self.info = None;
            }
        }
        cx.notify();
    }
}

impl Render for DocsScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let built = docs_server::ensure_running().is_some();
        // 内嵌浏览器可用时不再画引导卡片（避免它在 webview 盖上来前闪现）；
        // webview 不可用 / 文档未构建时保留卡片兜底
        if built && !crate::webview::is_unavailable() {
            return div()
                .id("docs-loading")
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(text("文档加载中…").text_size(px(12.)).text_color(p.text_tertiary))
                .into_any_element();
        }
        let card = |p: &Palette,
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
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .pt_1()
                        .child(icon(IconName::ExternalLink, 12.).text_color(p.text_tertiary))
                        .child(text("浏览器打开").text_size(px(11.)).text_color(p.text_tertiary)),
                )
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    on_click(window, cx);
                })
        };

        let mut status = div().flex().flex_col().gap_1();
        if let Some(e) = &self.error {
            status = status.child(text(e.clone()).text_size(px(12.)).text_color(p.danger));
        }
        if let Some(i) = &self.info {
            status = status.child(text(i.clone()).text_size(px(12.)).text_color(p.success));
        }

        div()
            .id("docs-page")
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
                        text("文档")
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary),
                    )
                    .child(
                        text("VitePress 文档站 · 浏览器阅读")
                            .text_size(px(12.))
                            .text_color(p.text_tertiary),
                    )
                    .child(div().flex_1())
                    .child(
                        Button::new("docs-home", "打开文档站首页")
                            .primary()
                            .icon(IconName::ExternalLink)
                            .enabled(built)
                            .on_click(cb0(cx, |this, _w, cx| this.open_home(cx))),
                    ),
            )
            .child(status)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_3()
                    .child(card(
                        &p,
                        "doc-guide",
                        IconName::BookOpen,
                        "使用指南",
                        "安装、创建保险库、条目管理与主题设置",
                        cb0(cx, |this, _w, cx| this.open_page("guide", cx)),
                    ))
                    .child(card(
                        &p,
                        "doc-cli",
                        IconName::Terminal,
                        "CLI 命令",
                        "bp 命令行的全部子命令与示例",
                        cb0(cx, |this, _w, cx| this.open_page("cli", cx)),
                    ))
                    .child(card(
                        &p,
                        "doc-sync",
                        IconName::RefreshCw,
                        "局域网同步",
                        "移动端配对、扫码 / 配对串与同步流程",
                        cb0(cx, |this, _w, cx| this.open_page("sync", cx)),
                    )),
            )
            .when(!built, |d| {
                d.child(
                    text("文档未构建：在 apps/docs 执行 `pnpm build` 后重新构建应用即可打开。")
                        .text_size(px(12.))
                        .text_color(p.warning),
                )
            })
            .into_any_element()
    }
}
