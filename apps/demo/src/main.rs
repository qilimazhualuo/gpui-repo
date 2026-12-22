//! Demo：仿 antd 组件站 —— 左侧组件列表 + 组件页（Button / FloatButton）。

mod anchor;
mod breadcrumb;
mod button;
mod catalog;
mod divider;
mod dropdown;
mod flex;
mod float_button;
mod grid;
mod icons;
mod layout;
mod masonry;
mod menu;
mod pagination;
mod sidebar;
mod space;
mod splitter;
mod theme_switch;
mod todo;
mod typography;

use std::sync::Arc;

use antd::theme::{self, Algorithm, AntTheme, GlobalToken, ThemeConfig};
use antd::FloatButton;
use gpui::base::{Scrollbar, ScrollbarMode};
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::rsx;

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
pub(crate) fn antd_scrollbar(handle: &ScrollHandle, token: &Arc<GlobalToken>) -> impl IntoElement {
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

#[derive(Default)]
struct DemoView {
    /// 当前组件页的目录 key（见 `catalog`），默认 Button。
    page: Option<&'static str>,
    /// 0 = 默认, 1 = 暗色, 2 = 紧凑
    mode: usize,
    scroll_handle: ScrollHandle,
    /// 左侧组件列表滚动句柄。
    sidebar_scroll_handle: ScrollHandle,
    /// Button 示例页的交互状态（尺寸选择、图标位置、加载态、下拉菜单）。
    button_state: button::PageState,
    /// Flex 示例页的交互状态（方向、对齐方式、间距）。
    flex_state: flex::PageState,
    /// Layout 示例页的交互状态（受控折叠、响应式断点、回调记录）。
    layout_state: layout::PageState,
    /// Masonry 示例页的交互状态（动态条目、持续更新高度）。
    masonry_state: masonry::PageState,
    /// Menu 示例页的交互状态（回调记录、受控展开、模式与折叠状态）。
    menu_state: menu::PageState,
    /// Pagination 示例页的交互状态（回调记录与受控页码）。
    pagination_state: pagination::PageState,
    /// Space 示例页的交互状态（间距大小、行内换行单列开关）。
    space_state: space::PageState,
    /// Splitter 示例页的交互状态（受控尺寸、折叠动画、图标模式）。
    splitter_state: splitter::PageState,
    /// Anchor 示例页的交互状态（各示例滚动句柄、回调记录、自定义高亮开关）。
    anchor_state: anchor::PageState,
    /// Breadcrumb 示例页的交互状态（点击 / 菜单回调记录）。
    breadcrumb_state: breadcrumb::PageState,
    /// Dropdown 示例页的交互状态（回调记录、受控状态、选中项）。
    dropdown_state: dropdown::PageState,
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let token = theme::current(cx);
        let viewport_width = f32::from(window.viewport_size().width);
        let current_page = self.page.unwrap_or("button");
        let current_entry =
            catalog::entry(current_page).unwrap_or(&catalog::CATEGORIES[0].items[0]);

        // —— 当前组件页（需要 &mut cx，先于 sidebar 构造以规避借用重叠） ——
        let page_content = if !current_entry.implemented {
            todo::page(current_entry, &token).into_any_element()
        } else {
            match current_entry.key {
                "button" => button::page(&token, &self.button_state, cx).into_any_element(),
                "float-button" => float_button::page(&token).into_any_element(),
                "icon" => icons::page(&token).into_any_element(),
                "typography" => typography::page(&token).into_any_element(),
                "divider" => divider::page(&token).into_any_element(),
                "flex" => flex::page(&token, &self.flex_state, cx).into_any_element(),
                "grid" => grid::page(&token, viewport_width).into_any_element(),
                "layout" => layout::page(&token, &self.layout_state, viewport_width, cx).into_any_element(),
                "masonry" => masonry::page(&token, &self.masonry_state, viewport_width, cx).into_any_element(),
                "menu" => menu::page(&token, &self.menu_state, cx).into_any_element(),
                "pagination" => pagination::page(&token, &self.pagination_state, cx).into_any_element(),
                "space" => space::page(&token, &self.space_state, cx).into_any_element(),
                "splitter" => splitter::page(&token, &self.splitter_state, cx).into_any_element(),
                "anchor" => anchor::page(&token, &self.anchor_state, cx).into_any_element(),
                "breadcrumb" => breadcrumb::page(&token, &self.breadcrumb_state, cx).into_any_element(),
                "dropdown" => dropdown::page(&token, &self.dropdown_state, cx).into_any_element(),
                _ => todo::page(current_entry, &token).into_any_element(),
            }
        };

        // —— 左侧导航 ——
        let sidebar = sidebar::sidebar(
            current_entry.key,
            self.mode,
            cx,
            &token,
            &self.sidebar_scroll_handle,
        );

        // —— 常驻浮动按钮 ——
        let scroll_handle = self.scroll_handle.clone();

        rsx! {
            <div class="size-full flex" bg={token.map.color_bg_layout.to_hsla()} text_color={token.map.color_text.to_hsla()}>
                {sidebar.into_any_element()}

                <div class="flex-1 min-w-0 flex flex-col relative">
                    <div id="page-scroll" class="flex-1 min-h-0 flex flex-col overflow-y-scroll" track_scroll={&self.scroll_handle}>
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
        cx.set_app_identity("antd-gpui-demo", "Antd GPUI Demo");

        // 窗口/任务栏图标（X11 通过 _NET_WM_ICON；Wayland/KDE 通过 app_id + .desktop）
        let icon = image::load_from_memory(include_bytes!("../assets/icon.png"))
            .ok()
            .map(|img| Arc::new(img.to_rgba8()));

        // 窗口尺寸 = 所在显示器可视区域（不含任务栏）的 75%，居中放置
        let display = cx.active_display().or_else(|| cx.primary_display());
        let screen = display
            .map(|d| d.visible_bounds())
            .unwrap_or_else(|| Bounds::new(point(px(0.), px(0.)), size(px(1200.), px(600.))));
        let width = screen.size.width * 0.75;
        let height = screen.size.height * 0.85;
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
                app_id: Some("antd-gpui-demo".into()),
                icon,
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| DemoView::default()),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
