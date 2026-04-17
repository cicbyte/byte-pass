//! 应用状态：ByteLog Desktop 薄客户端，本地不维护业务数据库。
//!
//! 业务数据（文章/分类/标签/媒体）全部来自远程 bytelog 实例的 REST API，
//! 本地仅持有：连接配置 + 凭据（Stronghold 加密，见 F1a）与 UI 偏好（前端 localStorage）。
//!
//! F0a 阶段为最小占位；F1a 将在此持有 reqwest client 与 Stronghold vault 句柄。

/// 应用状态
pub struct AppState;

impl AppState {
    pub fn new() -> Self {
        Self
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
