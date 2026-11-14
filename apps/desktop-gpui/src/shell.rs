//! shell —— 应用外壳：画布 + 两块悬浮圆角面板，对齐 AppLayout.vue。
//!
//! ```text
//! app-layout（flex ROW，画布留缝 8/10/10/8，gap 8）
//!   ├── Sidebar   全高面板：logo header + 分组导航（200px / 折叠 60px）
//!   └── .app-right（flex COLUMN，gap 8）
//!       ├── Navbar      45px 面板：收缩钮 + 面包屑 ‖ 保险库切换 ‖ 锁定/主题/设置 + 窗口控制
//!       └── .app-content 内容面板（各屏幕 fullsize 挂载）
//! ```
//! 解锁页（专注模式）隐藏侧栏，导航栏换成顶部条（主题 + 窗口控制）。

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::events::AppEvent;
use crate::prefs::{Prefs, WindowRect};
use crate::route::{Route, GROUPS, TOP_ITEMS};
use crate::screens::{
    AuditScreen, CommonFieldsScreen, DocsScreen, FlagKind, FlagListScreen, ListScreen, MetaKind, MetaManagerScreen,
    SettingsScreen, TrashScreen, UnlockScreen,
};
use crate::screens::unlock::Mode as UnlockMode;
use crate::state::AppState;
use crate::style::*;
use crate::theme;
use crate::wallpaper;
use crate::widgets::*;

pub struct App {
    state: Arc<AppState>,
    prefs: Prefs,
    prefs_path: Option<PathBuf>,
    route: Route,
    /// Zen 沉浸全屏
    zen: bool,
    /// 悬停中的侧栏项（全局菜单下标）
    hover_nav: Option<usize>,
    /// 保险库切换浮层
    vault_popover: bool,
    vault_popover_bounds: Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
    /// 待解锁的保险库名（切换保险库时暂存）
    pending_vault: Option<String>,
    /// 解锁页模式（选库 / 解锁 / 首次创建）
    unlock_mode: UnlockMode,
    /// 内容面板位置（文档页内嵌 webview 定位用）
    docs_bounds: Rc<std::cell::Cell<Option<Bounds<Pixels>>>>,
    /// 文档站基址缓存（进文档页时解析一次，避免每帧查文件系统）
    docs_base: Option<String>,
    // 屏幕实体（懒建缓存）
    unlock: Option<Entity<UnlockScreen>>,
    list: Option<Entity<ListScreen>>,
    favorites: Option<Entity<FlagListScreen>>,
    archive: Option<Entity<FlagListScreen>>,
    audit: Option<Entity<AuditScreen>>,
    tools: Option<Entity<crate::screens::generator::ToolsScreen>>,
    trash: Option<Entity<TrashScreen>>,
    categories: Option<Entity<MetaManagerScreen>>,
    tags: Option<Entity<MetaManagerScreen>>,
    common: Option<Entity<CommonFieldsScreen>>,
    docs: Option<Entity<DocsScreen>>,
    settings: Option<Entity<SettingsScreen>>,
    subs: Vec<Subscription>,
    /// 自动锁定巡检
    auto_lock_task: Option<Task<()>>,
}

