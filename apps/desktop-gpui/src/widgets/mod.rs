//! widgets —— 对标原版（antd / 全局 CSS）通用组件的手绘控件。
//!
//! 只放「到处都用」的小件：图标、按钮、图标钮、窗口钮、空状态、面板壳、浮层。
//! 颜色全部取运行时调色板，明暗切换即时生效。

use std::cell::Cell;
use std::rc::Rc;

pub mod form;
pub mod menu;
pub mod select;
pub mod select_single;
pub mod slider;
pub mod suggestions;
pub mod tag_input;

pub use menu::{MenuEntry, menu_popup, menu_rule};
pub use select::{MultiSelect, SelectEvent, multi_select};
pub use select_single::{SingleSelect, single_select};
pub use slider::{SliderEvent, SliderState, slider, slider_fill};
pub use suggestions::PrefixSuggest;
pub use tag_input::{TagInput, TagInputEvent};

use gpui_kit::assets::IconName;
use gpui_kit::component::dialog::DialogId;
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::style::*;

/// 图标：显式尺寸，颜色继承父级文字色
pub fn icon(name: IconName, size: f32) -> Div {
    div().flex_shrink_0().text_size(px(size)).child(name)
}

/// 图标：显式尺寸 + 颜色
pub fn icon_c(name: IconName, size: f32, color: Hsla) -> Div {
    div().flex_shrink_0().text_size(px(size)).text_color(color).child(name)
}

/// 文本片段：继承父级排版（字号/颜色/字重/行高）
pub fn text(s: impl Into<SharedString>) -> Div {
    div().child(s.into())
}

/// 单行省略文本（white-space: nowrap; overflow: hidden; text-overflow: ellipsis）
pub fn ellipsis(s: impl Into<SharedString>) -> Div {
    div().min_w_0().flex_1().overflow_hidden().truncate().child(s.into())
}

// ===== 按钮（antd Button：高 32/40/24，圆角 6，14px）=====

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BtnKind {
    /// 主按钮：主色实底 + on-primary 文字
    Primary,
    /// 默认按钮：bg-input 底 + border-base 描边 + 次要文字（global.css 覆写值）
    Default,
    /// 默认按钮的 danger 态：红字（描边/底同默认）
    Danger,
    /// 主按钮的 danger 态：红底白字（antd `type="primary" danger`）
    PrimaryDanger,
    /// 幽灵主按钮（antd `type="primary" ghost`）：透明底 + 主色描边字，悬停主色实底
    PrimaryGhost,
    /// 危险幽灵按钮（antd `danger` 默认按钮）：透明底 + 危险色描边字，悬停危险色实底
    DangerGhost,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BtnSize {
    Small,
    Middle,
    Large,
}

impl BtnSize {
    fn height(self) -> f32 {
        match self {
            BtnSize::Small => 24.,
            BtnSize::Middle => 32.,
            BtnSize::Large => 40.,
        }
    }

    fn pad_x(self) -> f32 {
        match self {
            BtnSize::Small => 7.,
            BtnSize::Middle => 15.,
            BtnSize::Large => 15.,
        }
    }
}

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    kind: BtnKind,
    size: BtnSize,
    icon: Option<IconName>,
    icon_color: Option<Hsla>,
    icon_after: Option<IconName>,
    enabled: bool,
    block: bool,
    height: Option<f32>,
    on_click: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: BtnKind::Default,
            size: BtnSize::Middle,
            icon: None,
            icon_color: None,
            icon_after: None,
            enabled: true,
            block: false,
            height: None,
            on_click: None,
        }
    }

    /// 自定义高度（默认按 size 档位）
    pub fn height(mut self, h: f32) -> Self {
        self.height = Some(h);
        self
    }

    /// 前置图标的固定颜色（缺省继承按钮文字色）
    pub fn icon_color(mut self, color: Option<Hsla>) -> Self {
        self.icon_color = color;
        self
    }

    /// 点击回调（仅在启用态响应；不冒泡到窗口拖动区）
    pub fn on_click(mut self, f: Rc<dyn Fn(&mut Window, &mut App)>) -> Self {
        self.on_click = Some(f);
        self
    }

    pub fn primary(mut self) -> Self {
        self.kind = BtnKind::Primary;
        self
    }

    pub fn kind(mut self, kind: BtnKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn small(mut self) -> Self {
        self.size = BtnSize::Small;
        self
    }

    pub fn large(mut self) -> Self {
        self.size = BtnSize::Large;
        self
    }

    pub fn size(mut self, size: BtnSize) -> Self {
        self.size = size;
        self
    }

    /// 前置图标
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// 后置图标
    pub fn icon_after(mut self, icon: IconName) -> Self {
        self.icon_after = Some(icon);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// 撑满父容器宽度
    pub fn block(mut self) -> Self {
        self.block = true;
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.palette();
        let (bg, border, fg, hbg, hborder, hfg) = match self.kind {
            BtnKind::Primary => (
                p.primary,
                p.primary,
                p.on_primary,
                p.primary_hover,
                p.primary_hover,
                p.on_primary,
            ),
            BtnKind::Default => (
                p.bg_input,
                p.border_base,
                p.text_secondary,
                p.bg_input,
                p.primary,
                p.primary,
            ),
            BtnKind::Danger => (
                p.bg_input,
                p.border_base,
                p.danger,
                p.bg_input,
                p.primary,
                p.primary,
            ),
            BtnKind::PrimaryDanger => (
                p.danger,
                p.danger,
                hsla(0., 0., 1., 1.),
                p.danger.opacity(0.85),
                p.danger.opacity(0.85),
                hsla(0., 0., 1., 1.),
            ),
            BtnKind::PrimaryGhost => (
                hsla(0., 0., 0., 0.),
                p.primary,
                p.primary,
                p.primary,
                p.primary,
                p.on_primary,
            ),
            BtnKind::DangerGhost => (
                hsla(0., 0., 0., 0.),
                p.danger,
                p.danger,
                p.danger,
                p.danger,
                hsla(0., 0., 1., 1.),
            ),
        };
        div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .h(px(self.height.unwrap_or_else(|| self.size.height())))
            .when(self.block, |d| d.w_full())
            .when(!self.block, |d| d.px(px(self.size.pad_x())))
            .rounded(px(RAD_MD))
            .border_1()
            .border_color(border)
            .bg(bg)
            .text_size(px(14.))
            .text_color(fg)
            .when(!self.enabled, |d| d.opacity(0.5).cursor_not_allowed())
            // 空文案 = 纯图标按钮：不留图标与文字之间的间距
            .when(!self.label.is_empty(), |d| d.gap_2())
            .children(self.icon.map(|i| {
                let mut ic = icon(i, 14.);
                if let Some(c) = self.icon_color {
                    ic = ic.text_color(c);
                }
                ic
            }))
            .when(!self.label.is_empty(), |d| d.child(div().child(self.label.clone())))
            .children(self.icon_after.map(|i| icon(i, 14.)))
            .when(self.enabled, |d| {
                d.cursor_pointer()
                    .hover(move |s| s.bg(hbg).border_color(hborder).text_color(hfg))
            })
            .when(self.enabled, |d| {
                d.when_some(self.on_click, |d, f| {
                    d.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        cx.stop_propagation();
                        f(window, cx);
                    })
                })
            })
    }
}

