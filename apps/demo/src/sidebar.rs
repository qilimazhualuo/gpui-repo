//! 左侧导航栏：标题 + 按 antd 官网分类的完整组件菜单 + 主题切换。

use std::sync::Arc;

use antd::theme::{GlobalToken, Rgba};
use gpui::prelude::*;
use gpui::*;

use crate::catalog::{CATEGORIES, ComponentCategory, ComponentEntry};
use crate::{DemoView, antd_scrollbar, theme_switch};

/// 导航菜单项。
fn menu_item(
    entry: &'static ComponentEntry,
    active: bool,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement + 'static {
    let t = token.clone();
    let bg = if active {
        t.map.color_primary_bg
    } else {
        Rgba::new(0., 0., 0., 0.)
    };
    let fg = if active {
        t.map.color_primary_text
    } else {
        t.map.color_text
    };
    let key = entry.key;
    div()
        .id(key)
        .flex()
        .items_center()
        .px(px(12.))
        .h(px(34.))
        .rounded(px(t.seed.border_radius as f32))
        .bg(bg.to_hsla())
        .text_color(fg.to_hsla())
        .text_size(px(t.map.font_size as f32))
        .cursor_pointer()
        .child(entry.label())
        .on_click(cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
            view.page = Some(key);
            view.scroll_handle.set_offset(point(px(0.), px(0.)));
            cx.notify();
        }))
}

/// 单个分类：分类标题 + 组件菜单项列表。
fn category_section(
    category: &'static ComponentCategory,
    page: &'static str,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement + 'static {
    let t = token.clone();
    let mut items: Vec<AnyElement> = Vec::with_capacity(category.items.len());
    for entry in category.items {
        items.push(menu_item(entry, page == entry.key, cx, token).into_any_element());
    }
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .px(px(12.))
                .pt(px(8.))
                .pb(px(4.))
                .text_size(px(12.))
                .text_color(t.map.color_text_tertiary.to_hsla())
                .child(category.title),
        )
        .children(items)
}

/// 左侧导航栏：标题 / 按分类的组件菜单 / 主题切换。
/// 组件菜单区域独立滚动，高度不足时显示滚动条；标题与底部主题切换保持固定。
pub fn sidebar(
    page: &'static str,
    mode: usize,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
    scroll_handle: &ScrollHandle,
) -> impl IntoElement {
    let t = token.clone();
    let mut sections: Vec<AnyElement> = Vec::with_capacity(CATEGORIES.len());
    for category in CATEGORIES {
        sections.push(category_section(category, page, cx, token).into_any_element());
    }
    let menu_scroll = div()
        .id("sidebar-menu-scroll")
        .size_full()
        .flex()
        .flex_col()
        .gap(px(4.))
        .overflow_y_scroll()
        .track_scroll(scroll_handle)
        .children(sections);
    let theme_switch = theme_switch::theme_switch(mode, cx, token);

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .flex_shrink_0()
        .p(px(16.))
        .w(px(256.))
        .h_full()
        .bg(t.map.color_bg_container.to_hsla())
        .border_1()
        .border_color(t.map.color_border.to_hsla())
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .flex_shrink_0()
                .child(
                    div()
                        .text_size(px(18.))
                        .font_weight(FontWeight(700.))
                        .child("Antd GPUI"),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(t.map.color_text_tertiary.to_hsla())
                        .child("Design Token 复刻 · gpui-kit"),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .flex_1()
                .min_h(px(0.))
                .child(
                    div()
                        .text_size(px(12.))
                        .flex_shrink_0()
                        .text_color(t.map.color_text_tertiary.to_hsla())
                        .child("组件"),
                )
                .child(
                    div()
                        .flex_1()
                        .min_h(px(0.))
                        .relative()
                        .child(menu_scroll)
                        .child(antd_scrollbar(scroll_handle, token)),
                ),
        )
        .child(div().flex_shrink_0().child(theme_switch))
}