impl App {
    pub fn new(
        state: Arc<AppState>,
        prefs: Prefs,
        prefs_path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut subs = Vec::new();

        // Esc：退出 Zen 全屏
        subs.push(cx.observe_keystrokes(|this, ev: &KeystrokeEvent, window, cx| {
            // 键盘输入刷新自动锁定的闲置计时
            this.state.record_activity();
            if ev.keystroke.key.as_str() == "escape" && (this.zen || window.is_fullscreen()) {
                this.zen = false;
                if window.is_fullscreen() {
                    window.toggle_fullscreen();
                }
                cx.notify();
            }
        }));
        // 壁纸：设置变了要落盘 + 重刷主题；成品图就绪 / 缩略图到了只需重画
        if let Some(w) = wallpaper::get(cx) {
            subs.push(cx.subscribe(&w, |this, _, ev: &wallpaper::Event, cx| {
                let wallpaper::Event::Changed(p) = ev;
                this.prefs.wallpaper = p.clone();
                this.save_prefs();
                theme::apply(cx, &theme::palette_for(&this.prefs));
                cx.refresh_windows();
            }));
            subs.push(cx.observe(&w, |_, _, cx| cx.notify()));
        }
        // 系统关窗（Alt+F4）：落盘窗口位置；「关闭后最小化到托盘」时只藏窗口
        let weak = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            !weak.update(cx, |this, cx| this.on_close_requested(window, cx)).unwrap_or(true)
        });

        // 外部锁定（系统锁屏 / 睡眠）→ 切回解锁页
        let weak = cx.entity().downgrade();
        let state_for_lock = state.clone();
        state.set_on_locked(Arc::new(move || {
            // 回调来自任意线程：只置脏，界面侧轮询兜底；有 GPUI 句柄时直接唤醒
            let _ = &weak;
            let _ = &state_for_lock;
        }));

        let mut this = Self {
            state,
            prefs,
            prefs_path,
            route: Route::Unlock,
            zen: false,
            hover_nav: None,
            vault_popover: false,
            vault_popover_bounds: Rc::new(std::cell::Cell::new(None)),
            pending_vault: None,
            unlock_mode: UnlockMode::Select,
            docs_bounds: Rc::new(std::cell::Cell::new(None)),
            docs_base: None,
            unlock: None,
            list: None,
            favorites: None,
            archive: None,
            audit: None,
            tools: None,
            trash: None,
            categories: None,
            tags: None,
            common: None,
            docs: None,
            settings: None,
            subs,
            auto_lock_task: None,
        };
        this.sync_unlock_mode();
        this.start_auto_lock(cx);
        this
    }

    /// 未解锁 → 解锁页；已解锁在主界面
    fn locked(&self) -> bool {
        self.state.vault.lock().map(|v| v.is_locked).unwrap_or(true)
    }

    fn sync_unlock_mode(&mut self) {
        if !self.locked() {
            return;
        }
        if self.unlock_mode == UnlockMode::Unlock {
            return; // 已在解锁流程（含自动锁定后的回显）
        }
        let vaults = byte_pass_core::vault::list_vaults();
        self.unlock_mode = if vaults.is_empty() {
            UnlockMode::Create
        } else if self.pending_vault.is_some() || vaults.len() == 1 {
            UnlockMode::Unlock
        } else {
            UnlockMode::Select
        };
    }

    fn save_prefs(&self) {
        self.prefs.save(self.prefs_path.as_deref());
    }

    /// 不经关窗回调的退出（托盘「退出」）：先把窗口位置落盘
    pub(crate) fn save_for_quit(&mut self, window: &Window) {
        self.remember_bounds(window);
        self.save_prefs();
    }

    /// 关闭请求（导航栏关闭钮 / Alt+F4）。关到托盘 = 落盘后只藏主窗口，返回 true 表示拦下关闭
    fn on_close_requested(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        self.remember_bounds(window);
        self.save_prefs();
        if !self.prefs_hide_to_tray() {
            return false;
        }
        crate::win32::hide(crate::win32::hwnd_of(window));
        true
    }

    fn prefs_hide_to_tray(&self) -> bool {
        byte_pass_core::vault::load_config().hide_to_tray
    }

    fn remember_bounds(&mut self, window: &Window) {
        if let WindowBounds::Windowed(b) = window.window_bounds() {
            self.prefs.window = Some(WindowRect {
                x: b.origin.x.into(),
                y: b.origin.y.into(),
                w: b.size.width.into(),
                h: b.size.height.into(),
            });
        }
    }

    pub fn state(&self) -> &Arc<AppState> {
        &self.state
    }

    pub fn route(&self) -> &Route {
        &self.route
    }

    // ===== 导航 =====

    pub fn go(&mut self, route: Route, _window: &mut Window, cx: &mut Context<Self>) {
        if self.route == route {
            return;
        }
        // 「文档」是可选功能：未开启时没有入口，也不允许被路由进去
        if route == Route::Docs && !self.prefs.docs_enabled {
            return;
        }
        // 锁定时只能待在解锁页
        if self.locked() && !route.is_focus() {
            self.route = Route::Unlock;
            self.sync_unlock_mode();
            cx.notify();
            return;
        }
        self.route = route;
        self.vault_popover = false;
        cx.notify();
    }

    fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        // 明暗按钮总是落到显式值（auto 时按当前解析结果取反）
        let now_dark = self.prefs.mode() == Mode::Dark;
        self.prefs.mode = if now_dark { "light" } else { "dark" }.into();
        self.save_prefs();
        self.retheme(cx);
    }

    fn retheme(&mut self, cx: &mut Context<Self>) {
        theme::apply(cx, &theme::palette_for(&self.prefs));
        // 内嵌文档站跟随明暗
        crate::webview::set_theme(self.prefs.mode() == Mode::Dark);
        cx.refresh_windows();
    }

    /// 「内置文档」开关落地。开：起本地静态服务并预热内嵌浏览器（进文档页即显）；
    /// 关：销毁内嵌浏览器、停掉服务、丢掉文档页缓存，正在文档页则回设置页。
    fn set_docs_enabled(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        if enabled {
            self.docs_base = crate::docs_server::ensure_running();
            if let Some(base) = self.docs_base.clone() {
                crate::webview::prewarm(crate::win32::hwnd_of(window), &base);
            }
        } else {
            self.docs_base = None;
            crate::webview::shutdown();
            crate::docs_server::stop();
            self.docs = None;
            if self.route == Route::Docs {
                self.route = Route::Settings;
            }
        }
        cx.notify();
    }

    fn close_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.on_close_requested(window, cx) {
            return; // 藏到托盘
        }
        self.auto_lock_task = None;
        cx.quit();
    }

    pub fn quit_app(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.save_for_quit(window);
        self.auto_lock_task = None;
        cx.quit();
    }

    fn lock_vault(&mut self, cx: &mut Context<Self>) {
        self.state.lock();
        self.pending_vault = None;
        self.unlock_mode = UnlockMode::Select;
        self.release_screens();
        self.route = Route::Unlock;
        self.sync_unlock_mode();
        cx.notify();
    }

    /// 锁定后放掉持有明文的屏幕实体
    fn release_screens(&mut self) {
        self.list = None;
        self.favorites = None;
        self.archive = None;
        self.audit = None;
        self.trash = None;
        self.categories = None;
        self.tags = None;
        self.common = None;
    }

    fn on_event(&mut self, ev: &AppEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev {
            AppEvent::Navigate(r) => self.go(r.clone(), window, cx),
            AppEvent::VaultUnlocked => {
                self.pending_vault = None;
                self.unlock_mode = UnlockMode::Select;
                self.release_screens();
                self.route = Route::List;
                cx.notify();
            }
            AppEvent::VaultLocked => {
                self.unlock_mode = UnlockMode::Unlock;
                self.lock_vault(cx);
            }
            AppEvent::DataChanged => cx.notify(),
        }
    }

    // ===== 自动锁定 =====

    fn start_auto_lock(&mut self, cx: &mut Context<Self>) {
        self.auto_lock_task = Some(cx.spawn(async move |this, cx| loop {
            // 500ms 轮询：外部锁定（系统锁屏）时尽快切回解锁页
            cx.background_executor().timer(Duration::from_millis(500)).await;
            if this.update(cx, |this, cx| this.check_auto_lock(cx)).is_err() {
                break;
            }
        }));
    }

    fn check_auto_lock(&mut self, cx: &mut Context<Self>) {
        // 跨源数据变更（快速添加 / 同步推送）：置脏即刷新
        if self.state.take_dirty() {
            cx.notify();
        }
        if self.locked() {
            // 外部锁定（系统锁屏等）：切回解锁页
            if !self.route.is_focus() {
                self.release_screens();
                self.route = Route::Unlock;
                self.sync_unlock_mode();
                cx.notify();
            }
            return;
        }
        let minutes = byte_pass_core::vault::load_config().auto_lock_minutes;
        if minutes == 0 {
            return;
        }
        // 按「距上次操作本应用」计时：使用其他程序期间也继续倒计时，避免实际闲置仍不锁
        if self.state.should_auto_lock(minutes) {
            eprintln!("[byte-pass] 闲置超时，自动锁定保险库");
            self.lock_vault(cx);
        }
    }

    // ===== 屏幕懒建 =====

    fn unlock_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<UnlockScreen> {
        if let Some(s) = &self.unlock {
            return s.clone();
        }
        let pending = self.pending_vault.clone();
        let mode = self.unlock_mode;
        let state = self.state.clone();
        let s = cx.new(|cx| UnlockScreen::new(state, pending, mode, window, cx));
        let weak = cx.entity().downgrade();
        self.subs.push(cx.subscribe_in(&s, window, move |this, _, ev, window, cx| {
            let _ = weak.clone();
            this.on_event(ev, window, cx);
        }));
        self.unlock = Some(s.clone());
        s
    }

    fn list_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<ListScreen> {
        if let Some(s) = &self.list {
            return s.clone();
        }
        let state = self.state.clone();
        let s = cx.new(|cx| ListScreen::new(state, window, cx));
        self.subs.push(cx.subscribe_in(&s, window, |this, _, ev, window, cx| {
            this.on_event(ev, window, cx);
        }));
        self.list = Some(s.clone());
        s
    }

    fn flag_screen(&mut self, kind: FlagKind, window: &mut Window, cx: &mut Context<Self>) -> Entity<FlagListScreen> {
        let cache = match kind {
            FlagKind::Favorites => &mut self.favorites,
            FlagKind::Archive => &mut self.archive,
        };
        if let Some(s) = cache {
            return s.clone();
        }
        let state = self.state.clone();
        let s = cx.new(|cx| FlagListScreen::new(state, kind, window, cx));
        self.subs.push(cx.subscribe_in(&s, window, |this, _, ev, window, cx| {
            this.on_event(ev, window, cx);
        }));
        *cache = Some(s.clone());
        s
    }

    fn audit_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<AuditScreen> {
        if let Some(s) = &self.audit {
            return s.clone();
        }
        let state = self.state.clone();
        let s = cx.new(|cx| AuditScreen::new(state, window, cx));
        self.subs.push(cx.subscribe_in(&s, window, |this, _, ev, window, cx| {
            this.on_event(ev, window, cx);
        }));
        self.audit = Some(s.clone());
        s
    }

    fn tools_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<crate::screens::generator::ToolsScreen> {
        if let Some(s) = &self.tools {
            return s.clone();
        }
        let state = self.state.clone();
        let s = cx.new(|cx| crate::screens::generator::ToolsScreen::new(state, window, cx));
        self.subs.push(cx.subscribe_in(&s, window, |this, _, ev, window, cx| {
            this.on_event(ev, window, cx);
        }));
        self.tools = Some(s.clone());
        s
    }

    fn trash_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<TrashScreen> {
        if let Some(s) = &self.trash {
            return s.clone();
        }
        let state = self.state.clone();
        let s = cx.new(|cx| TrashScreen::new(state, window, cx));
        self.subs.push(cx.subscribe_in(&s, window, |this, _, ev, window, cx| {
            this.on_event(ev, window, cx);
        }));
        self.trash = Some(s.clone());
        s
    }

    fn meta_screen(&mut self, kind: MetaKind, window: &mut Window, cx: &mut Context<Self>) -> Entity<MetaManagerScreen> {
        let cache = match kind {
            MetaKind::Category => &mut self.categories,
            MetaKind::Tag => &mut self.tags,
        };
        if let Some(s) = cache {
            return s.clone();
        }
        let state = self.state.clone();
        let s = cx.new(|cx| MetaManagerScreen::new(state, kind, window, cx));
        self.subs.push(cx.subscribe_in(&s, window, |this, _, ev, window, cx| {
            this.on_event(ev, window, cx);
        }));
        *cache = Some(s.clone());
        s
    }

    fn common_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<CommonFieldsScreen> {
        if let Some(s) = &self.common {
            return s.clone();
        }
        let state = self.state.clone();
        let s = cx.new(|cx| CommonFieldsScreen::new(state, window, cx));
        self.subs.push(cx.subscribe_in(&s, window, |this, _, ev, window, cx| {
            this.on_event(ev, window, cx);
        }));
        self.common = Some(s.clone());
        s
    }

    fn docs_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<DocsScreen> {
        if let Some(s) = &self.docs {
            return s.clone();
        }
        let s = cx.new(|cx| DocsScreen::new(window, cx));
        self.subs.push(cx.subscribe_in(&s, window, |this, _, ev, window, cx| {
            this.on_event(ev, window, cx);
        }));
        self.docs = Some(s.clone());
        s
    }

    fn settings_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<SettingsScreen> {
        if let Some(s) = &self.settings {
            return s.clone();
        }
        let state = self.state.clone();
        let prefs = self.prefs.clone();
        let s = cx.new(|cx| SettingsScreen::new(state, prefs, window, cx));
        self.subs.push(cx.subscribe_in(&s, window, |this, screen, ev, window, cx| match ev {
            crate::screens::settings::SettingsEvent::Retheme => {
                // 设置页只负责主题预设 / 动画；明暗由导航栏按钮维护，不能拿旧克隆覆盖
                let sp = screen.read(cx).prefs();
                this.prefs.theme_preset = sp.theme_preset.clone();
                this.prefs.motion = sp.motion.clone();
                this.save_prefs();
                this.retheme(cx);
            }
            crate::screens::settings::SettingsEvent::SyncNic => {
                let sp = screen.read(cx).prefs();
                this.prefs.sync_nic = sp.sync_nic.clone();
                this.save_prefs();
            }
            crate::screens::settings::SettingsEvent::Docs(enabled) => {
                this.prefs.docs_enabled = *enabled;
                this.save_prefs();
                this.set_docs_enabled(*enabled, window, cx);
            }
            crate::screens::settings::SettingsEvent::App(e) => this.on_event(e, window, cx),
        }));
        self.settings = Some(s.clone());
        s
    }

    // ===== 侧栏 =====

    fn nav_item_base(
        &self,
        p: &Palette,
        idx: usize,
        active: bool,
        icon_name: IconName,
        label: &'static str,
        top: bool,
        target: Option<Route>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let collapsed = self.prefs.sidebar_collapsed;
        let hover = self.hover_nav == Some(idx);
        let bg = if active {
            p.nav_active()
        } else if hover {
            p.nav_hover()
        } else {
            hsla(0., 0., 0., 0.)
        };
        let emph = active || hover;
        let weight = match (active, top) {
            (true, _) => FontWeight(550.),
            (false, true) => FontWeight::MEDIUM,
            (false, false) => FontWeight::NORMAL,
        };
        div()
            .id(format!("nav-{idx}"))
            .flex()
            .items_center()
            .when(collapsed, |d| d.justify_center().px(px(10.)))
            .when(!collapsed, |d| {
                let pad = if top { 12. } else { 8. };
                d.gap_2().px(px(pad))
            })
            .h(px(30.))
            .mb(px(2.))
            .rounded(px(RAD_LG))
            .bg(bg)
            .cursor_pointer()
            .child(icon(icon_name, 15.).text_color(if emph { p.text_primary } else { p.text_tertiary }))
            .when(!collapsed, |d| {
                d.child(
                    text(label)
                        .text_size(px(13.))
                        .font_weight(weight)
                        .text_color(if emph { p.text_primary } else { p.text_secondary }),
                )
            })
            .on_hover(cx.listener(move |this, hov: &bool, _, cx| {
                let next = (*hov).then_some(idx);
                if this.hover_nav != next {
                    this.hover_nav = next;
                    cx.notify();
                }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                if let Some(next) = target.clone() {
                    this.go(next, window, cx);
                }
            }))
    }

    fn render_sidebar(&self, cx: &mut Context<Self>) -> Div {
        let p = cx.palette();
        let collapsed = self.prefs.sidebar_collapsed;

        let mut nav = div().id("sidebar-nav").flex_1().min_h_0().overflow_y_scroll().p_2();
        let mut idx = 0usize;
        for item in TOP_ITEMS {
            let active = self.route.nav_key() == item.key;
            nav = nav.child(self.nav_item_base(
                &p,
                idx,
                active,
                item.icon,
                item.label,
                true,
                Some(Route::for_key(item.key)),
                cx,
            ));
            idx += 1;
        }
        for (n, (group, items)) in GROUPS.iter().enumerate() {
            if !collapsed {
                // 小标题仅视觉分隔；首组上内边距收紧
                nav = nav.child(
                    div()
                        .id(format!("nav-group-{n}"))
                        .px(px(10.))
                        .pt(px(if n == 0 { 6. } else { 14. }))
                        .pb(px(4.))
                        .child(
                            text(*group)
                                .text_size(px(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.text_tertiary),
                        ),
                );
            }
            for item in items.iter() {
                // 「文档」是可选功能：未开启时不显示入口
                if item.key == "/docs" && !self.prefs.docs_enabled {
                    continue;
                }
                let active = self.route.nav_key() == item.key;
                nav = nav.child(self.nav_item_base(
                    &p,
                    idx,
                    active,
                    item.icon,
                    item.label,
                    false,
                    Some(Route::for_key(item.key)),
                    cx,
                ));
                idx += 1;
            }
        }

        let width = if collapsed { SIDEBAR_W } else { SIDEBAR_W_EXPANDED };
        shell_panel(&p, self.zen, p.bg_surface)
            .w(px(width))
            .flex_none()
            .flex()
            .flex_col()
            // logo header（高度同 navbar）
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(NAVBAR_H))
                    .flex_none()
                    .border_b_1()
                    .border_color(p.border_light)
                    .when(collapsed, |d| d.justify_center())
                    .when(!collapsed, |d| d.gap_2().px(px(16.)))
                    .child(
                        img(crate::assets::LOGO)
                            .flex_none()
                            .size(px(26.))
                            .object_fit(ObjectFit::Contain),
                    )
                    .when(!collapsed, |d| {
                        d.child(
                            text("byte-pass")
                                .text_size(px(14.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(p.text_primary),
                        )
                    }),
            )
            .child(nav)
    }

    /// 保险库切换徽标（Navbar 中间）：点击浮层列出全部保险库
    fn render_vault_switcher(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = cx.palette();
        let name = self
            .state
            .vault
            .lock()
            .ok()
            .map(|v| v.vault_name.clone())
            .unwrap_or_default();
        let label = if name.is_empty() { "选择保险库".to_string() } else { name };
        let badge = div()
            .id("vault-switcher")
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(10.))
            .py(px(4.))
            .rounded(px(RAD_MD))
            .border_1()
            .border_color(p.border_light)
            .bg(p.bg_elevated)
            .cursor_pointer()
            .occlude()
            .child(icon(IconName::Lock, 12.).text_color(p.text_tertiary))
            .child(text(label).text_size(px(12.)).text_color(p.text_primary))
            .child(icon(IconName::ChevronDown, 10.).opacity(0.5))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.vault_popover = !this.vault_popover;
                cx.notify();
            }));
        div()
            .on_children_prepainted(track_bounds(&self.vault_popover_bounds))
            .child(badge)
            .into_any_element()
    }

    /// 保险库切换菜单：渲染在面板外的浮层里，避免被导航栏的圆角裁剪
    fn vault_menu_layer(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.vault_popover {
            return None;
        }
        let b = self.vault_popover_bounds.get()?;
        let p = cx.palette();
        let active_name = self
            .state
            .vault
            .lock()
            .ok()
            .map(|s| s.vault_name.clone())
            .unwrap_or_default();
        let anchor = Bounds { origin: point(b.origin.x, b.bottom() + px(4.)), size: size(b.size.width, px(0.)) };
        let win = window.bounds().size;
        let mask = overlay(
            div()
                .id("vault-menu-mask")
                .w(win.width)
                .h(win.height)
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    this.vault_popover = false;
                    cx.notify();
                })),
        );
        let mut menu = div()
            .id("vault-menu")
            .w(px(220.))
            .py(px(6.))
            .rounded(px(RAD_MD))
            .border_1()
            .border_color(p.border_light)
            .bg(p.bg_elevated)
            .shadow(p.shadow_md())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        for v in byte_pass_core::vault::list_vaults() {
            let is_active = v.name == active_name;
            let name = v.name.clone();
            let hint = v.hint.clone();
            menu = menu.child(
                div()
                    .id(format!("vault-{name}"))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py(px(6.))
                    .cursor_pointer()
                    .child(text(name.clone()).text_size(px(13.)).text_color(p.text_primary))
                    .when(!hint.is_empty(), |d| {
                        d.child(text(hint).text_size(px(11.)).text_color(p.text_tertiary))
                    })
                    .when(is_active, |d| d.child(icon(IconName::Check, 12.).text_color(p.primary)))
                    .hover(|s| s.bg(p.hover))
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.vault_popover = false;
                        // 切换保险库 = 锁定当前 + 记下目标去解锁页
                        this.state.lock();
                        this.release_screens();
                        this.pending_vault = Some(name.clone());
                        this.unlock_mode = UnlockMode::Unlock;
                        this.route = Route::Unlock;
                        this.unlock = None;
                        cx.notify();
                    })),
            );
        }
        menu = menu.child(
            div()
                .id("vault-new")
                .flex()
                .items_center()
                .gap_2()
                .px_3()
                .py(px(6.))
                .cursor_pointer()
                .child(icon(IconName::Plus, 12.).text_color(p.primary))
                .child(text("新建保险库").text_size(px(13.)).text_color(p.primary))
                .hover(|s| s.bg(p.hover))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    this.vault_popover = false;
                    this.unlock_mode = UnlockMode::Create;
                    this.route = Route::Unlock;
                    this.unlock = None;
                    cx.notify();
                })),
        );
        // 浮层必须脱离文档流：直接作为根 flex 子项会多占一个 gap，右栏随之收窄 8px，
        // 开合菜单时整页会左右跳一下（表现为闪屏）
        Some(div().absolute().inset_0().child(mask).child(popover_below(anchor, menu)).into_any_element())
    }

    fn render_navbar(&self, cx: &mut Context<Self>) -> Div {
        let p = cx.palette();
        let collapsed = self.prefs.sidebar_collapsed;

        shell_panel(&p, self.zen, p.bg_surface)
            .h(px(NAVBAR_H))
            .flex_none()
            .flex()
            .items_center()
            .px(px(16.))
            // 整条是拖拽区（对标 data-tauri-drag-region）
            .window_control_area(WindowControlArea::Drag)
            .child(
                toggle_btn(
                    &p,
                    "btn-sidebar",
                    if collapsed { IconName::PanelLeftOpen } else { IconName::PanelLeftClose },
                )
                .occlude()
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| {
                    cx.stop_propagation();
                    this.prefs.sidebar_collapsed = !this.prefs.sidebar_collapsed;
                    this.save_prefs();
                    cx.notify();
                })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .ml_2()
                    .min_w(px(112.))
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(self.render_breadcrumb(cx)),
            )
            .child(
                // 中间：保险库切换（两侧留白可拖动窗口）
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .justify_center()
                    .px(px(16.))
                    .child(self.render_vault_switcher(cx)),
            )
            .child(
                nav_icon_btn(&p, "btn-lock", IconName::Lock).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| this.lock_vault(cx)),
                ),
            )
            .child(window_controls(&p, cx))
    }

    /// 解锁页顶部条（自绘标题栏：主题 + 窗口控制）
    fn render_focus_bar(&self, cx: &mut Context<Self>) -> Div {
        let p = cx.palette();
        shell_panel(&p, self.zen, p.bg_surface)
            .h(px(NAVBAR_H))
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .pl(px(16.))
            .pr(px(8.))
            .window_control_area(WindowControlArea::Drag)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .occlude()
                    .child(img(crate::assets::LOGO).size(px(20.)).object_fit(ObjectFit::Contain))
                    .child(
                        text("byte-pass")
                            .text_size(px(13.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text_primary),
                    ),
            )
            .child(window_controls(&p, cx))
    }

    fn render_breadcrumb(&self, cx: &mut Context<Self>) -> Div {
        let p = cx.palette();
        let sep = || text("/").text_size(px(13.)).text_color(p.text_disabled);
        let mut row = div().flex().items_center().gap_2();
        let (group, title) = self.route.meta();
        if let Some(g) = group {
            row = row
                .child(crumb_link(&p, "crumb-group", g, Route::List, cx))
                .child(sep());
        }
        row.child(crumb_current(&p, title))
    }

    // ===== 内容 =====

    fn body(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match route {
            Route::Unlock => {
                div().size_full().child(self.unlock_screen(window, cx)).into_any_element()
            }
            Route::List => {
                div().size_full().child(self.list_screen(window, cx)).into_any_element()
            }
            Route::Favorites | Route::Archive => {
                let kind = match route {
                    Route::Archive => FlagKind::Archive,
                    _ => FlagKind::Favorites,
                };
                div().size_full().child(self.flag_screen(kind, window, cx)).into_any_element()
            }
            Route::Audit => {
                div().size_full().child(self.audit_screen(window, cx)).into_any_element()
            }
            Route::Tools => {
                div().id("tools-scroll").size_full().overflow_y_scroll().child(self.tools_screen(window, cx)).into_any_element()
            }
            Route::Trash => {
                div().size_full().child(self.trash_screen(window, cx)).into_any_element()
            }
            Route::Categories => {
                div().id("cat-scroll").size_full().overflow_y_scroll().child(self.meta_screen(MetaKind::Category, window, cx)).into_any_element()
            }
            Route::Tags => {
                div().id("tag-scroll").size_full().overflow_y_scroll().child(self.meta_screen(MetaKind::Tag, window, cx)).into_any_element()
            }
            Route::Common => {
                div().id("common-scroll").size_full().overflow_y_scroll().child(self.common_screen(window, cx)).into_any_element()
            }
            Route::Docs => {
                div().size_full().child(self.docs_screen(window, cx)).into_any_element()
            }
            Route::Settings => {
                div().size_full().child(self.settings_screen(window, cx)).into_any_element()
            }
        }
    }

    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = cx.palette();
        let route = self.route.clone();
        let panel = shell_panel(&p, self.zen, p.bg_base)
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(self.body(&route, window, cx));
        div()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .on_children_prepainted(track_bounds(&self.docs_bounds))
            .child(panel)
            .into_any_element()
    }

    /// 文档页：把内嵌 webview 盖到内容面板（DIP → 物理像素）
    fn place_docs_webview(&mut self, window: &Window) {
        // 站点没构建出来就不开内嵌，保留引导页兜底；基址进页时解析一次
        if self.docs_base.is_none() {
            self.docs_base = crate::docs_server::ensure_running();
        }
        let Some(base) = self.docs_base.clone() else { return };
        let Some(b) = self.docs_bounds.get() else { return };
        let hwnd = crate::win32::hwnd_of(window);
        let Some(phys) = crate::win32::rect(hwnd) else { return };
        let dip_w = f32::from(window.bounds().size.width);
        if dip_w <= 0. {
            return;
        }
        let scale = phys.w as f32 / dip_w;
        let inner = 3.; // 面板圆角内缩，避免直角盖住圆角
        let rect = (
            (f32::from(b.origin.x) * scale) as i32 + inner as i32,
            (f32::from(b.origin.y) * scale) as i32 + inner as i32,
            (f32::from(b.size.width) * scale) as i32 - inner as i32 * 2,
            (f32::from(b.size.height) * scale) as i32 - inner as i32 * 2,
        );
        crate::webview::place(hwnd, rect, &base);
    }
}

