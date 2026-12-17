//! 左侧导航栏：标题 + 组件菜单 + 主题切换。

use std::sync::Arc;

use antd::theme::{GlobalToken, Rgba};
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::{rsx, rsx_listener};

use crate::{DemoView, theme_switch};

/// 导航菜单项。
fn menu_item(
    label: &'static str,
    active: bool,
    page: usize,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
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
    rsx! {
        <div
            id={("demo-menu", page)}
            class="flex items-center px-[16px]"
            h={px(36.)}
            rounded={px(t.seed.border_radius as f32)}
            bg={bg.to_hsla()}
            text_color={fg.to_hsla()}
            cursor_pointer
            on_click={rsx_listener!(cx, notify, move |view, _, _, _| {
                view.page = page;
            })}
        >
            {label}
        </div>
    }
}

/// 左侧导航栏：标题 / 组件菜单 / 主题切换。
pub fn sidebar(
    page: usize,
    mode: usize,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    rsx! {
        <div
            class="flex flex-col justify-between flex-shrink-0 p-[16px]"
            w={px(220.)}
            h_full
            bg={t.map.color_bg_container.to_hsla()}
            border_1
            border_color={t.map.color_border.to_hsla()}
        >
            <div class="flex flex-col gap-[16px]">
                <div class="flex flex-col gap-[4px]">
                    <div class="text-[18px] font-bold">{"Antd GPUI"}</div>
                    <div class="text-[12px]" text_color={t.map.color_text_tertiary.to_hsla()}>
                        {"Design Token 复刻 · gpui-kit"}</div>
                </div>
                <div class="flex flex-col gap-[4px]">
                    <div class="text-[12px]" text_color={t.map.color_text_tertiary.to_hsla()}>{"组件"}</div>
                    {menu_item("Button 按钮", page == 0, 0, cx, token).into_any_element()}
                    {menu_item("FloatButton 浮动按钮", page == 1, 1, cx, token).into_any_element()}
                    {menu_item("Icon 图标", page == 2, 2, cx, token).into_any_element()}
                    {menu_item("Typography 排版", page == 3, 3, cx, token).into_any_element()}
                    {menu_item("Divider 分割线", page == 4, 4, cx, token).into_any_element()}
                </div>
            </div>
            {theme_switch::theme_switch(mode, cx, token).into_any_element()}
        </div>
    }
}
