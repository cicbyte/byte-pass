//! events —— 屏幕向外壳发出的事件（导航、解锁/锁定联动）。

use crate::route::Route;

pub enum AppEvent {
    /// 跳转路由
    Navigate(Route),
    /// 解锁成功，外壳切回主界面
    VaultUnlocked,
    /// 保险库被锁定（手动/自动/系统联动），外壳切回解锁页
    VaultLocked,
    /// 条目数据变化，外壳通知当前列表类屏幕刷新
    DataChanged,
}