/// 图标钮通用体：固定宽 × 28 高，悬停 bg-elevated + 主文字色。
/// `danger_hover`：悬停红底白字（关闭钮）。
pub fn icon_btn(
    p: &Palette,
    id: &'static str,
    name: IconName,
    w: f32,
    icon_size: f32,
    radius: f32,
    danger_hover: bool,
) -> Stateful<Div> {
    let (hbg, hfg) = if danger_hover {
        (p.danger, hsla(0., 0., 1., 1.))
    } else {
        (p.bg_elevated, p.text_primary)
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(w))
        .h(px(28.))
        .rounded(px(radius))
        .text_color(p.text_secondary)
        .cursor_pointer()
        .child(icon(name, icon_size))
        .hover(move |s| s.bg(hbg).text_color(hfg))
}

/// Navbar 图标钮（.icon-btn：30×30、圆角 4、15px 图标）
pub fn nav_icon_btn(p: &Palette, id: &'static str, name: IconName) -> Stateful<Div> {
    icon_btn(p, id, name, 30., 15., RAD_SM, false)
}

/// 窗口控制钮（.win-btn：36×28、圆角 3、13px 图标；关闭钮悬停红底白字）
pub fn win_btn(p: &Palette, id: &'static str, name: IconName, close: bool) -> Stateful<Div> {
    icon_btn(p, id, name, 36., 13., RAD_XS, close)
}

/// 侧栏收缩钮（.sidebar-toggle：28×28、圆角 3、15px 图标，悬停主色）
pub fn toggle_btn(p: &Palette, id: &'static str, name: IconName) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(28.))
        .h(px(28.))
        .rounded(px(RAD_XS))
        .text_color(p.text_secondary)
        .cursor_pointer()
        .child(icon(name, 15.))
        .hover({
            let hbg = p.bg_elevated;
            move |s| s.bg(hbg).text_color(p.primary)
        })
}

/// 面板级空状态（EmptyState.vue：28px 图标、12px 主文字、11px 提示、text-disabled）。
/// 入场同原版 onMounted：图标从 0.8 放大到 1 + 淡入，文字从下方 6px 升到位 + 淡入（错峰 0.06、延迟 0.05）；
/// 动画关着（或系统要求减少动态效果）直接出终态。`id` 作动画元素的 id（同一屏内别重名）
/// 空状态色调：中性（缺数据）/ 正向（检查通过的好消息）
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EmptyTone {
    Neutral,
    Ok,
}

