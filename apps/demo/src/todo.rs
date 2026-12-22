//! 尚未实现的组件占位页。

use std::sync::Arc;

use antd::theme::GlobalToken;
use gpui::prelude::*;
use gpui::*;

use crate::catalog::ComponentEntry;

/// 未实现组件的 TODO 页。
pub fn page(entry: &'static ComponentEntry, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .p(px(32.))
        .w_full()
        .child(
            div()
                .text_size(px(28.))
                .font_weight(FontWeight(700.))
                .child(entry.label()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(24.))
                .bg(t.map.color_bg_container.to_hsla())
                .rounded(px(t.map.border_radius_lg as f32))
                .border_1()
                .border_color(t.map.color_border.to_hsla())
                .child(
                    div()
                        .text_size(px(16.))
                        .font_weight(FontWeight(600.))
                        .child("TODO"),
                )
                .child(
                    div()
                        .text_size(px(14.))
                        .text_color(t.map.color_text_secondary.to_hsla())
                        .child("该组件示例尚未实现，后续会补齐。"),
                ),
        )
}
