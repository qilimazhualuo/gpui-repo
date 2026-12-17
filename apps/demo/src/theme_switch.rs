//! 主题切换：默认 / 暗色 / 紧凑。

use std::sync::Arc;

use antd::theme::{AntTheme, GlobalToken};
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::{rsx, rsx_listener};

use crate::DemoView;

/// 主题切换按钮。
fn theme_button(
    label: &'static str,
    mode: usize,
    active: bool,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    let bg = if active {
        t.map.color_primary
    } else {
        t.map.color_bg_container
    };
    let fg = if active {
        t.alias.color_text_light_solid
    } else {
        t.map.color_text
    };
    let border = if active {
        t.map.color_primary
    } else {
        t.map.color_border
    };
    rsx! {
        <div
            id={("demo-theme", mode)}
            class="flex items-center justify-center px-[12px]"
            h={px(t.map.control_height_sm as f32)}
            rounded={px(t.seed.border_radius as f32)}
            bg={bg.to_hsla()}
            border_1
            border_color={border.to_hsla()}
            text_color={fg.to_hsla()}
            cursor_pointer
            on_click={rsx_listener!(cx, notify, move |view, _, _, cx| {
                view.mode = mode;
                AntTheme::update(cx, DemoView::config_for(mode));
            })}
        >
            {label}
        </div>
    }
}

/// 主题切换区：标题 + 默认 / 暗色 / 紧凑按钮。
pub fn theme_switch(
    mode: usize,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    rsx! {
        <div class="flex flex-col gap-[8px]">
            <div class="text-[12px]" text_color={t.map.color_text_tertiary.to_hsla()}>{"主题"}</div>
            <div class="flex gap-[8px]">
                {theme_button("默认", 0, mode == 0, cx, token).into_any_element()}
                {theme_button("暗色", 1, mode == 1, cx, token).into_any_element()}
                {theme_button("紧凑", 2, mode == 2, cx, token).into_any_element()}
            </div>
        </div>
    }
}
