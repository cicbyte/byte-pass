//! quick —— 托盘图标、全局快捷键与「快速搜索 / 快速添加」独立窗口。
//!
//! 原生消息线程（win32::Native）报上来事件进入队列，本模块以 200ms 轮询消化。
//! 两个快速窗口是 PopUp 小窗：显示 / 隐藏复用，Esc 或关闭钮即隐藏。

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use byte_pass_core::commands;
use byte_pass_core::model::{Entry, EntryInput, SearchQuery};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::clipboard;
use crate::state::AppState;
use crate::style::*;
use crate::widgets::form::*;
use crate::widgets::*;

/// 快捷键 id（注册进原生层）
const HK_SEARCH: u32 = 1;
const HK_ADD: u32 = 2;
const HK_LOCK: u32 = 3;
const HK_TOGGLE: u32 = 4;

pub struct QuickManager {
    state: Arc<AppState>,
    native: Option<crate::win32::Native>,
    search_win: Option<(crate::win32::Hwnd, gpui_kit::AnyWindowHandle, Entity<QuickSearch>)>,
    add_win: Option<(crate::win32::Hwnd, gpui_kit::AnyWindowHandle, Entity<QuickAdd>)>,
    /// 主窗口句柄（显示 / 隐藏用）
    main_hwnd: crate::win32::Hwnd,
}

/// 托盘 / 快捷键总管（gpui Global）
pub struct QuickGlobal(pub Entity<QuickManager>);

impl Global for QuickGlobal {}

pub fn init(state: Arc<AppState>, main_hwnd: crate::win32::Hwnd, cx: &mut App) {
    let mgr = cx.new(|cx| QuickManager::new(state, main_hwnd, cx));
    cx.set_global(QuickGlobal(mgr));
}

pub fn get(cx: &App) -> Option<Entity<QuickManager>> {
    cx.try_global::<QuickGlobal>().map(|g| g.0.clone())
}

