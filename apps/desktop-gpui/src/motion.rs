//! motion —— 界面动效：偏好、缓动、入场封装（对齐 composables/useMotion.ts）。
//!
//! 偏好（总开关 / 回弹 / 速度 / 入场位移 / 卡片错峰 / 数字滚动）在 `Prefs::motion`：设置页改完经
//! `SettingsEvent::Motion` 交外壳落盘，同时写进这里的全局量，各处动画渲染时现读。
//! 系统开了「减少动态效果」（GPUI 的 `reduce_motion`）时一律瞬时，优先于用户设置
//! （原版 prefers-reduced-motion 同理）。
//!
//! 入场 = 淡入 + 从下方升到位（v-reveal / 路由 enter）：时长 0.42s × 速度因子，
//! 回弹开 = back.out(1.4)，关 = power2.out；路由离场 0.15s × 速度因子、power2.in、上移 8px。
//! 全部走 GPUI 的 `with_animation`：元素状态按 id 记开始时间，动画走完不再请求帧——静止的窗口
//! 不因动画多画一帧；元素卸载再挂上就重新播（等同原版的 mounted）。
//!
//! 自测钩子（只读环境变量，正常使用不设）：`BP_MOTION_T=0.5` 把入场进度冻结在 0.5，
//! `BP_MOTION_LEAVE_T=0.5` 冻结路由离场，`BP_MOTION_SKIP_LEAVE=1` 让离场一步走完——用来截中间帧。

use std::sync::OnceLock;
use std::time::Duration;

use gpui_kit::*;

use crate::prefs::MotionPrefs;

struct MotionGlobal(MotionPrefs);

impl Global for MotionGlobal {}

type Easing = fn(f32) -> f32;

pub fn init(prefs: MotionPrefs, cx: &mut App) {
    cx.set_global(MotionGlobal(prefs));
}

/// 偏好更新（设置页）：写全局量并让所有窗口重画。正在播的入场不重播（元素状态还在），之后的按新偏好来
pub fn set(prefs: MotionPrefs, cx: &mut App) {
    cx.set_global(MotionGlobal(prefs));
    cx.refresh_windows();
}

pub fn prefs(cx: &App) -> MotionPrefs {
    cx.try_global::<MotionGlobal>().map(|g| g.0.clone()).unwrap_or_default()
}

/// 动画是否被禁用：用户关了总开关，或系统开了「减少动态效果」
pub fn disabled(cx: &App) -> bool {
    !prefs(cx).enabled || cx.reduce_motion()
}

/// 时长缩放（SPEED_FACTOR：快 0.7 / 正常 1 / 慢 1.35）
fn speed(p: &MotionPrefs) -> f32 {
    match p.speed.as_str() {
        "fast" => 0.7,
        "slow" => 1.35,
        _ => 1.,
    }
}

/// 入场位移 px（OFFSET_PX：无 0 / 轻微 8 / 明显 14）
pub fn offset(p: &MotionPrefs) -> f32 {
    match p.offset.as_str() {
        "none" => 0.,
        "light" => 8.,
        _ => 14.,
    }
}

/// GSAP `back.out(1.4)`：冲过头再收回
pub fn back_out(t: f32) -> f32 {
    const S: f32 = 1.4 * 1.70158;
    let u = t - 1.;
    1. + u * u * ((S + 1.) * u + S)
}

/// GSAP `power2.out`
pub fn power2_out(t: f32) -> f32 {
    1. - (1. - t) * (1. - t)
}

/// GSAP `power2.in`
pub fn power2_in(t: f32) -> f32 {
    t * t
}

/// CSS `ease`（cubic-bezier(.25,.1,.25,1)）
pub fn css_ease(t: f32) -> f32 {
    cubic_bezier(0.25, 0.1, 0.25, 1.)(t)
}