/// 空状态（设计规范五·十二）：插画 + 一句说明 + 可选行动按钮。
/// 文案区分「首次为空」与「筛完为空」；按钮收口唯一的下一步。
fn empty_state_impl(
    p: &Palette,
    id: &'static str,
    ic: Option<IconName>,
    tone: EmptyTone,
    label: impl Into<SharedString>,
    hint: Option<String>,
    action: Option<(&'static str, Rc<dyn Fn(&mut Window, &mut App)>)>,
    cx: &App,
) -> Div {
    let ease = crate::motion::enter_easing(cx);
    let p = *p;
    let (accent, accent_bg) = match tone {
        EmptyTone::Neutral => (p.primary, p.primary_bg),
        EmptyTone::Ok => (p.success, p.success_bg),
    };
    div()
        .flex()
        .flex_1()
        .flex_col()
        .items_center()
        .justify_center()
        .py(px(44.))
        .children(ic.map(|n| {
            // 插画位：柔光晕 + 装饰环 + 渐变图标底座 + 小星点（pop 入场）
            crate::motion::pop(
                SharedString::from(format!("{id}-icon")),
                0.82,
                0.42,
                ease,
                0.,
                cx,
                move |scale| {
                    let s = scale;
                    div()
                        .relative()
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_none()
                        .size(px(128. * s))
                        .child(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    div()
                                        .size(px(128. * s))
                                        .rounded_full()
                                        .bg(accent.opacity(0.06)),
                                ),
                        )
                        .child(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    div()
                                        .size(px(96. * s))
                                        .rounded_full()
                                        .border_1()
                                        .border_dashed()
                                        .border_color(accent.opacity(0.22)),
                                ),
                        )
                        .child(
                            div()
                                .relative()
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(px(62. * s))
                                .rounded(px(19. * s))
                                .border_1()
                                .border_color(accent.opacity(0.16))
                                .bg(linear_gradient(
                                    145.,
                                    linear_color_stop(accent_bg, 0.),
                                    linear_color_stop(p.bg_surface, 1.),
                                ))
                                .shadow(vec![BoxShadow::new(px(0.), px(8.), accent.opacity(0.14)).blur_radius(px(18.))])
                                .child(icon(n, 25. * s).text_color(accent)),
                        )
                        .child(
                            div()
                                .absolute()
                                .top(px(17. * s))
                                .right(px(21. * s))
                                .size(px(8. * s))
                                .rounded_full()
                                .bg(accent.opacity(0.32)),
                        )
                        .child(
                            div()
                                .absolute()
                                .bottom(px(22. * s))
                                .left(px(17. * s))
                                .size(px(5. * s))
                                .rounded_full()
                                .bg(accent.opacity(0.22)),
                        )
                        .into_any_element()
                },
            )
        }))
        .child(
            crate::motion::rise_with(
                SharedString::from(format!("{id}-text")),
                0.42,
                ease,
                6.,
                0.05,
                cx,
                div()
                    .mt(px(18.))
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(label.into()),
            ),
        )
        .when_some(hint, |d, h| {
            d.child(crate::motion::rise_with(
                SharedString::from(format!("{id}-hint")),
                0.42,
                ease,
                6.,
                0.11,
                cx,
                div()
                    .mt(px(6.))
                    .max_w(px(340.))
                    .text_center()
                    .text_size(px(12.5))
                    .line_height(relative(1.55))
                    .text_color(p.text_secondary)
                    .child(h),
            ))
        })
        .when_some(action, |d, (label, on_click)| {
            d.child(crate::motion::rise_with(
                SharedString::from(format!("{id}-act")),
                0.42,
                ease,
                6.,
                0.17,
                cx,
                div().mt(px(22.)).child(
                    Button::new(SharedString::from(format!("{id}-btn")), label)
                        .primary()
                        .on_click(on_click),
                ),
            ))
        })
}

/// 空状态（缺数据）：`label` 一句说明，`hint` 补充引导
pub fn empty_state(
    p: &Palette,
    id: &'static str,
    name: Option<IconName>,
    label: impl Into<SharedString>,
    hint: Option<String>,
    cx: &App,
) -> Div {
    empty_state_impl(p, id, name, EmptyTone::Neutral, label, hint, None, cx)
}

/// 空状态 + 行动按钮（下一步收口到一个动作）
pub fn empty_state_act(
    p: &Palette,
    id: &'static str,
    name: Option<IconName>,
    label: impl Into<SharedString>,
    hint: Option<String>,
    action: (&'static str, Rc<dyn Fn(&mut Window, &mut App)>),
    cx: &App,
) -> Div {
    empty_state_impl(p, id, name, EmptyTone::Neutral, label, hint, Some(action), cx)
}

/// 正向空状态（检查通过的好消息，如「没有弱密码」）
pub fn empty_state_ok(
    p: &Palette,
    id: &'static str,
    name: Option<IconName>,
    label: impl Into<SharedString>,
    hint: Option<String>,
    cx: &App,
) -> Div {
    empty_state_impl(p, id, name, EmptyTone::Ok, label, hint, None, cx)
}

/// 悬浮面板壳（AppLayout .shell-panel：细边框 + 14px 圆角 + 双层阴影 + 裁圆角）。
/// `flat`：Zen 全屏时回归满幅直角。
pub fn shell_panel(p: &Palette, flat: bool, bg: Hsla) -> Div {
    div()
        .bg(bg)
        .overflow_hidden()
        .when(!flat, |d| {
            d.border_1()
                .border_color(p.border_light)
                .rounded(px(RAD_PANEL))
                .shadow(p.shadow_panel())
        })
}

/// 记录元素位置（供浮层定位）：每次绘制后把首个子元素 bounds 写入 cell
pub fn track_bounds(
    cell: &Rc<Cell<Option<Bounds<Pixels>>>>,
) -> impl Fn(Vec<Bounds<Pixels>>, &mut Window, &mut App) + 'static {
    let cell = cell.clone();
    move |bounds, _, _| {
        if let Some(b) = bounds.first() {
            cell.set(Some(*b));
        }
    }
}

/// 把视图方法包装成只依赖 `&mut App` 的回调（供 RenderOnce 控件回调宿主视图）
pub fn cb<E: 'static, V: 'static>(
    cx: &mut Context<V>,
    f: impl Fn(&mut V, E, &mut Window, &mut Context<V>) + 'static,
) -> Rc<dyn Fn(E, &mut Window, &mut App)> {
    let weak = cx.entity().downgrade();
    Rc::new(move |ev, window, cx| {
        weak.update(cx, |this, cx| f(this, ev, window, cx)).ok();
    })
}

/// 同 [`cb0`]，但挂在 `div().on_click` 上（GPUI 的点击回调带一个 `ClickEvent`）
pub fn click0<V: 'static>(
    cx: &mut Context<V>,
    f: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let weak = cx.entity().downgrade();
    move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
        weak.update(cx, |this, cx| f(this, window, cx)).ok();
    }
}

/// 同 [`cb`]，但无事件载荷（按钮点击）
pub fn cb0<V: 'static>(
    cx: &mut Context<V>,
    f: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> Rc<dyn Fn(&mut Window, &mut App)> {
    let weak = cx.entity().downgrade();
    Rc::new(move |window, cx| {
        debug_cb();
        let hit = weak.upgrade().is_some();
        let done = weak.update(cx, |this, cx| f(this, window, cx)).is_ok();
        debug_cb_result(hit, done);
    })
}