impl QuickManager {
    fn new(state: Arc<AppState>, main_hwnd: crate::win32::Hwnd, cx: &mut Context<Self>) -> Self {
        let queue: Arc<Mutex<VecDeque<crate::win32::NativeEvent>>> = Arc::new(Mutex::new(VecDeque::new()));
        let sink = queue.clone();
        let native = crate::win32::Native::start(move |ev| {
            if let Ok(mut q) = sink.lock() {
                q.push_back(ev);
            }
        });

        // 托盘图标（logo 解码为 RGBA）
        if let Some(n) = &native {
            if let Some((w, h, rgba)) = decode_logo_rgba() {
                n.set_tray(Some((w, h, rgba)));
            }
            // 全局快捷键（按配置注册，冲突只记警告）
            let shortcuts = byte_pass_core::vault::load_config().shortcuts;
            for (id, accel) in [
                (HK_SEARCH, shortcuts.quick_search.as_str()),
                (HK_ADD, shortcuts.quick_add.as_str()),
                (HK_LOCK, shortcuts.lock.as_str()),
                (HK_TOGGLE, shortcuts.toggle_window.as_str()),
            ] {
                if accel.is_empty() {
                    continue;
                }
                if let Err(e) = n.register_hotkey(id, accel) {
                    eprintln!("[byte-pass] 快捷键 {accel} 注册失败：{e}");
                    state.push_shortcut_warning(format!("{accel}：{e}"));
                }
            }
        }

        // 事件泵：200ms 消化队列；同时盯锁定代际（系统锁屏等路径也会锁，统一在此隐藏/清空）
        let pump_queue = queue.clone();
        let pump_state = state.clone();
        let mut last_epoch = state.lock_epoch();
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_millis(200)).await;
            let events: Vec<crate::win32::NativeEvent> = {
                let mut q = pump_queue.lock().unwrap();
                q.drain(..).collect()
            };
            let epoch = pump_state.lock_epoch();
            let locked = epoch != last_epoch;
            if locked {
                last_epoch = epoch;
            }
            let alive = this
                .update(cx, |this, cx| {
                    if locked {
                        this.hide_all();
                        if let Some((_, _, v)) = &this.search_win {
                            v.update(cx, |v, cx| v.reset(cx));
                        }
                        if let Some((_, _, v)) = &this.add_win {
                            v.update(cx, |v, _| v.pending_clear = true);
                        }
                    }
                    for ev in events {
                        this.on_native(ev, cx);
                    }
                })
                .is_ok();
            if !alive {
                break;
            }
        })
        .detach();

        Self {
            state,
            native,
            search_win: None,
            add_win: None,
            main_hwnd,
        }
    }

    /// 重新注册全局快捷键（设置保存后调用）；失败进 shortcut_warnings
    pub fn reload_shortcuts(&self) {
        let Some(n) = self.native.as_ref() else { return };
        let shortcuts = byte_pass_core::vault::load_config().shortcuts;
        for (id, accel) in [
            (HK_SEARCH, shortcuts.quick_search.as_str()),
            (HK_ADD, shortcuts.quick_add.as_str()),
            (HK_LOCK, shortcuts.lock.as_str()),
            (HK_TOGGLE, shortcuts.toggle_window.as_str()),
        ] {
            n.unregister_hotkey(id);
            if accel.is_empty() {
                continue;
            }
            if let Err(e) = n.register_hotkey(id, accel) {
                self.state.push_shortcut_warning(format!("{accel}：{e}"));
            }
        }
    }

    fn on_native(&mut self, ev: crate::win32::NativeEvent, cx: &mut Context<Self>) {
        use crate::win32::NativeEvent as E;
        match ev {
            E::Hotkey(HK_SEARCH) => {
                self.state.record_activity();
                self.toggle_search(cx);
            }
            E::Hotkey(HK_ADD) => {
                self.state.record_activity();
                self.toggle_add(cx);
            }
            E::Hotkey(HK_LOCK) | E::TrayMenu(crate::win32::TRAY_LOCK) => {
                self.state.lock();
                self.state.notify_locked();
                self.hide_all();
                // 清掉快速窗口的敏感内容
                if let Some((_, _, v)) = &self.search_win {
                    v.update(cx, |v, cx| v.reset(cx));
                }
                if let Some((_, _, v)) = &self.add_win {
                    v.update(cx, |v, _| v.pending_clear = true);
                }
                cx.notify();
            }
            E::Hotkey(HK_TOGGLE) | E::TrayClick | E::TrayMenu(crate::win32::TRAY_TOGGLE) => {
                self.state.record_activity();
                let visible = crate::win32::is_visible(self.main_hwnd);
                if visible {
                    crate::win32::hide(self.main_hwnd);
                } else {
                    crate::win32::show(self.main_hwnd, true);
                }
            }
            E::TrayMenu(crate::win32::TRAY_QUIT) => {
                self.state.lock();
                std::process::exit(0);
            }
            _ => {}
        }
    }

    fn hide_all(&mut self) {
        if let Some((hwnd, _, _)) = &self.search_win {
            crate::win32::hide(*hwnd);
        }
        if let Some((hwnd, _, _)) = &self.add_win {
            crate::win32::hide(*hwnd);
        }
    }

    #[allow(dead_code)]
    pub(crate) fn search_hwnd(&self) -> Option<crate::win32::Hwnd> {
        self.search_win.as_ref().map(|(h, _, _)| *h)
    }

    #[allow(dead_code)]
    pub(crate) fn add_hwnd(&self) -> Option<crate::win32::Hwnd> {
        self.add_win.as_ref().map(|(h, _, _)| *h)
    }

    fn toggle_search(&mut self, cx: &mut Context<Self>) {
        if let Some((hwnd, wh, view)) = &self.search_win {
            let (hwnd, wh, view) = (*hwnd, *wh, view.clone());
            if crate::win32::is_visible(hwnd) {
                crate::win32::hide(hwnd);
            } else {
                let _ = wh.update(cx, |_, window, cx| {
                    view.update(cx, |v, cx| v.on_show(window, cx));
                });
                crate::win32::show(hwnd, true);
            }
            return;
        }
        self.open_search(cx);
    }

    fn toggle_add(&mut self, cx: &mut Context<Self>) {
        if let Some((hwnd, wh, view)) = &self.add_win {
            let (hwnd, wh, view) = (*hwnd, *wh, view.clone());
            if crate::win32::is_visible(hwnd) {
                crate::win32::hide(hwnd);
            } else {
                let _ = wh.update(cx, |_, window, cx| {
                    view.update(cx, |v, cx| v.on_show(window, cx));
                });
                crate::win32::show(hwnd, true);
            }
            return;
        }
        self.open_add(cx);
    }

    fn open_search(&mut self, cx: &mut Context<Self>) {
        let state = self.state.clone();
        let hwnd_cell: Arc<Mutex<Option<crate::win32::Hwnd>>> = Arc::new(Mutex::new(None));
        let cell = hwnd_cell.clone();
        let options = quick_window_options("快速搜索", 680., 420.);
        let t = gpui_kit::open_window(options, cx, move |window, cx| {
            *cell.lock().unwrap() = Some(crate::win32::hwnd_of(window));
            // 关闭钮 = 隐藏（窗口常驻，快捷键再唤出）
            window.on_window_should_close(cx, |window, _| {
                crate::win32::hide(crate::win32::hwnd_of(window));
                false
            });
            cx.new(|cx| QuickSearch::new(state, window, cx))
        });
        cx.spawn(async move |this, cx| {
            match t.await {
                Ok((handle, view)) => {
                    this.update(cx, |this, _| {
                        let hwnd = hwnd_cell.lock().unwrap().unwrap_or(0);
                        this.search_win = Some((hwnd, handle, view));
                    })
                    .ok();
                }
                Err(e) => eprintln!("[byte-pass] 打开快速搜索失败：{e}"),
            }
        })
        .detach();
    }

    fn open_add(&mut self, cx: &mut Context<Self>) {
        let state = self.state.clone();
        let hwnd_cell: Arc<Mutex<Option<crate::win32::Hwnd>>> = Arc::new(Mutex::new(None));
        let cell = hwnd_cell.clone();
        let options = quick_window_options("快速添加", 480., 400.);
        let t = gpui_kit::open_window(options, cx, move |window, cx| {
            *cell.lock().unwrap() = Some(crate::win32::hwnd_of(window));
            window.on_window_should_close(cx, |window, _| {
                crate::win32::hide(crate::win32::hwnd_of(window));
                false
            });
            cx.new(|cx| QuickAdd::new(state, window, cx))
        });
        cx.spawn(async move |this, cx| {
            match t.await {
                Ok((handle, view)) => {
                    this.update(cx, |this, _| {
                        let hwnd = hwnd_cell.lock().unwrap().unwrap_or(0);
                        this.add_win = Some((hwnd, handle, view));
                    })
                    .ok();
                }
                Err(e) => eprintln!("[byte-pass] 打开快速添加失败：{e}"),
            }
        })
        .detach();
    }
}