/// 错题本 / 学习计划空状态的弹出曲线（cubic-bezier(.34,1.56,.64,1)，会冲过头）
pub fn hero_pop(t: f32) -> f32 {
    cubic_bezier(0.34, 1.56, 0.64, 1.)(t)
}

/// CSS `cubic-bezier(x1, y1, x2, y2)`；不钳纵坐标，回弹类曲线可以出头
fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> impl Fn(f32) -> f32 {
    move |t| {
        let t = t.clamp(0., 1.);
        // 横坐标单调：二分求 u 使 x(u) = t
        let x = |u: f32| 3. * (1. - u) * (1. - u) * u * x1 + 3. * (1. - u) * u * u * x2 + u * u * u;
        let (mut lo, mut hi) = (0f32, 1f32);
        for _ in 0..24 {
            let mid = (lo + hi) / 2.;
            if x(mid) < t {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let u = (lo + hi) / 2.;
        3. * (1. - u) * (1. - u) * u * y1 + 3. * (1. - u) * u * u * y2 + u * u * u
    }
}

/// 入场的缓动：回弹开 = back.out(1.4)，关 = power2.out（gsap.defaults 的 ease）
pub fn enter_easing(cx: &App) -> Easing {
    enter_ease(&prefs(cx))
}

fn enter_ease(p: &MotionPrefs) -> Easing {
    if p.bounce {
        back_out
    } else {
        power2_out
    }
}

fn env_freeze(var: &'static str) -> Option<f32> {
    std::env::var(var).ok().and_then(|s| s.parse::<f32>().ok()).filter(|t| t.is_finite())
}

fn freeze_enter() -> Option<f32> {
    static T: OnceLock<Option<f32>> = OnceLock::new();
    *T.get_or_init(|| env_freeze("BP_MOTION_T"))
}

fn freeze_leave() -> Option<f32> {
    static T: OnceLock<Option<f32>> = OnceLock::new();
    *T.get_or_init(|| env_freeze("BP_MOTION_LEAVE_T"))
}

/// 一段动画：`dur` 秒内按 `ease` 走；设了冻结钩子则一直停在该进度
fn anim(frozen: Option<f32>, dur: Duration, ease: Easing) -> Animation {
    match frozen {
        Some(t) => Animation::new(Duration::from_secs(600)).with_easing(move |_| t),
        None => Animation::new(dur).with_easing(ease),
    }
}

/// 路由离场（MainContent 的 onLeave）：0.15s × 速度、power2.in；
/// `BP_MOTION_SKIP_LEAVE=1` 时一步走完（自测用来看进场）
pub fn route_leave(cx: &App) -> Animation {
    let p = prefs(cx);
    let frozen = freeze_leave();
    if frozen.is_none() && std::env::var_os("BP_MOTION_SKIP_LEAVE").is_some() {
        return Animation::new(Duration::from_millis(1)).with_easing(power2_in);
    }
    anim(frozen, Duration::from_secs_f32(0.15 * speed(&p)), power2_in)
}

/// 路由进场（onEnter）：默认入场
pub fn route_enter(cx: &App) -> Animation {
    let p = prefs(cx);
    anim(freeze_enter(), Duration::from_secs_f32(0.42 * speed(&p)), enter_ease(&p))
}

/// 路由过渡两段的时长（秒）：离场、进场——外壳据此判断现在画旧页还是新页
pub fn route_durations(cx: &App) -> (f32, f32) {
    let p = prefs(cx);
    let k = speed(&p);
    (0.15 * k, 0.42 * k)
}

/// 自测钩子是否冻结了路由离场（离场不结束时外壳得一直画旧页）
pub fn leave_frozen() -> bool {
    freeze_leave().is_some()
}

/// 自测钩子是否冻结了进度（外壳据此不给路由过渡收尾，好截中间帧）
pub fn frozen() -> bool {
    freeze_enter().is_some() || freeze_leave().is_some()
}

/// 一段补间：`delay` 秒后开始，`dur` × 速度因子内把 0 → 1 的进度 `d` 交给 `f`，由它照 `d` 画元素。
/// 动画禁用时直接画终值（`f(1.)`）
pub fn tween(
    id: impl Into<ElementId>,
    cx: &App,
    dur: f32,
    ease: Easing,
    delay: f32,
    f: impl Fn(f32) -> AnyElement + 'static,
) -> AnyElement {
    if disabled(cx) {
        return f(1.);
    }
    let dur = dur * speed(&prefs(cx));
    let total = dur + delay;
    // 延迟并进缓动曲线：整段时长 = 延迟 + 补间，前 delay 秒进度钳在 0
    let anim = match freeze_enter() {
        // 冻结钩子冻的是缓动之后的进度：延迟照算，曲线换成线性（否则看不出错峰）
        Some(t) => Animation::new(Duration::from_secs(600)).with_easing(move |_| (((t * total) - delay) / dur).clamp(0., 1.)),
        None => Animation::new(Duration::from_secs_f32(total)).with_easing(move |x| ease((((x * total) - delay) / dur).clamp(0., 1.))),
    };
    div()
        .into_any_element()
        .with_animation(id, anim, move |_base, d| f(d))
        .into_any_element()
}

/// 入场（v-reveal）：淡入 + 从下方 `dy` px 升到位；`dy = 0` 即纯淡入
pub fn rise(id: impl Into<ElementId>, dy: f32, delay: f32, cx: &App, el: impl IntoElement) -> AnyElement {
    let ease = enter_ease(&prefs(cx));
    rise_with(id, 0.42, ease, dy, delay, cx, el)
}

/// 同 [`rise`]，时长 / 曲线自定（空状态 hero 用的是 CSS 原值，不跟回弹偏好）
pub fn rise_with(
    id: impl Into<ElementId>,
    dur: f32,
    ease: Easing,
    dy: f32,
    delay: f32,
    cx: &App,
    el: impl IntoElement,
) -> AnyElement {
    // 元素不能克隆：每帧只画一次，画的时候才取出来
    let el = std::cell::RefCell::new(Some(el.into_any_element()));
    tween(id, cx, dur, ease, delay, move |d| {
        let inner = el.borrow_mut().take().unwrap_or_else(|| div().into_any_element());
        shift(inner, dy * (1. - d), d)
    })
}

/// 由小放大入场（空状态图标 / 插画）：`build(scale)` 照缩放比例画元素，比例 `from` → 1，同时淡入。
/// GPUI 没有 transform，缩放靠改元素自身的尺寸——放在居中的列里就是从中心放大
pub fn pop(
    id: impl Into<ElementId>,
    from: f32,
    dur: f32,
    ease: Easing,
    delay: f32,
    cx: &App,
    build: impl Fn(f32) -> AnyElement + 'static,
) -> AnyElement {
    tween(id, cx, dur, ease, delay, move |d| {
        div().flex_none().opacity(d.clamp(0., 1.)).child(build(from + (1. - from) * d)).into_any_element()
    })
}

/// 空状态 hero 的文字入场（hero-fade：0.4s、CSS ease、从下方 8px 升到位）
pub fn hero_fade(id: impl Into<ElementId>, delay: f32, el: impl IntoElement, cx: &App) -> AnyElement {
    rise_with(id, 0.4, css_ease, 8., delay, cx, el)
}

/// 页面入场（路由 enter / v-reveal 默认位移）：位移量跟「入场位移」偏好
pub fn reveal(id: impl Into<ElementId>, delay: f32, cx: &App, el: impl IntoElement) -> AnyElement {
    rise(id, offset(&prefs(cx)), delay, cx, el)
}

/// 把元素下移 `dy` px（负 = 上移）并设不透明度
pub fn shift(el: AnyElement, dy: f32, op: f32) -> AnyElement {
    div().relative().top(px(dy)).opacity(op.clamp(0., 1.)).child(el).into_any_element()
}