/// 自检排障：设 `BP_DEBUG_CB` 时把按钮回调是否触发、视图实体是否可更新打到 stderr
fn debug_cb() {
    if std::env::var_os("BP_DEBUG_CB").is_some() {
        eprintln!("[cb] 按钮回调触发");
    }
}

fn debug_cb_result(entity_alive: bool, updated: bool) {
    if std::env::var_os("BP_DEBUG_CB").is_some() {
        eprintln!("[cb] 实体存活={entity_alive} 更新成功={updated}");
    }
}

thread_local! {
    /// 鼠标事件引发重排后，需要补发一次「原地鼠标移动」把悬停态同步回去
    static HOVER_RESYNC: Cell<bool> = const { Cell::new(false) };
}

/// 鼠标事件后请求一次悬停态重同步（见 [`hover_resync`]）
pub fn request_hover_resync() {
    HOVER_RESYNC.with(|flag| flag.set(true));
}

/// 每帧最后由外壳根节点的探针画布调用：登记下一帧的鼠标监听，并按需补发一次原地 MouseMove。
///
/// GPUI 的悬停样式在绘制时按命中框实时判断，但文字颜色在排版阶段就烘进了字形运行，
/// 只在鼠标移动事件里更新。于是点击后列表换位、光标底下来了一个新元素时，底色已是悬停色、
/// 文字还是原色（幽灵主按钮会白底白字）。鼠标按下 / 抬起 / 滚轮之后补发一次同坐标的
/// MouseMove，让两边重新一致。键盘输入不算：那期间 GPUI 会主动压掉悬停态，补发反而会打断。
pub fn hover_resync(window: &mut Window) {
    window.on_mouse_event(|_: &MouseDownEvent, phase, _, _| {
        if phase == DispatchPhase::Capture {
            request_hover_resync();
        }
    });
    window.on_mouse_event(|_: &MouseUpEvent, phase, _, _| {
        if phase == DispatchPhase::Capture {
            request_hover_resync();
        }
    });
    window.on_mouse_event(|_: &ScrollEvent, phase, _, _| {
        if phase == DispatchPhase::Capture {
            request_hover_resync();
        }
    });
    if !HOVER_RESYNC.with(|flag| flag.replace(false)) {
        return;
    }
    let position = window.mouse_position();
    let modifiers = window.modifiers();
    window.on_next_frame(move |window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: None, modifiers }),
            cx,
        );
    });
}

/// 在只拿到 `(&mut Window, &mut App)` 的回调里（抽屉 / 弹窗的构建闭包等），
/// 调用视图里需要窗口的方法。窗口是闭包之外的独立借用，可以原样传进视图更新。
pub fn update_view<V: 'static>(
    view: &Entity<V>,
    window: &mut Window,
    cx: &mut App,
    f: impl FnOnce(&mut V, &mut Window, &mut Context<V>),
) {
    view.update(cx, |this, cx| f(this, window, cx));
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Toast {
    Info,
    Success,
    Warning,
    Error,
}

/// 全局轻提示（对齐 antd message：顶部居中、数秒自动消失）
pub fn toast(window: &mut Window, cx: &mut App, kind: Toast, msg: impl Into<SharedString>) {
    use gpui_kit::component::notification::Notification;
    use gpui_kit::component::WindowExt as _;
    let n = match kind {
        Toast::Info => Notification::info(msg),
        Toast::Success => Notification::success(msg),
        Toast::Warning => Notification::warning(msg),
        Toast::Error => Notification::error(msg),
    };
    window.push_notification(n, cx);
}

/// 通过窗口句柄推送通知（异步任务 / 无 &mut Window 的上下文里用）；
/// 窗口已关闭时静默忽略。
pub fn toast_on(
    window: gpui_kit::AnyWindowHandle,
    cx: &mut impl AppContext,
    kind: Toast,
    msg: impl Into<SharedString>,
) {
    let msg = msg.into();
    let _ = window.update(cx, |_, window, cx| toast(window, cx, kind, msg));
}

/// antd Input 外观（global.css 覆写）：bg-input + border-base、悬停 primary-border、
/// 聚焦 primary 描边 + 2px 主色@15% 外环。`inner` 为无边框的输入体。
pub fn input_shell(
    p: &Palette,
    id: impl Into<SharedString>,
    focused: bool,
    inner: impl IntoElement,
) -> Stateful<Div> {
    let border = if focused { p.primary } else { p.border_base };
    let ring = if focused { p.primary_bg } else { hsla(0., 0., 0., 0.) };
    let hover_border = p.primary_border;
    div()
        .id(id.into())
        .w_full()
        .p(px(2.))
        .rounded(px(RAD_MD + 2.))
        .bg(ring)
        // 输入框自己处理鼠标，不冒泡到窗口拖动区
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_center()
                .w_full()
                .min_w_0()
                .h(px(32.))
                .px(px(11.))
                .rounded(px(RAD_MD))
                .border_1()
                .border_color(border)
                .bg(p.bg_input)
                .when(!focused, |d| d.hover(move |s| s.border_color(hover_border)))
                .child(inner),
        )
}