fn quick_window_options(title: &'static str, w: f32, h: f32) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(220.), px(160.)),
            size: size(px(w), px(h)),
        })),
        focus: true,
        kind: WindowKind::PopUp,
        is_resizable: false,
        is_minimizable: false,
        window_min_size: Some(size(px(w), px(h))),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: true,
            traffic_light_position: None,
        }),
        ..Default::default()
    }
}

/// 解码内嵌 logo 为托盘要的 RGBA
fn decode_logo_rgba() -> Option<(u32, u32, Vec<u8>)> {
    let img = image::load_from_memory(crate::assets::logo_png()).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Some((w, h, img.into_raw()))
}

// ===== 快速搜索 =====

pub struct QuickSearch {
    state: Arc<AppState>,
    input: Entity<InputState>,
    results: Vec<Entry>,
    selected: usize,
    subs: Vec<Subscription>,
}

impl QuickSearch {
    fn new(state: Arc<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("搜索条目，回车复制密码，Esc 关闭…"));
        let fh = input.focus_handle(cx);
        window.on_next_frame(move |window, cx| window.focus(&fh, cx));
        let mut this = Self {
            state,
            input,
            results: Vec::new(),
            selected: 0,
            subs: Vec::new(),
        };
        this.subs.push(cx.subscribe_in(&this.input.clone(), window, |this, _, _ev: &InputEvent, window, cx| {
            this.search(window, cx);
        }));
        // 键盘：上下选择、回车复制密码、Ctrl+U 用户名、Ctrl+T 验证码、Ctrl+B/Ctrl+Enter 开网址、Esc 隐藏
        this.subs.push(cx.observe_keystrokes(|this, ev: &KeystrokeEvent, window, cx| {
            this.state.record_activity();
            let ctrl = ev.keystroke.modifiers.control;
            match (ev.keystroke.key.as_str(), ctrl) {
                ("escape", _) => {
                    crate::win32::hide(crate::win32::hwnd_of(window));
                }
                ("up", false) => {
                    if this.selected > 0 {
                        this.selected -= 1;
                        cx.notify();
                    }
                }
                ("down", false) => {
                    if this.selected + 1 < this.results.len() {
                        this.selected += 1;
                        cx.notify();
                    }
                }
                ("enter", false) => {
                    if let Some(e) = this.results.get(this.selected) {
                        clipboard::copy(&e.password, 20);
                        crate::win32::hide(crate::win32::hwnd_of(window));
                    }
                }
                ("enter", true) | ("b", true) => {
                    if let Some(e) = this.results.get(this.selected) {
                        if !e.url.is_empty() {
                            crate::win32::open_url(&e.url);
                            crate::win32::hide(crate::win32::hwnd_of(window));
                        }
                    }
                }
                ("u", true) => {
                    if let Some(e) = this.results.get(this.selected) {
                        clipboard::copy(&e.username, 20);
                    }
                }
                ("t", true) => {
                    if let Some(e) = this.results.get(this.selected) {
                        if let Some((code, _)) = crate::screens::totp::code_now(&e.totp_secret) {
                            clipboard::copy(&code, 30);
                        }
                    }
                }
                _ => {}
            }
        }));
        this.search(window, cx);
        this
    }

    /// 锁定时清空敏感结果
    fn reset(&mut self, cx: &mut Context<Self>) {
        self.results.clear();
        self.selected = 0;
        cx.notify();
    }

    /// 每次唤出：清空上次查询与结果并聚焦输入框（对齐 Tauri 版 quick-search:show）
    fn on_show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.record_activity();
        self.input.update(cx, |s, cx| s.set_value("", window, cx));
        self.results.clear();
        self.selected = 0;
        let fh = self.input.focus_handle(cx);
        window.focus(&fh, cx);
        cx.notify();
    }

    fn search(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let kw = self.input.read(cx).value().trim().to_string();
        let v = self.state.vault.lock().unwrap();
        self.results = commands::search_entries(
            &v.entries,
            &SearchQuery {
                keyword: kw,
                category: None,
                include_archived: false,
            },
        );
        self.selected = 0;
        cx.notify();
    }
}