impl Render for App {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        // 内置文档已关闭却还在文档页（开关刚关掉）：回设置页
        if self.route == Route::Docs && !self.prefs.docs_enabled {
            self.route = Route::Settings;
        }
        // 锁定状态兜底：外部锁定后强制回解锁页
        if self.locked() && !self.route.is_focus() {
            self.route = Route::Unlock;
            self.sync_unlock_mode();
        }
        // 文档页：内嵌 webview 盖在内容面板上；离开即隐藏
        if self.route == Route::Docs && !self.route.is_focus() {
            self.place_docs_webview(window);
        } else if self.docs_base.is_some() {
            self.docs_base = None;
            crate::webview::hide();
        } else {
            crate::webview::hide();
        }
        let focus = self.route.is_focus();
        let zen = self.zen;
        let right = div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_2()
            .when(zen, |d| d.gap_0())
            .child(if focus { self.render_focus_bar(cx) } else { self.render_navbar(cx) })
            .child(self.content(window, cx));

        let mut root = div()
            .id("app-layout")
            .flex()
            .size_full()
            .bg(p.bg_base)
            .text_color(p.text_primary)
            .text_size(px(14.))
            .line_height(relative(1.32))
            // 画布留缝：padding 8px 10px 10px；gap 8
            .pt_2()
            .px(px(10.))
            .pb(px(10.))
            .gap_2()
            .when(zen, |d| d.p_0().gap_0());
        // 壁纸层 + 遮罩层垫在最底
        if let Some(w) = wallpaper::get(cx) {
            root = root.children(w.read(cx).layers(p.dark));
        }
        root
            .when(!focus, |d| d.child(self.render_sidebar(cx)))
            .child(right)
            .children(self.vault_menu_layer(window, cx))
            // 帧末回调：悬停状态同步（hover_resync）
            .child(
                canvas(|_, _, _| {}, |_, _, window, _| {
                    crate::widgets::hover_resync(window);
                })
                .absolute()
                .inset_0(),
            )
            // 应用内键鼠活动探针（自动锁定计时）
            .child(crate::activity::mouse_probe(self.state.clone()))
    }
}