/// antd Input `size="small"`（24 高、左右 7 内边距、6px 圆角；聚焦 primary 描边，无外环）。
/// `width` 为整体宽度；焦点态由调用方跟踪（订阅 InputEvent::Focus / Blur）。
pub fn small_input(
    p: &Palette,
    id: impl Into<ElementId>,
    state: &Entity<InputState>,
    width: f32,
    focused: bool,
) -> Stateful<Div> {
    let border = if focused { p.primary } else { p.border_base };
    let hover_border = p.primary_border;
    div()
        .id(id)
        .flex()
        .items_center()
        .flex_none()
        .w(px(width))
        .h(px(24.))
        .px(px(7.))
        .rounded(px(RAD_MD))
        .border_1()
        .border_color(border)
        .bg(p.bg_input)
        .text_size(px(14.))
        .text_color(p.text_primary)
        // 输入框自己处理鼠标，不冒泡到窗口拖动区
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .when(!focused, |d| d.hover(move |s| s.border_color(hover_border)))
        .child(div().flex_1().min_w_0().child(Input::new(state).appearance(false)))
}

/// antd InputNumber（120×32：输入体 + 右侧 22px 上下步进钮，悬停显现）
pub fn number_input(
    p: &Palette,
    state: &Entity<InputState>,
    id: impl Into<SharedString>,
    focused: bool,
    on_step: Rc<dyn Fn(i64, &mut Window, &mut App)>,
) -> AnyElement {
    number_input_w(p, state, id, 120., focused, on_step)
}

/// 同 [`number_input`]，可指定宽度
pub fn number_input_w(
    p: &Palette,
    state: &Entity<InputState>,
    id: impl Into<SharedString>,
    width: f32,
    focused: bool,
    on_step: Rc<dyn Fn(i64, &mut Window, &mut App)>,
) -> AnyElement {
    let id = id.into();
    let step_btn = |suffix: &'static str, name: IconName, delta: i64| {
        let on_step = on_step.clone();
        let bg = p.bg_elevated;
        div()
            .id(SharedString::from(format!("{id}{suffix}")))
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |s| s.bg(bg))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                on_step(delta, window, cx);
            })
            .child(icon(name, 11.).text_color(p.text_secondary))
    };
    let handlers = div()
        .id(SharedString::from(format!("{id}-handlers")))
        .flex_none()
        .self_stretch()
        .w(px(22.))
        .ml(px(4.))
        .flex()
        .flex_col()
        .opacity(0.)
        .hover(|s| s.opacity(1.))
        .border_l_1()
        .border_color(p.border_light)
        .child(step_btn("-up", IconName::ChevronUp, 1))
        .child(div().h(px(1.)).flex_none().bg(p.border_light))
        .child(step_btn("-down", IconName::ChevronDown, -1));
    let inner = div()
        .flex()
        .items_center()
        .flex_1()
        .min_w_0()
        .child(div().flex_1().min_w_0().child(Input::new(state).appearance(false)))
        .child(handlers);
    input_shell(p, SharedString::from(format!("{id}-shell")), focused, inner)
        .w(px(width))
        .into_any_element()
}

/// 多行输入外观（antd TextArea：5/12 内边距，高度随内容）
pub fn textarea_shell(
    p: &Palette,
    id: impl Into<SharedString>,
    focused: bool,
    inner: impl IntoElement,
) -> Stateful<Div> {
    let border = if focused { p.primary } else { p.border_base };
    let ring = if focused { p.primary_bg } else { hsla(0., 0., 0., 0.) };
    let hover_border = p.primary_border;
    div()
        .id(id.into())
        .w_full()
        .p(px(2.))
        .rounded(px(RAD_MD + 2.))
        .bg(ring)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .w_full()
                .min_h(px(54.))
                .py(px(5.))
                .px(px(12.))
                .rounded(px(RAD_MD))
                .border_1()
                .border_color(border)
                .bg(p.bg_input)
                .text_size(px(14.))
                .line_height(relative(1.5714))
                .when(!focused, |d| d.hover(move |s| s.border_color(hover_border)))
                .child(inner),
        )
}

fn next_field_id(prefix: &'static str) -> SharedString {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!("{prefix}-{n}").into()
}

/// 输入框内嵌动作（密码框的生成 / 生成设置等）：和显隐图标共用同一套钮样式
pub struct InputAction {
    id: SharedString,
    icon: IconName,
    tooltip: SharedString,
    active: bool,
    on_click: Rc<dyn Fn(&mut Window, &mut App)>,
}

/// 输入框尾部的图标动作钮：24×24、统一圆角 / 悬停底 / 选中主色，带轻提示
fn input_action_button(
    p: &Palette,
    id: SharedString,
    icon_name: IconName,
    tooltip: SharedString,
    active: bool,
    on_click: Rc<dyn Fn(&mut Window, &mut App)>,
) -> Stateful<Div> {
    let (bg, fg) = if active {
        (p.primary_bg, p.primary)
    } else {
        (hsla(0., 0., 0., 0.), p.text_secondary)
    };
    let (hbg, hfg) = if active {
        (p.primary_bg, p.primary)
    } else {
        (p.bg_elevated, p.text_primary)
    };
    div()
        .id(id)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(24.))
        .rounded(px(RAD_SM))
        .bg(bg)
        .text_color(fg)
        .cursor_pointer()
        .hover(move |s| s.bg(hbg).text_color(hfg))
        .tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx))
        .child(icon(icon_name, 14.))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx);
        })
}

/// 单行输入框视图：包一层实体自己跟焦点环，弹窗 / 列表里直接当元素用
pub struct TextInput {
    id: SharedString,
    state: Entity<InputState>,
    focus: bool,
    /// 右侧带「显示 / 隐藏」小眼睛（密码框）
    mask_toggle: bool,
    /// 右侧内嵌动作（与显隐图标同款式的图标钮）
    actions: Vec<InputAction>,
    _sub: Subscription,
    _obs: Subscription,
}

