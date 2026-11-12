//! settings_common —— 设置分区共用版式。

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::style::*;
use crate::widgets::text;

/// 分区标题（.pane-title：16px / 600 / 主文字色，下边距 16）
pub fn pane_title(p: &Palette, s: &'static str) -> Div {
    text(s)
        .text_size(px(16.))
        .line_height(relative(1.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_primary)
        .mb(px(16.))
}