// ===== 自由函数：面包屑 / 窗口控制 =====

/// 可点击的上级项（弱色，悬停主色）
fn crumb_link(
    p: &Palette,
    id: &'static str,
    label: &str,
    target: Route,
    cx: &mut Context<App>,
) -> Stateful<Div> {
    div()
        .id(id)
        .cursor_pointer()
        .child(text(label.to_string()).text_size(px(13.)).text_color(p.text_tertiary))
        .hover({
            let fg = p.primary;
            move |s| s.text_color(fg)
        })
        .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
            this.go(target.clone(), window, cx);
        }))
}

/// 当前页（主色加粗）
fn crumb_current(p: &Palette, label: &str) -> Div {
    div().child(
        text(label.to_string())
            .text_size(px(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.primary),
    )
}

/// 导航栏右侧：主题 / 设置 + 分隔线 + 最小化 / 最大化 / 关闭
fn window_controls(p: &Palette, cx: &mut Context<App>) -> Stateful<Div> {
    div()
        .id("win-controls")
        .flex()
        .items_center()
        .gap(px(2.))
        .min_w(px(110.))
        .justify_end()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            nav_icon_btn(p, "btn-theme", if p.dark { IconName::Sun } else { IconName::Moon })
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.toggle_theme(cx))),
        )
        .child(
            nav_icon_btn(p, "btn-settings", IconName::Settings).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.go(Route::Settings, window, cx)),
            ),
        )
        .child(div().w(px(1.)).h(px(18.)).mx(px(4.)).bg(p.border_base))
        .child(win_controls(p, cx))
}

/// 最小化 / 最大化 / 关闭
fn win_controls(p: &Palette, cx: &mut Context<App>) -> Stateful<Div> {
    div()
        .id("win-btns")
        .flex()
        .items_center()
        .gap(px(2.))
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            win_btn(p, "win-min", IconName::Minus, false)
                .on_mouse_down(MouseButton::Left, cx.listener(|_, _, window, _| window.minimize_window())),
        )
        .child(
            win_btn(p, "win-max", IconName::Square, false).on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.zen = false;
                    // GPUI 的 zoom_window 在 Windows 上只会最大化、不会还原，按当前状态自己切
                    crate::win32::toggle_maximize(crate::win32::hwnd_of(window));
                    cx.notify();
                }),
            ),
        )
        .child(
            win_btn(p, "win-close", IconName::X, true)
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| this.close_window(window, cx))),
        )
}