impl Render for QuickSearch {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let mut list = div().flex().flex_col().gap_1();
        for (i, e) in self.results.iter().enumerate().take(12) {
            let selected = i == self.selected;
            list = list.child(
                div()
                    .id(format!("qs-{i}"))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .h(px(36.))
                    .rounded(px(RAD_SM))
                    .bg(if selected { p.primary_bg } else { hsla(0., 0., 0., 0.) })
                    .cursor_pointer()
                    .child(icon(IconName::KeyRound, 13.).text_color(p.text_tertiary))
                    .child(text(e.title.clone()).text_size(px(13.)).text_color(p.text_primary))
                    .child(ellipsis(e.username.clone()).flex_1().text_size(px(12.)).text_color(p.text_secondary))
                    .when(!e.totp_secret.is_empty(), |d| {
                        d.child(text("TOTP").text_size(px(10.)).text_color(p.primary))
                    })
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.selected = i;
                        if let Some(e) = this.results.get(i) {
                            clipboard::copy(&e.password, 20);
                        }
                        crate::win32::hide(crate::win32::hwnd_of(window));
                    })),
            );
        }
        div()
            .id("quick-search")
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .bg(p.bg_surface)
            .child(cx.new(|cx| TextInput::new(self.input.clone(), window, cx)))
            .child(list)
            .child(
                text("↑↓ 选择 · Enter 复制密码 · Esc 关闭")
                    .text_size(px(11.))
                    .text_color(p.text_tertiary),
            )
            .child(crate::activity::mouse_probe(self.state.clone()))
    }
}

// ===== 快速添加 =====

pub struct QuickAdd {
    state: Arc<AppState>,
    title: Entity<InputState>,
    username: Entity<InputState>,
    /// 用户名输入框 + 常用资料前缀联想
    user_suggest: Entity<PrefixSuggest>,
    password: Entity<InputState>,
    url: Entity<InputState>,
    /// 锁定后待清空表单（set_value 需要 window，在 render 里做）
    pending_clear: bool,
    _subs: Vec<Subscription>,
}