impl TextInput {
    pub fn new(state: Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        if state.read(cx).presentation().is_masked() {
            password_ime::register(&state, window, cx);
        }
        let sub = cx.subscribe_in(&state, window, |this, _, ev: &InputEvent, _, cx| {
            match ev {
                InputEvent::Focus => this.focus = true,
                InputEvent::Blur => this.focus = false,
                _ => return,
            }
            cx.notify();
        });
        // 任何状态变化（含 toggle mask）都重绘本输入框
        let obs = cx.observe(&state, |_, _, cx| cx.notify());
        Self {
            id: next_field_id("field"),
            state,
            focus: false,
            mask_toggle: false,
            actions: Vec::new(),
            _sub: sub,
            _obs: obs,
        }
    }

    /// 带小眼睛（配合 `InputState::masked`）
    pub fn mask_toggle(mut self) -> Self {
        self.mask_toggle = true;
        self
    }

    /// 在输入框尾部内嵌一个图标动作钮（`active` 为主色选中态，如展开设置面板）
    pub fn action(
        mut self,
        id: impl Into<SharedString>,
        icon_name: IconName,
        tooltip: impl Into<SharedString>,
        active: bool,
        on_click: Rc<dyn Fn(&mut Window, &mut App)>,
    ) -> Self {
        self.actions.push(InputAction { id: id.into(), icon: icon_name, tooltip: tooltip.into(), active, on_click });
        self
    }
}

/// 密码框的输入法保护：密码框聚焦期间仅解除本应用窗口与输入法的关联，
/// 直接输入键盘字符；失焦后恢复。只改本窗口，不动系统输入法。
mod password_ime {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        /// 已登记的密码框焦点句柄（弱引用）及本窗口的定时复核任务
        static REGISTRY: RefCell<(Vec<WeakFocusHandle>, Vec<Subscription>)> =
            RefCell::new((Vec::new(), Vec::new()));
    }

    fn is_password_focus(window: &Window, cx: &App) -> bool {
        window.focused(cx).is_some_and(|f| {
            REGISTRY.with(|cell| {
                cell.borrow().0.iter().any(|w| w.upgrade().is_some_and(|h| h == f))
            })
        })
    }

    /// 立即按当前焦点开关 IME；下一帧 GPUI 绘制结束再核对一次（绘制时可能重新挂上输入法）
    fn sync(window: &mut Window, cx: &App) {
        let off = is_password_focus(window, cx);
        crate::win32::set_ime_enabled(crate::win32::hwnd_of(window), !off);
        if off {
            window.on_next_frame(move |window, cx| {
                if is_password_focus(window, cx) {
                    crate::win32::set_ime_enabled(crate::win32::hwnd_of(window), false);
                }
            });
        }
    }

    pub(super) fn register(state: &Entity<InputState>, window: &mut Window, cx: &mut App) {
        let handle = state.focus_handle(cx);
        let weak = handle.downgrade();
        REGISTRY.with(|cell| {
            let mut guard = cell.borrow_mut();
            if guard.0.iter().any(|w| w == &weak) {
                return;
            }
            guard.0.push(weak);
            let on_in = window.on_focus_in(&handle, cx, |window, cx| sync(window, cx));
            let on_out = window.on_focus_out(&handle, cx, |_, window, cx| sync(window, cx));
            guard.1.push(on_in);
            guard.1.push(on_out);
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let border = if self.focus { p.primary } else { p.border_base };
        let ring = if self.focus { p.primary_bg } else { hsla(0., 0., 0., 0.) };
        let hover_border = p.primary_border;
        let masked = self.state.read(cx).presentation().is_masked();
        let state = self.state.clone();
        // 显隐 / 生成 / 生成设置统一为输入框尾部的 24px 图标动作钮
        let mut trailing: Vec<AnyElement> = Vec::new();
        if self.mask_toggle {
            let state = self.state.clone();
            trailing.push(
                input_action_button(
                    &p,
                    SharedString::from(format!("{}-mask-toggle", self.id)),
                    if masked { IconName::Eye } else { IconName::EyeOff },
                    SharedString::from(if masked { "显示密码" } else { "隐藏密码" }),
                    false,
                    Rc::new(move |window, cx| {
                        state.update(cx, |s, cx| {
                            let now = !s.presentation().is_masked();
                            s.set_masked(now, window, cx);
                        });
                    }),
                )
                .into_any_element(),
            );
        }
        for action in &self.actions {
            trailing.push(
                input_action_button(
                    &p,
                    SharedString::from(format!("{}-{}", self.id, action.id)),
                    action.icon,
                    action.tooltip.clone(),
                    action.active,
                    action.on_click.clone(),
                )
                .into_any_element(),
            );
        }
        let has_trailing = !trailing.is_empty();
        div()
            .id(self.id.clone())
            .w_full()
            .p(px(2.))
            .rounded(px(RAD_MD + 2.))
            .bg(ring)
            // 输入框自己处理鼠标，不冒泡到窗口拖动区；直接聚焦状态，避免首次点击时焦点未落到内层编辑器
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                state.update(cx, |s, cx| s.focus(window, cx));
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .w_full()
                    .min_w_0()
                    .h(px(32.))
                    .pl(px(11.))
                    .pr(px(if has_trailing { 4. } else { 11. }))
                    .rounded(px(RAD_MD))
                    .border_1()
                    .border_color(border)
                    .bg(p.bg_input)
                    .when(!self.focus, |d| d.hover(move |s| s.border_color(hover_border)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Input::new(&self.state).appearance(false)),
                    )
                    .when(has_trailing, |d| {
                        d.child(
                            div()
                                .flex_none()
                                .w(px(1.))
                                .h(px(16.))
                                .bg(p.border_light),
                        )
                        .child(
                            div()
                                .flex_none()
                                .flex()
                                .items_center()
                                .gap(px(2.))
                                .children(trailing),
                        )
                    }),
            )
    }
}

