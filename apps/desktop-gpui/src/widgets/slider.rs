//! slider —— antd Slider 的对标（设置 · 悬浮刷题用）。
//!
//! 4px 灰色轨道 + 主色已走过的一段 + 14px 白色滑块（主色细描边 + 阴影）；点轨道跳转、按住拖动。
//! 禁用：已走过的一段转灰、滑块描边转灰。
//!
//! 命中盒在 prepaint 插入、监听在 paint 注册（库对各阶段有断言）。监听是整窗范围的，
//! 拖动中靠 [`SliderState::dragging`] 判断，而不是比对命中盒——命中盒 id 每次重绘都会
//! 重新分配，滑块一动就重绘，按下时记下的 id 到抬起时已经对不上了。
//! 旧一帧的监听读的也是同一份状态，所以按下后不必等下一帧就能接住移动 / 抬起。

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::style::*;

/// 轨道粗细 / 滑块直径
const TRACK_H: f32 = 4.;
const THUMB: f32 = 14.;

pub enum SliderEvent {
    /// 值变化（拖动 / 点击）
    Change(f32),
    /// 松开鼠标
    Release(f32),
}

pub struct SliderState {
    min: f32,
    max: f32,
    step: f32,
    value: f32,
    /// 按住拖动中（从按下到抬起）
    dragging: bool,
}

impl EventEmitter<SliderEvent> for SliderState {}

impl SliderState {
    pub fn new(min: f32, max: f32, step: f32, value: f32) -> Self {
        let mut this = Self { min, max, step: step.max(0.), value, dragging: false };
        this.value = this.snap(value);
        this
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    /// 程序设值：按步长取整、夹在范围内；有变化才发事件
    pub fn set_value(&mut self, v: f32, cx: &mut Context<Self>) {
        let v = self.snap(v);
        if (v - self.value).abs() > f32::EPSILON {
            self.value = v;
            cx.emit(SliderEvent::Change(v));
        }
        cx.notify();
    }

    fn snap(&self, v: f32) -> f32 {
        let v = v.clamp(self.min, self.max);
        if self.step > 0. {
            (self.min + ((v - self.min) / self.step).round() * self.step).clamp(self.min, self.max)
        } else {
            v
        }
    }
}

#[derive(IntoElement)]
pub struct SliderEl {
    state: Entity<SliderState>,
    id: &'static str,
    /// None = 撑满父容器剩余宽度（滑块位置按布局结果算，不要求事先知道宽度）
    width: Option<f32>,
    disabled: bool,
}

/// 滑块：固定宽度
pub fn slider(state: &Entity<SliderState>, id: &'static str, width: f32) -> SliderEl {
    SliderEl { state: state.clone(), id, width: Some(width), disabled: false }
}

/// 滑块：撑满父容器剩余宽度（`flex: 1`）
pub fn slider_fill(state: &Entity<SliderState>, id: &'static str) -> SliderEl {
    SliderEl { state: state.clone(), id, width: None, disabled: false }
}

impl SliderEl {
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for SliderEl {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = cx.palette();
        let (min, max, value) = {
            let s = self.state.read(cx);
            (s.min, s.max, s.value)
        };
        let pct = if max > min { ((value - min) / (max - min)).clamp(0., 1.) } else { 0. };
        let state = self.state.clone();
        let (rail, off) = if p.dark { (hsla(0., 0., 1., 0.08), hsla(0., 0., 1., 0.25)) } else { (hsla(0., 0., 0., 0.06), hsla(0., 0., 0., 0.25)) };
        let (track, thumb_border) = if self.disabled { (off, off) } else { (p.primary, p.primary) };
        // 轨道边界：每帧绘制时回报（点击 / 拖动换算用）
        let bounds: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
        let set_from_x = {
            let (state, bounds) = (state.clone(), bounds.clone());
            move |x: Pixels, cx: &mut App, begin: bool| {
                let Some(b) = bounds.get() else { return };
                let travel = (f32::from(b.size.width) - THUMB).max(0.);
                let frac = ((f32::from(x) - f32::from(b.origin.x) - THUMB / 2.) / travel).clamp(0., 1.);
                state.update(cx, |s, cx| {
                    if begin {
                        s.dragging = true;
                    }
                    s.set_value(s.min + frac * (s.max - s.min), cx);
                });
            }
        };

        div()
            .id(self.id)
            .relative()
            .h(px(THUMB))
            .when_some(self.width, |d, w| d.flex_none().w(px(w)))
            .when(self.width.is_none(), |d| d.flex_1().min_w_0())
            // 命中区比轨道高一点：14px 太细不好点
            .child(
                canvas(
                    {
                        let bounds = bounds.clone();
                        move |b, window, _| {
                            bounds.set(Some(b));
                            window.insert_hitbox(b.dilate(px(4.)), HitboxBehavior::Normal)
                        }
                    },
                    {
                        let (on_down, on_move, disabled) = (set_from_x.clone(), set_from_x.clone(), self.disabled);
                        let (move_state, up_state) = (state.clone(), state.clone());
                        move |_, hitbox, window, _| {
                            let hitbox_id = hitbox.id;
                            window.on_mouse_event(move |ev: &MouseDownEvent, phase, window, cx| {
                                if phase == DispatchPhase::Bubble && hitbox_id.is_hovered(window) && !disabled {
                                    cx.stop_propagation();
                                    on_down(ev.position.x, cx, true);
                                }
                            });
                            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, _, cx| {
                                if phase == DispatchPhase::Bubble && move_state.read(cx).dragging {
                                    on_move(ev.position.x, cx, false);
                                }
                            });
                            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                                if phase == DispatchPhase::Bubble && up_state.read(cx).dragging {
                                    up_state.update(cx, |s, cx| {
                                        s.dragging = false;
                                        let v = s.value;
                                        cx.emit(SliderEvent::Release(v));
                                    });
                                }
                            });
                        }
                    },
                )
                .absolute()
                .inset_0(),
            )
            .when(!self.disabled, |d| d.cursor_pointer())
            .when(self.disabled, |d| d.cursor_not_allowed())
            // 轨道：灰色通底 + 主色「已走过」的一段
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px((THUMB - TRACK_H) / 2.))
                    .h(px(TRACK_H))
                    .rounded_full()
                    .bg(rail),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top(px((THUMB - TRACK_H) / 2.))
                    .h(px(TRACK_H))
                    .w(relative(pct))
                    .rounded_full()
                    .bg(track),
            )
            // 滑块：挂在一根宽度 = 进度的隐形条末端，圆心正好落在轨道的进度处
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .h(px(THUMB))
                    .w(relative(pct))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .right(px(-THUMB / 2.))
                            .size(px(THUMB))
                            .rounded_full()
                            .border_2()
                            .border_color(thumb_border)
                            .bg(hsla(0., 0., 1., 1.))
                            .shadow_sm(),
                    ),
            )
    }
}