impl QuickAdd {
    fn new(state: Arc<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let title_input = cx.new(|cx| InputState::new(window, cx).placeholder("标题 *"));
        let fh = title_input.focus_handle(cx);
        window.on_next_frame(move |window, cx| window.focus(&fh, cx));
        let username = cx.new(|cx| InputState::new(window, cx).placeholder("用户名"));
        let user_suggest = cx.new(|cx| PrefixSuggest::new(state.clone(), username.clone(), window, cx));
        let mut this = Self {
            state,
            title: title_input,
            username,
            user_suggest,
            password: cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("密码 *")),
            url: cx.new(|cx| InputState::new(window, cx).placeholder("网址")),
            pending_clear: false,
            _subs: Vec::new(),
        };
        // 键盘：Esc 隐藏、Ctrl+Enter 保存（对齐 Tauri 版提示）
        this._subs.push(cx.observe_keystrokes(|this, ev: &KeystrokeEvent, window, cx| {
            this.state.record_activity();
            match (ev.keystroke.key.as_str(), ev.keystroke.modifiers.control) {
                ("escape", _) => crate::win32::hide(crate::win32::hwnd_of(window)),
                ("enter", true) => this.save(window, cx),
                _ => {}
            }
        }));
        this
    }

    /// 每次唤出：清空表单并聚焦标题（对齐 Tauri 版 quick-add:show）
    fn on_show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.record_activity();
        for s in [&self.title, &self.username, &self.password, &self.url] {
            s.update(cx, |s, cx| s.set_value("", window, cx));
        }
        let fh = self.title.focus_handle(cx);
        window.focus(&fh, cx);
        cx.notify();
    }

    /// 清空表单（由管理器在锁定时置 pending_clear，render 里有 window 才能 set_value）
    fn do_pending_clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for s in [&self.title, &self.username, &self.password, &self.url] {
            s.update(cx, |s, cx| s.set_value("", window, cx));
        }
        self.pending_clear = false;
        cx.notify();
    }

    fn generate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pw = commands::generate_password(&Default::default());
        self.password.update(cx, |s, cx| s.set_value(pw, window, cx));
        cx.notify();
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = self.title.read(cx).value().trim().to_string();
        let password = self.password.read(cx).value().to_string();
        if title.is_empty() {
            toast(window, cx, Toast::Error, "标题不能为空");
            return;
        }
        if password.chars().count() < 8 {
            toast(window, cx, Toast::Error, "密码至少 8 位");
            return;
        }
        let input = EntryInput {
            title,
            username: self.username.read(cx).value().trim().to_string(),
            password,
            url: self.url.read(cx).value().trim().to_string(),
            note: String::new(),
            totp_secret: String::new(),
            category: String::new(),
            tags: Vec::new(),
            favorite: false,
        };
        let result = {
            let mut v = self.state.vault.lock().unwrap();
            commands::add_entry(&mut v.entries, input)
        };
        match result {
            Ok(_) => {
                if let Err(e) = self.state.save_now() {
                    toast(window, cx, Toast::Error, e);
                    return;
                }
                self.state.notify_vault_replaced();
                for s in [&self.title, &self.username, &self.password, &self.url] {
                    s.update(cx, |s, cx| s.set_value("", window, cx));
                }
                crate::win32::hide(crate::win32::hwnd_of(window));
                cx.notify();
            }
            Err(e) => {
                toast(window, cx, Toast::Error, e.to_string());
                cx.notify();
            }
        }
    }
}

impl Render for QuickAdd {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.pending_clear {
            self.do_pending_clear(window, cx);
        }
        let p = cx.palette();
        div()
            .id("quick-add")
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .bg(p.bg_surface)
            .child(
                text("快速添加")
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_primary),
            )
            .child(cx.new(|cx| TextInput::new(self.title.clone(), window, cx)))
            .child(self.user_suggest.clone())
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(div().flex_1().child(cx.new(|cx| TextInput::new(self.password.clone(), window, cx).mask_toggle())))
                    .child(Button::new("qa-gen", "生成").small().on_click(cb0(cx, |this, window, cx| {
                        this.generate(window, cx);
                    }))),
            )
            .child(cx.new(|cx| TextInput::new(self.url.clone(), window, cx)))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(Button::new("qa-save", "保存").primary().on_click(cb0(cx, |this, window, cx| {
                        this.save(window, cx);
                    }))),
            )
            .child(
                text("Esc 取消 · 保存后自动清空")
                    .text_size(px(11.))
                    .text_color(p.text_tertiary),
            )
            .child(crate::activity::mouse_probe(self.state.clone()))
    }
}
