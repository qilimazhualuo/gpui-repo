//! Demo：仿 antd 组件站 —— 左侧组件列表 + 组件页（Button / FloatButton）。

mod button;
mod float_button;

use std::sync::Arc;

use antd::theme::{self, Algorithm, AntTheme, GlobalToken, Rgba, ThemeConfig};
use antd::FloatButton;
use gpui::base::{Scrollbar, ScrollbarMode};
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::{rsx, rsx_listener};

/// 组件页通用：小节标题。
pub(crate) fn section_title(title: &'static str, desc: &'static str, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    rsx! {
        <div class="flex flex-col gap-[8px]" text_color={t.map.color_text.to_hsla()}>
            <div class="text-[16px] font-bold">{title}</div>
            <div class="text-[14px]">{desc}</div>
        </div>
    }
}

/// 组件页通用：示例卡片。
pub(crate) fn card(children: impl IntoElement, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    rsx! {
        <div
            class="flex flex-col gap-[16px] p-[24px]"
            bg={t.map.color_bg_container.to_hsla()}
            rounded={px(t.map.border_radius_lg as f32)}
            border_1
            border_color={t.map.color_border.to_hsla()}
        >
            {children}
        </div>
    }
}

/// antd 风格滚动条（细轨道 + 悬停加深的滑块）。
fn antd_scrollbar(handle: &ScrollHandle, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    Scrollbar::vertical(handle)
        .mode(ScrollbarMode::Hover)
        .styles(move |s| {
            s.track(|track| track.bg(transparent_black()).width(px(10.)))
                .track_hover(|track| track.bg(transparent_black()).width(px(10.)))
                .track_active(|track| track.bg(transparent_black()).width(px(10.)))
                .thumb(|thumb| {
                    thumb.bg(t.map.color_border.to_hsla())
                        .width(px(10.))
                        .inset(px(2.))
                        .radius(px(5.))
                        .min_length(px(32.))
                })
                .thumb_hover(|thumb| thumb.bg(t.map.color_text_quaternary.to_hsla()))
                .thumb_active(|thumb| thumb.bg(t.map.color_text_tertiary.to_hsla()))
        })
}

/// 左侧导航菜单项。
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

/// 主题切换按钮（侧边栏底部）。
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

#[derive(Default)]
struct DemoView {
    /// 0 = Button, 1 = FloatButton
    page: usize,
    /// 0 = 默认, 1 = 暗色, 2 = 紧凑
    mode: usize,
    scroll_handle: ScrollHandle,
}

impl DemoView {
    fn config_for(mode: usize) -> ThemeConfig {
        match mode {
            1 => ThemeConfig {
                algorithm: vec![Algorithm::Dark],
                ..Default::default()
            },
            2 => ThemeConfig {
                algorithm: vec![Algorithm::Compact],
                ..Default::default()
            },
            _ => ThemeConfig::default(),
        }
    }
}

impl Render for DemoView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let token = theme::current(cx);

        // —— 左侧导航 ——
        let sidebar = {
            let t = token.clone();
            rsx! {
                <div
                    class="flex flex-col justify-between p-[16px]"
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
                            {menu_item("Button 按钮", self.page == 0, 0, cx, &token).into_any_element()}
                            {menu_item("FloatButton 浮动按钮", self.page == 1, 1, cx, &token).into_any_element()}
                        </div>
                    </div>
                    <div class="flex flex-col gap-[8px]">
                        <div class="text-[12px]" text_color={t.map.color_text_tertiary.to_hsla()}>{"主题"}</div>
                        <div class="flex gap-[8px]">
                            {theme_button("默认", 0, self.mode == 0, cx, &token).into_any_element()}
                            {theme_button("暗色", 1, self.mode == 1, cx, &token).into_any_element()}
                            {theme_button("紧凑", 2, self.mode == 2, cx, &token).into_any_element()}
                        </div>
                    </div>
                </div>
            }
        };

        // —— 当前组件页 ——
        let page_content = match self.page {
            0 => button::page(&token).into_any_element(),
            _ => float_button::page(&token).into_any_element(),
        };

        // —— 常驻浮动按钮 ——
        let scroll_handle = self.scroll_handle.clone();

        rsx! {
            <div class="size-full flex" bg={token.map.color_bg_layout.to_hsla()} text_color={token.map.color_text.to_hsla()}>
                {sidebar.into_any_element()}

                <div class="flex-1 flex flex-col relative">
                    <div id="page-scroll" class="size-full overflow-y-scroll" track_scroll={&self.scroll_handle}>
                        {page_content}
                    </div>

                    {antd_scrollbar(&self.scroll_handle, &token).into_any_element()}

                    {FloatButton::new("↑")
                        .primary()
                        .on_click(move |_, _, _| {
                            scroll_handle.set_offset(point(px(0.), px(0.)));
                        })
                        .into_any_element()}
                </div>
            </div>
        }
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx: &mut App| {
        gpui::init(cx);
        AntTheme::update(cx, ThemeConfig::default());

        // 窗口尺寸 = 所在显示器可视区域（不含任务栏）的 75%，居中放置
        let display = cx.active_display().or_else(|| cx.primary_display());
        let screen = display
            .map(|d| d.visible_bounds())
            .unwrap_or_else(|| Bounds::new(point(px(0.), px(0.)), size(px(1200.), px(600.))));
        let width = screen.size.width * 0.75;
        let height = screen.size.height * 0.75;
        let origin = screen.origin
            + point(
                (screen.size.width - width) / 2.,
                (screen.size.height - height) / 2.,
            );

        gpui::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                    origin,
                    size(width, height),
                ))),
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| DemoView::default()),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