/// 多行输入框视图（同 [`TextInput`]）
pub struct TextareaInput {
    id: SharedString,
    state: Entity<TextareaState>,
    focus: bool,
    _sub: Subscription,
}

impl TextareaInput {
    pub fn new(state: Entity<TextareaState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let sub = cx.subscribe_in(&state, window, |this, _, ev: &InputEvent, _, cx| {
            match ev {
                InputEvent::Focus => this.focus = true,
                InputEvent::Blur => this.focus = false,
                _ => return,
            }
            cx.notify();
        });
        Self { id: next_field_id("ta"), state, focus: false, _sub: sub }
    }
}

impl Render for TextareaInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let inner = div().flex_1().min_w_0().child(Textarea::new(&self.state).appearance(false));
        let state = self.state.clone();
        textarea_shell(&p, self.id.clone(), self.focus, inner)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                state.update(cx, |s, cx| s.focus(window, cx));
            })
    }
}

/// antd Modal.confirm 对标：标题 + 说明 + 右下「取消 / 确认」，无右上角关闭钮。
/// `ok` = (确认文案, 是否危险操作)；点确认（或回车）执行 `action` 并关闭。
pub fn confirm_dialog<V: 'static>(
    view: &Entity<V>,
    window: &mut Window,
    cx: &mut App,
    title: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    ok: (&'static str, bool),
    cancel: &'static str,
    action: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) {
    use gpui_kit::component::WindowExt as _;
    let weak = view.downgrade();
    let run: Rc<dyn Fn(&mut Window, &mut App)> = Rc::new(move |window, cx| {
        window.close_dialog(cx);
        weak.update(cx, |this, cx| action(this, window, cx)).ok();
    });
    let p = cx.palette();
    let title = title.into();
    let desc = desc.into();
    window.open_dialog(cx, move |dialog, _window, _cx| {
        let mut ok_btn = Button::new("dlg-ok", ok.0).primary().on_click(run.clone());
        if ok.1 {
            ok_btn = ok_btn.kind(BtnKind::PrimaryDanger);
        }
        let cancel_btn = Button::new("dlg-cancel", cancel).on_click(Rc::new(|window, cx| window.close_dialog(cx)));
        let on_ok = {
            let run = run.clone();
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                run(window, cx);
                true
            }
        };
        dialog
            .width(px(416.))
            .close_button(false)
            .p(px(0.))
            .bg(p.bg_surface)
            .border_color(p.border_base)
            .rounded(px(RAD_LG))
            .button_props(gpui_kit::component::dialog::DialogButtonProps::default().on_ok(on_ok))
            .child(
                div().flex().flex_col().w_full()
                    .child(
                        div().px(px(24.)).py(px(20.)).flex().flex_col()
                            .child(text(title.clone()).text_size(px(16.)).font_weight(FontWeight::MEDIUM).line_height(relative(1.4)).text_color(p.text_primary))
                            // 说明里的换行逐行渲染（空行留出段距）
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .mt(px(8.))
                                    .text_size(px(14.))
                                    .line_height(relative(1.5))
                                    .text_color(p.text_primary)
                                    .children(desc.lines().map(|line| {
                                        if line.is_empty() {
                                            div().into_any_element()
                                        } else {
                                            text(line.to_string()).into_any_element()
                                        }
                                    })),
                            ),
                    )
                    .child(
                        div().flex().justify_end().gap_2().px(px(16.)).py(px(8.)).border_t_1().border_color(p.border_light)
                            .child(cancel_btn)
                            .child(ok_btn),
                    ),
            )
    });
}

/// 同 [`confirm_dialog`]，但「取消」也是个带动作的选项（如「保存并关闭 / 放弃改动」）。
/// `cancel` = (文案, 是否危险)；点哪个都先关闭确认框再执行对应动作。
pub fn choose_dialog<V: 'static>(
    view: &Entity<V>,
    window: &mut Window,
    cx: &mut App,
    title: impl Into<SharedString>,
    desc: impl Into<SharedString>,
    ok: (&'static str, bool),
    cancel: (&'static str, bool),
    on_ok: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
    on_cancel: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) {
    use gpui_kit::component::WindowExt as _;
    let (weak_ok, weak_cancel) = (view.downgrade(), view.downgrade());
    let run_ok: Rc<dyn Fn(&mut Window, &mut App)> = Rc::new(move |window, cx| {
        window.close_dialog(cx);
        weak_ok.update(cx, |this, cx| on_ok(this, window, cx)).ok();
    });
    let run_cancel: Rc<dyn Fn(&mut Window, &mut App)> = Rc::new(move |window, cx| {
        window.close_dialog(cx);
        weak_cancel.update(cx, |this, cx| on_cancel(this, window, cx)).ok();
    });
    let p = cx.palette();
    let title = title.into();
    let desc = desc.into();
    window.open_dialog(cx, move |dialog, _window, _cx| {
        let ok_btn = Button::new("dlg-ok", ok.0).primary().kind(if ok.1 { BtnKind::PrimaryDanger } else { BtnKind::Primary }).on_click(run_ok.clone());
        let cancel_btn = Button::new("dlg-cancel", cancel.0)
            .kind(if cancel.1 { BtnKind::Danger } else { BtnKind::Default })
            .on_click(run_cancel.clone());
        let on_ok = {
            let run = run_ok.clone();
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                run(window, cx);
                true
            }
        };
        dialog
            .width(px(416.))
            .close_button(false)
            .p(px(0.))
            .bg(p.bg_surface)
            .border_color(p.border_base)
            .rounded(px(RAD_LG))
            .button_props(gpui_kit::component::dialog::DialogButtonProps::default().on_ok(on_ok))
            .child(
                div().flex().flex_col().w_full()
                    .child(
                        div().px(px(24.)).py(px(20.)).flex().flex_col()
                            .child(text(title.clone()).text_size(px(16.)).font_weight(FontWeight::MEDIUM).line_height(relative(1.4)).text_color(p.text_primary))
                            // 说明里的换行逐行渲染（空行留出段距）
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .mt(px(8.))
                                    .text_size(px(14.))
                                    .line_height(relative(1.5))
                                    .text_color(p.text_primary)
                                    .children(desc.lines().map(|line| {
                                        if line.is_empty() {
                                            div().into_any_element()
                                        } else {
                                            text(line.to_string()).into_any_element()
                                        }
                                    })),
                            ),
                    )
                    .child(
                        div().flex().justify_end().gap_2().px(px(16.)).py(px(8.)).border_t_1().border_color(p.border_light)
                            .child(cancel_btn)
                            .child(ok_btn),
                    ),
            )
    });
}

