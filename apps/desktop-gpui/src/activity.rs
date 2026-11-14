//! activity —— 应用内用户活动追踪（自动锁定按「距上次操作本应用」计时）。
//!
//! 任意 byte-pass 窗口收到鼠标按下 / 抬起 / 移动 / 滚轮时调用 [`AppState::record_activity`]；
//! 键盘在 `observe_keystrokes` 里记录；快速窗口每次唤出也记一次。这样用户在操作别的程序时，
//! 闲置的密码库仍会按时自动锁定，而在本应用内持续使用（含快速搜索/快速添加）不会误锁。

use std::sync::Arc;

use gpui_kit::*;

use crate::state::AppState;

/// 注册下一帧的窗口级鼠标监听（必须在 paint 阶段调用；每帧探测画布会重新挂上）
pub fn register_mouse_activity(window: &mut Window, state: &Arc<AppState>) {
    let active = state.clone();
    window.on_mouse_event(move |_: &MouseMoveEvent, phase, _, _| {
        if phase == DispatchPhase::Capture {
            active.record_activity();
        }
    });
    let active = state.clone();
    window.on_mouse_event(move |_: &MouseDownEvent, phase, _, _| {
        if phase == DispatchPhase::Capture {
            active.record_activity();
        }
    });
    let active = state.clone();
    window.on_mouse_event(move |_: &MouseUpEvent, phase, _, _| {
        if phase == DispatchPhase::Capture {
            active.record_activity();
        }
    });
    let active = state.clone();
    window.on_mouse_event(move |_: &ScrollEvent, phase, _, _| {
        if phase == DispatchPhase::Capture {
            active.record_activity();
        }
    });
}

/// 铺满窗口的隐形探针：每次 paint 末尾续期窗口级鼠标活动监听。
/// 样式同外壳的 hover 探针：absolute inset_0、无背景无交互（不挡下层命中）。
pub fn mouse_probe(state: Arc<AppState>) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            register_mouse_activity(window, &state);
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}