/// antd Modal 外框（global.css 覆写：surface 底 + 1px 描边 + 8px 圆角）：标题 16/600 + 右上角关闭钮；
/// 正文、页脚由调用方给。`id` 是关闭钮的元素 id 前缀（每个弹窗实例不同）。
/// `title` 为 None 时不出标题栏，关闭钮浮在右上角（a-modal 无标题的用法）。
pub fn modal_frame(
    p: &Palette,
    id: &'static str,
    title: Option<SharedString>,
    on_close: Rc<dyn Fn(&mut Window, &mut App)>,
    body: impl IntoElement,
    footer: Option<AnyElement>,
) -> Div {
    let (hbg, hfg) = (p.bg_elevated, p.text_primary);
    let close = div()
        .id(SharedString::from(format!("{id}-close")))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded(px(RAD_SM))
        .text_color(p.text_secondary)
        .cursor_pointer()
        .child(icon(IconName::Close, 14.))
        .hover(move |s| s.bg(hbg).text_color(hfg))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            on_close(window, cx);
        });
    let mut frame = div().flex().flex_col().w_full().relative();
    frame = match title {
        Some(t) => frame.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .pl(px(24.))
                .pr(px(16.))
                .py(px(20.))
                .child(
                    text(t)
                        .text_size(px(16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .line_height(relative(1.5))
                        .text_color(p.text_primary),
                )
                .child(div().flex().flex_none().ml(px(12.)).child(close)),
        ),
        None => frame.child(div().absolute().top(px(12.)).right(px(12.)).child(close)),
    };
    frame.child(body).children(footer)
}

/// 用对话框层打开一个视图：遮罩 / 焦点 / Esc 关闭交给 gpui-component，外框观感由 [`modal_frame`] 给。
/// 返回的 id 供 [`gpui_kit::component::WindowExt::close_dialog_by_id`] 定点关闭。
pub fn open_modal<V: Render>(window: &mut Window, cx: &mut App, view: Entity<V>, width: f32) -> DialogId {
    open_modal_with(window, cx, view, width, true)
}

/// 同 [`open_modal`]，`rounded = false` 给铺满窗口的全屏弹窗（无圆角无描边）。
pub fn open_modal_with<V: Render>(window: &mut Window, cx: &mut App, view: Entity<V>, width: f32, rounded: bool) -> DialogId {
    use gpui_kit::component::WindowExt as _;
    let p = cx.palette();
    window.open_dialog(cx, move |dialog, _window, _cx| {
        dialog
            .width(px(width))
            .close_button(false)
            .p(px(0.))
            .bg(p.bg_surface)
            .border_color(p.border_light)
            .rounded(px(if rounded { RAD_LG } else { 0. }))
            .child(
                // 对话框层把回车绑成了「确认」并直接关闭：输入框里的回车只留给表单自己
                div()
                    .w_full()
                    .on_action(|_: &gpui_kit::base::actions::Confirm, _, cx| cx.stop_propagation())
                    .child(view.clone()),
            )
    })
}

/// 浮层的绘制优先级：对话框层是 10 + 层数，优先级 0 的 deferred 会被压在弹窗内容下面，
/// 所以所有浮层（含点外部收起的遮罩）统一用这个优先级
pub const OVERLAY_PRIORITY: usize = gpui_kit::base::POPUP_PRIORITY;

/// 在窗口坐标 `position` 处挂一个不受裁剪的浮层（右键菜单 / 跟随光标的提示）
pub fn popover_at(position: Point<Pixels>, el: impl IntoElement) -> AnyElement {
    deferred(
        anchored()
            .position(position)
            .snap_to_window_with_margin(px(8.))
            .child(el),
    )
    .with_priority(OVERLAY_PRIORITY)
    .into_any_element()
}

/// 在 `anchor` 正下方挂一个不受裁剪的浮层
pub fn popover_below(anchor: Bounds<Pixels>, el: impl IntoElement) -> AnyElement {
    deferred(
        anchored()
            .position(point(anchor.origin.x, anchor.bottom()))
            .snap_to_window_with_margin(px(8.))
            .child(el),
    )
    .with_priority(OVERLAY_PRIORITY)
    .into_any_element()
}

/// 铺满窗口的浮层底座（点外部收起的遮罩）：按窗口原点定位，盖在对话框层之上。
/// 遮罩必须脱离文档流（`.absolute()`），否则作为普通子项会把同级内容挤变形。
pub fn overlay(el: impl IntoElement) -> AnyElement {
    deferred(
        anchored()
            .position(point(px(0.), px(0.)))
            .child(el),
    )
    .with_priority(OVERLAY_PRIORITY)
    .into_any_element()
}
