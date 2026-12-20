//! Layout 布局页：对齐 antd 官方示例
//! （基础结构 / 顶部布局 / 顶部-侧边布局 / 侧边栏 / 自定义触发器 / 折叠覆盖 / 响应式 / 组件 Token）。

use std::sync::Arc;

use antd::theme::{GlobalToken, LayoutToken, Padding, Rgba};
use antd::{
    Breakpoint, CollapseType, Layout, LayoutSider, SiderCollapseEvent, SiderTheme,
};
use antd_icons::{
    DesktopOutlined, FileOutlined, LaptopOutlined, MenuFoldOutlined, MenuUnfoldOutlined,
    NotificationOutlined, PieChartOutlined, TeamOutlined, UploadOutlined, UserOutlined,
    VideoCameraOutlined,
};
use gpui::prelude::*;
use gpui::{div, px, AnyElement, App, ClickEvent, Div, FontWeight, IntoElement, SharedString, Window};
use gpui_rsx::rsx;

use crate::{card, section_title, DemoView};

const WHITE: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff);
const TRANSPARENT: Rgba = Rgba::from_bytes(0, 0, 0, 0);
const DEMO_HEADER_BG: Rgba = Rgba::from_bytes(0x40, 0x96, 0xff, 0xff);
const DEMO_CONTENT_BG: Rgba = Rgba::from_bytes(0x09, 0x58, 0xd9, 0xff);
const DEMO_SIDER_BG: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff);

/// Layout 页交互状态（受控折叠、响应式断点与回调记录）。
#[derive(Clone)]
pub struct PageState {
    pub side_collapsed: bool,
    pub custom_collapsed: bool,
    pub overlay_collapsed: bool,
    pub responsive_collapsed: bool,
    pub responsive_broken: bool,
    pub last_collapse: Option<SiderCollapseEvent>,
}

impl Default for PageState {
    fn default() -> Self {
        Self {
            side_collapsed: false,
            custom_collapsed: false,
            overlay_collapsed: false,
            responsive_collapsed: false,
            responsive_broken: false,
            last_collapse: None,
        }
    }
}


fn demo_section(
    title: &'static str,
    desc: &'static str,
    content: impl IntoElement,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    rsx! {
        <div class="flex flex-col gap-[16px]">
            {section_title(title, desc, token).into_any_element()}
            {card(content.into_any_element(), token).into_any_element()}
        </div>
    }
}

fn caption(text: impl Into<SharedString>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    div()
        .text_size(px(12.))
        .text_color(t.map.color_text_secondary.to_hsla())
        .child(text.into())
}

fn status_caption(text: String, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    div()
        .px(px(10.))
        .py(px(6.))
        .rounded(px(t.map.border_radius_sm as f32))
        .bg(t.map.color_fill_secondary.to_hsla())
        .text_color(t.map.color_text_secondary.to_hsla())
        .text_size(px(12.))
        .child(text)
}

fn event_text(event: Option<SiderCollapseEvent>) -> String {
    match event {
        Some(event) => format!(
            "onCollapse(collapsed = {}, type = \"{}\")",
            event.collapsed,
            event.collapse_type.as_str()
        ),
        None => "onCollapse: 尚未触发".to_string(),
    }
}

// ======================================================================
// 通用模拟元素（Menu / Breadcrumb 尚未实现，使用轻量占位保持 antd 视觉结构）
// ======================================================================

#[derive(Clone, Copy)]
enum NavIcon {
    PieChart,
    Desktop,
    Team,
    File,
    User,
    VideoCamera,
    Upload,
    Laptop,
    Notification,
}

fn nav_icon(icon: NavIcon) -> AnyElement {
    match icon {
        NavIcon::PieChart => PieChartOutlined::new().size(px(16.)).into_any_element(),
        NavIcon::Desktop => DesktopOutlined::new().size(px(16.)).into_any_element(),
        NavIcon::Team => TeamOutlined::new().size(px(16.)).into_any_element(),
        NavIcon::File => FileOutlined::new().size(px(16.)).into_any_element(),
        NavIcon::User => UserOutlined::new().size(px(16.)).into_any_element(),
        NavIcon::VideoCamera => VideoCameraOutlined::new().size(px(16.)).into_any_element(),
        NavIcon::Upload => UploadOutlined::new().size(px(16.)).into_any_element(),
        NavIcon::Laptop => LaptopOutlined::new().size(px(16.)).into_any_element(),
        NavIcon::Notification => NotificationOutlined::new().size(px(16.)).into_any_element(),
    }
}

fn side_menu_item(
    label: &'static str,
    icon: NavIcon,
    selected: bool,
    collapsed: bool,
    theme: SiderTheme,
    token: &Arc<GlobalToken>,
) -> Div {
    let t = token.clone();
    let dark = matches!(theme, SiderTheme::Dark);
    let (bg, fg) = if selected {
        if dark {
            (t.map.color_primary, t.alias.color_text_light_solid)
        } else {
            (t.map.color_primary_bg, t.map.color_primary_text)
        }
    } else if dark {
        (TRANSPARENT, Rgba::from_bytes(0xff, 0xff, 0xff, 0xb3))
    } else {
        (TRANSPARENT, t.map.color_text)
    };

    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .when(collapsed, |el| el.justify_center().gap(px(0.)))
        .h(px(40.))
        .px(px(12.))
        .rounded(px(t.map.border_radius_sm as f32))
        .bg(bg.to_hsla())
        .text_color(fg.to_hsla())
        .text_size(px(t.map.font_size as f32))
        .cursor_pointer()
        .child(nav_icon(icon))
        .when(!collapsed, |el| el.child(label))
}

fn side_menu(
    items: &[(&'static str, NavIcon)],
    selected: usize,
    collapsed: bool,
    theme: SiderTheme,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    div().flex().flex_col().gap(px(4.)).p(px(8.)).children(
        items.iter().enumerate().map(move |(index, (label, icon))| {
            side_menu_item(label, *icon, index == selected, collapsed, theme, &t)
        }),
    )
}

fn logo(collapsed: bool, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    div()
        .flex()
        .items_center()
        .justify_center()
        .h(px(32.))
        .mt(px(16.))
        .mb(px(16.))
        .ml(px(if collapsed { 24. } else { 16. }))
        .w(px(if collapsed { 32. } else { 168. }))
        .rounded(px(6.))
        .bg(t.map.color_primary.to_hsla())
        .text_color(WHITE.to_hsla())
        .text_size(px(if collapsed { 16. } else { 15. }))
        .font_weight(FontWeight(600.))
        .child(if collapsed { "A" } else { "Ant Design" })
}

fn header_logo(token: &Arc<GlobalToken>, light: bool) -> impl IntoElement {
    let t = token.clone();
    div()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .w(px(32.))
        .h(px(32.))
        .rounded(px(6.))
        .bg(if light {
            t.map.color_primary
        } else {
            WHITE
        }
        .to_hsla())
        .text_color(if light {
            WHITE
        } else {
            t.map.color_primary
        }
        .to_hsla())
        .text_size(px(18.))
        .font_weight(FontWeight(700.))
        .child("A")
}

fn horizontal_nav(
    labels: &[&'static str],
    active: usize,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    let nav_height = LayoutToken::derive(&t).header_height as f32;
    div().flex().items_center().h_full().children(
        labels.iter().enumerate().map(move |(index, label)| {
            let selected = index == active;
            div()
                .flex()
                .items_center()
                .h(px(nav_height))
                .px(px(16.))
                .text_size(px(t.map.font_size as f32))
                .text_color(if selected {
                    WHITE.to_hsla()
                } else {
                    Rgba::from_bytes(0xff, 0xff, 0xff, 0xb3).to_hsla()
                })
                .when(selected, |el| el.bg(t.map.color_primary.to_hsla()))
                .cursor_pointer()
                .child(*label)
        }),
    )
}

fn breadcrumb(items: &[&'static str], token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let mut row = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .text_size(px(t.map.font_size as f32))
        .text_color(t.map.color_text_secondary.to_hsla());
    for (index, item) in items.iter().enumerate() {
        if index > 0 {
            row = row.child("/");
        }
        row = row.child(*item);
    }
    row
}

fn content_panel(label: &'static str, min_height: f32, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    div()
        .p(px(24.))
        .min_h(px(min_height))
        .bg(t.map.color_bg_container.to_hsla())
        .text_color(t.map.color_text.to_hsla())
        .text_size(px(t.map.font_size as f32))
        .rounded(px(t.map.border_radius_lg as f32))
        .child(label)
}

fn footer_text(token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    div()
        .flex()
        .items_center()
        .justify_center()
        .text_align(gpui::TextAlign::Center)
        .child(format!(
            "Ant Design ©2026 Created by Ant UED · radius {}",
            t.map.border_radius_lg
        ))
}

fn basic_header() -> impl IntoElement {
    Layout::header()
        .flex()
        .items_center()
        .justify_center()
        .h(px(48.))
        .px(px(16.))
        .bg(DEMO_HEADER_BG.to_hsla())
        .text_color(WHITE.to_hsla())
        .text_size(px(14.))
        .child("Header")
}

fn basic_footer() -> impl IntoElement {
    Layout::footer()
        .flex()
        .items_center()
        .justify_center()
        .py(px(10.))
        .px(px(16.))
        .bg(DEMO_HEADER_BG.to_hsla())
        .text_color(WHITE.to_hsla())
        .text_size(px(14.))
        .child("Footer")
}

fn basic_content() -> impl IntoElement {
    Layout::content()
        .flex()
        .items_center()
        .justify_center()
        .bg(DEMO_CONTENT_BG.to_hsla())
        .text_color(WHITE.to_hsla())
        .text_size(px(14.))
        .min_h(px(92.))
        .child("Content")
}

fn basic_sider(width: &'static str) -> impl IntoElement {
    Layout::sider()
        .width(width)
        .flex()
        .items_center()
        .justify_center()
        .bg(DEMO_SIDER_BG.to_hsla())
        .text_color(WHITE.to_hsla())
        .text_size(px(14.))
        .child("Sider")
}

fn basic_preview_shell(layout: impl IntoElement) -> impl IntoElement {
    div()
        .w_full()
        .h(px(180.))
        .rounded(px(8.))
        .overflow_hidden()
        .child(layout)
}

// ======================================================================
// 各部分预览
// ======================================================================

fn basic_structure() -> impl IntoElement {
    let first = basic_preview_shell(
        Layout::new()
            .w_full()
            .h_full()
            .child(basic_header())
            .child(basic_content())
            .child(basic_footer()),
    );

    let second = basic_preview_shell(
        Layout::new()
            .w_full()
            .h_full()
            .child(basic_header())
            .child(
                Layout::new()
                    .has_sider(true)
                    .child(basic_sider("25%"))
                    .child(basic_content()),
            )
            .child(basic_footer()),
    );

    let third = basic_preview_shell(
        Layout::new()
            .w_full()
            .h_full()
            .child(basic_header())
            .child(
                Layout::new()
                    .has_sider(true)
                    .child(basic_content())
                    .child(basic_sider("25%")),
            )
            .child(basic_footer()),
    );

    let fourth = basic_preview_shell(
        Layout::new()
            .w_full()
            .h_full()
            .has_sider(true)
            .child(basic_sider("25%"))
            .child(
                Layout::new()
                    .child(basic_header())
                    .child(basic_content())
                    .child(basic_footer()),
            ),
    );

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(first)
        .child(second)
        .child(third)
        .child(fourth)
}

fn top_layout(token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    Layout::new()
        .w_full()
        .rounded(px(8.))
        .overflow_hidden()
        .border_1()
        .border_color(t.map.color_border.to_hsla())
        .child(
            Layout::header()
                .flex()
                .items_center()
                .gap(px(24.))
                .px(px(24.))
                .text_color(WHITE.to_hsla())
                .child(header_logo(&t, false))
                .child(horizontal_nav(&["nav 1", "nav 2", "nav 3"], 1, &t)),
        )
        .child(
            Layout::content()
                .px(px(32.))
                .pt(px(16.))
                .pb(px(24.))
                .child(breadcrumb(&["Home", "List", "App"], &t))
                .child(div().mt(px(12.)).child(content_panel("Content", 180., &t))),
        )
        .child(
            Layout::footer()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(t.map.font_size as f32))
                .child(footer_text(&t)),
        )
}

fn top_side_layout(token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let items = [
        ("subnav 1", NavIcon::User),
        ("subnav 2", NavIcon::Laptop),
        ("subnav 3", NavIcon::Notification),
    ];
    Layout::new()
        .w_full()
        .rounded(px(8.))
        .overflow_hidden()
        .border_1()
        .border_color(t.map.color_border.to_hsla())
        .child(
            Layout::header()
                .flex()
                .items_center()
                .gap(px(24.))
                .px(px(24.))
                .text_color(WHITE.to_hsla())
                .child(header_logo(&t, false))
                .child(horizontal_nav(&["nav 1", "nav 2", "nav 3"], 1, &t)),
        )
        .child(
            Layout::content()
                .px(px(32.))
                .pt(px(16.))
                .pb(px(8.))
                .child(breadcrumb(&["Home", "List", "App"], &t))
                .child(
                    Layout::new()
                        .has_sider(true)
                        .mt(px(12.))
                        .py(px(16.))
                        .bg(t.map.color_bg_container.to_hsla())
                        .rounded(px(t.map.border_radius_lg as f32))
                        .overflow_hidden()
                        .child(
                            Layout::sider()
                                .width(200.)
                                .light()
                                .child(side_menu(&items, 0, false, SiderTheme::Light, &t)),
                        )
                        .child(
                            Layout::content()
                                .px(px(24.))
                                .min_h(px(230.))
                                .text_size(px(t.map.font_size as f32))
                                .child("Content"),
                        ),
                ),
        )
        .child(
            Layout::footer()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(t.map.font_size as f32))
                .child(footer_text(&t)),
        )
}

fn top_side_2_layout(token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let items = [
        ("subnav 1", NavIcon::User),
        ("subnav 2", NavIcon::Laptop),
        ("subnav 3", NavIcon::Notification),
    ];
    Layout::new()
        .w_full()
        .rounded(px(8.))
        .overflow_hidden()
        .border_1()
        .border_color(t.map.color_border.to_hsla())
        .child(
            Layout::header()
                .flex()
                .items_center()
                .gap(px(24.))
                .px(px(24.))
                .text_color(WHITE.to_hsla())
                .child(header_logo(&t, false))
                .child(horizontal_nav(&["nav 1", "nav 2", "nav 3"], 1, &t)),
        )
        .child(
            Layout::new()
                .has_sider(true)
                .child(
                    Layout::sider()
                        .width(200.)
                        .light()
                        .child(side_menu(&items, 0, false, SiderTheme::Light, &t)),
                )
                .child(
                    Layout::new()
                        .px(px(24.))
                        .pb(px(24.))
                        .child(div().mt(px(16.)).mb(px(12.)).child(breadcrumb(
                            &["Home", "List", "App"],
                            &t,
                        )))
                        .child(content_panel("Content", 230., &t)),
                ),
        )
}

fn sider_layout(state: &PageState, cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let collapsed = state.side_collapsed;
    let items = [
        ("Option 1", NavIcon::PieChart),
        ("Option 2", NavIcon::Desktop),
        ("User", NavIcon::User),
        ("Team", NavIcon::Team),
        ("Files", NavIcon::File),
    ];
    let on_collapse = cx.listener(
        |view: &mut DemoView,
         event: &SiderCollapseEvent,
         _: &mut Window,
         cx: &mut Context<DemoView>| {
            view.layout_state.side_collapsed = event.collapsed;
            view.layout_state.last_collapse = Some(*event);
            cx.notify();
        },
    );

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            Layout::new()
                .w_full()
                .has_sider(true)
                .rounded(px(8.))
                .overflow_hidden()
                .border_1()
                .border_color(t.map.color_border.to_hsla())
                .child(
                    Layout::sider()
                        .width(200.)
                        .collapsible()
                        .collapsed(collapsed)
                        .on_collapse(on_collapse)
                        .child(logo(collapsed, &t))
                        .child(side_menu(
                            &items,
                            0,
                            collapsed,
                            SiderTheme::Dark,
                            &t,
                        )),
                )
                .child(
                    Layout::new()
                        .child(
                            Layout::header()
                                .px(px(0.))
                                .bg(t.map.color_bg_container.to_hsla()),
                        )
                        .child(
                            Layout::content()
                                .mx(px(16.))
                                .child(
                                    div()
                                        .mt(px(16.))
                                        .mb(px(12.))
                                        .child(breadcrumb(&["User", "Bill"], &t)),
                                )
                                .child(content_panel("Bill is a cat.", 190., &t)),
                        )
                        .child(
                            Layout::footer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(t.map.font_size as f32))
                                .child(footer_text(&t)),
                        ),
                ),
        )
        .child(status_caption(
            format!(
                "当前 collapsed = {} · {}",
                collapsed,
                event_text(state.last_collapse)
            ),
            &t,
        ))
}

fn custom_trigger_layout(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    let collapsed = state.custom_collapsed;
    let items = [
        ("nav 1", NavIcon::User),
        ("nav 2", NavIcon::VideoCamera),
        ("nav 3", NavIcon::Upload),
    ];
    let on_collapse = cx.listener(
        |view: &mut DemoView,
         event: &SiderCollapseEvent,
         _: &mut Window,
         cx: &mut Context<DemoView>| {
            view.layout_state.custom_collapsed = event.collapsed;
            view.layout_state.last_collapse = Some(*event);
            cx.notify();
        },
    );
    let on_toggle = cx.listener(
        |view: &mut DemoView, _: &ClickEvent, _: &mut Window, cx: &mut Context<DemoView>| {
            view.layout_state.custom_collapsed = !view.layout_state.custom_collapsed;
            view.layout_state.last_collapse = Some(SiderCollapseEvent {
                collapsed: view.layout_state.custom_collapsed,
                collapse_type: CollapseType::ClickTrigger,
            });
            cx.notify();
        },
    );

    let toggle_icon = if collapsed {
        MenuUnfoldOutlined::new().size(px(18.)).into_any_element()
    } else {
        MenuFoldOutlined::new().size(px(18.)).into_any_element()
    };

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            Layout::new()
                .w_full()
                .has_sider(true)
                .rounded(px(8.))
                .overflow_hidden()
                .border_1()
                .border_color(t.map.color_border.to_hsla())
                .child(
                    Layout::sider()
                        .width(200.)
                        .collapsible()
                        .hide_trigger()
                        .collapsed(collapsed)
                        .on_collapse(on_collapse)
                        .child(logo(collapsed, &t))
                        .child(side_menu(
                            &items,
                            0,
                            collapsed,
                            SiderTheme::Dark,
                            &t,
                        )),
                )
                .child(
                    Layout::new()
                        .child(
                            Layout::header()
                                .px(px(0.))
                                .bg(t.map.color_bg_container.to_hsla())
                                .child(
                                    div()
                                        .id("layout-custom-trigger")
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .w(px(64.))
                                        .h(px(64.))
                                        .cursor_pointer()
                                        .text_color(t.map.color_text.to_hsla())
                                        .child(toggle_icon)
                                        .on_click(on_toggle),
                                ),
                        )
                        .child(
                            Layout::content()
                                .m(px(16.))
                                .p(px(24.))
                                .min_h(px(180.))
                                .bg(t.map.color_bg_container.to_hsla())
                                .text_color(t.map.color_text.to_hsla())
                                .text_size(px(t.map.font_size as f32))
                                .rounded(px(t.map.border_radius_lg as f32))
                                .child("Content"),
                        ),
                ),
        )
        .child(status_caption(
            format!(
                "trigger = null（隐藏默认触发器），由 Header 按钮控制 collapsed = {}",
                collapsed
            ),
            &t,
        ))
}

fn overlay_layout(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    let collapsed = state.overlay_collapsed;
    let items = [
        ("nav 1", NavIcon::PieChart),
        ("nav 2", NavIcon::Desktop),
        ("nav 3", NavIcon::Team),
        ("nav 4", NavIcon::File),
    ];
    let on_collapse = cx.listener(
        |view: &mut DemoView,
         event: &SiderCollapseEvent,
         _: &mut Window,
         cx: &mut Context<DemoView>| {
            view.layout_state.overlay_collapsed = event.collapsed;
            view.layout_state.last_collapse = Some(*event);
            cx.notify();
        },
    );
    let trigger_icon = if collapsed {
        MenuUnfoldOutlined::new().size(px(18.)).into_any_element()
    } else {
        MenuFoldOutlined::new().size(px(18.)).into_any_element()
    };

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            Layout::new()
                .relative()
                .w_full()
                .h(px(300.))
                .has_sider(true)
                .rounded(px(8.))
                .overflow_hidden()
                .border_1()
                .border_color(t.map.color_border.to_hsla())
                .child(
                    Layout::new()
                        .child(
                            Layout::header()
                                .px(px(0.))
                                .bg(t.map.color_bg_container.to_hsla()),
                        )
                        .child(
                            Layout::content()
                                .mx(px(16.))
                                .mt(px(16.))
                                .child(content_panel(
                                    "Content keeps its full width when the sider overlays it.",
                                    190.,
                                    &t,
                                )),
                        )
                        .child(
                            Layout::footer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(t.map.font_size as f32))
                                .child(footer_text(&t)),
                        ),
                )
                .child(
                    Layout::sider()
                        .width(200.)
                        .collapsible()
                        .collapsed_width(0.)
                        .collapsed(collapsed)
                        .trigger(trigger_icon)
                        .on_collapse(on_collapse)
                        .absolute()
                        .top(px(0.))
                        .bottom(px(0.))
                        .left(px(0.))
                        .child(logo(collapsed, &t))
                        .child(side_menu(
                            &items,
                            0,
                            collapsed,
                            SiderTheme::Dark,
                            &t,
                        )),
                ),
        )
        .child(status_caption(
            format!(
                "collapsedWidth = 0 · collapsed = {} · {}",
                collapsed,
                event_text(state.last_collapse)
            ),
            &t,
        ))
}

fn responsive_layout(
    state: &PageState,
    viewport_width: f32,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    let collapsed = state.responsive_collapsed;
    let broken = state.responsive_broken;
    let items = [
        ("nav 1", NavIcon::User),
        ("nav 2", NavIcon::VideoCamera),
        ("nav 3", NavIcon::Upload),
        ("nav 4", NavIcon::User),
    ];
    let on_collapse = cx.listener(
        |view: &mut DemoView,
         event: &SiderCollapseEvent,
         _: &mut Window,
         cx: &mut Context<DemoView>| {
            view.layout_state.responsive_collapsed = event.collapsed;
            view.layout_state.last_collapse = Some(*event);
            cx.notify();
        },
    );
    let on_breakpoint_listener = cx.listener(
        |view: &mut DemoView,
         broken: &bool,
         _: &mut Window,
         cx: &mut Context<DemoView>| {
            view.layout_state.responsive_broken = *broken;
            cx.notify();
        },
    );
    let on_breakpoint = move |broken: bool, window: &mut Window, cx: &mut App| {
        on_breakpoint_listener(&broken, window, cx);
    };

    let breakpoint = Breakpoint::Lg;
    let info = format!(
        "当前视口 {:.0}px · breakpoint = \"lg\"（≤ {:.0}px）· below = {} · collapsed = {} · {}",
        viewport_width,
        LayoutSider::breakpoint_max_width(breakpoint),
        broken,
        collapsed,
        event_text(state.last_collapse)
    );

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(status_caption(info, &t))
        .child(
            Layout::new()
                .w_full()
                .has_sider(true)
                .rounded(px(8.))
                .overflow_hidden()
                .border_1()
                .border_color(t.map.color_border.to_hsla())
                .child(
                    Layout::sider()
                        .width(200.)
                        .collapsible()
                        .collapsed_width(0.)
                        .breakpoint(breakpoint)
                        .collapsed(collapsed)
                        .on_collapse(on_collapse)
                        .on_breakpoint(on_breakpoint)
                        .child(logo(collapsed, &t))
                        .child(side_menu(
                            &items,
                            3,
                            collapsed,
                            SiderTheme::Dark,
                            &t,
                        )),
                )
                .child(
                    Layout::new()
                        .child(
                            Layout::header()
                                .px(px(0.))
                                .bg(t.map.color_bg_container.to_hsla()),
                        )
                        .child(
                            Layout::content()
                                .m(px(16.))
                                .child(content_panel("content", 180., &t)),
                        )
                        .child(
                            Layout::footer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(t.map.font_size as f32))
                                .child(footer_text(&t)),
                        ),
                ),
        )
}

fn component_token_layout(token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let base = LayoutToken::derive(&t);
    let purple = LayoutToken {
        body_bg: WHITE,
        header_bg: Rgba::parse("#1677ff").unwrap(),
        header_height: 64.,
        header_padding: Padding::xy(0., 24.),
        header_color: WHITE,
        sider_bg: Rgba::parse("#800080").unwrap(),
        ..base.clone()
    };
    let red_sider = LayoutToken {
        sider_bg: Rgba::parse("#ff0000").unwrap(),
        ..base.clone()
    };

    let menu_items = [
        ("subnav 1", NavIcon::User),
        ("subnav 2", NavIcon::Laptop),
        ("subnav 3", NavIcon::Notification),
    ];

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            Layout::new()
                .w_full()
                .component_token(purple.clone())
                .rounded(px(8.))
                .overflow_hidden()
                .border_1()
                .border_color(t.map.color_border.to_hsla())
                .child(
                    Layout::header()
                        .component_token(purple.clone())
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(header_logo(&t, false))
                        .child(
                            div()
                                .text_size(px(20.))
                                .font_weight(FontWeight(500.))
                                .child("Ant Design"),
                        ),
                )
                .child(
                    Layout::new()
                        .has_sider(true)
                        .child(
                            Layout::sider()
                                .component_token(red_sider)
                                .width(32.),
                        )
                        .child(
                            Layout::sider()
                                .component_token(purple.clone())
                                .width(160.)
                                .child(side_menu(
                                    &menu_items,
                                    0,
                                    false,
                                    SiderTheme::Dark,
                                    &t,
                                )),
                        )
                        .child(
                            Layout::new()
                                .flex_1()
                                .px(px(24.))
                                .pb(px(24.))
                                .bg(Rgba::from_bytes(0xf5, 0xf5, 0xf5, 0xff).to_hsla())
                                .child(div().mt(px(16.)).mb(px(12.)).child(breadcrumb(
                                    &["Home", "List", "App"],
                                    &t,
                                )))
                                .child(
                                    Layout::content()
                                        .component_token(purple.clone())
                                        .p(px(24.))
                                        .min_h(px(190.))
                                        .bg(Rgba::from_bytes(0xf5, 0xf5, 0xf5, 0xff).to_hsla())
                                        .rounded(px(t.map.border_radius_lg as f32))
                                        .child("Content"),
                                ),
                        ),
                ),
        )
        .child(status_caption(
            "Layout Token: bodyBg = #fff · headerBg = #1677ff · headerPadding = 0 24px · siderBg = #800080 / #ff0000"
                .to_string(),
            &t,
        ))
}

pub fn page(
    token: &Arc<GlobalToken>,
    state: &PageState,
    viewport_width: f32,
    cx: &mut Context<DemoView>,
) -> impl IntoElement {
    let t = token.clone();

    rsx! {
        <div class="flex flex-col gap-[24px] p-[32px] w-full">
            <div class="flex flex-col gap-[8px]">
                <div class="text-[28px] font-bold">{"Layout 布局"}</div>
                <div class="text-[14px]">
                    {"协助进行页面级整体布局：Layout 容器、Header / Sider / Content / Footer 区域划分，支持 hasSider、可折叠侧边栏、响应式断点、自定义触发器与组件 Token。"}
                </div>
            </div>

            {demo_section(
                "基础结构",
                "典型的页面布局结构：上-中-下、上-中（侧边 + 内容）-下、上-中（内容 + 侧边）-下、左-右（侧边 + 上中下）。",
                basic_structure(),
                token,
            ).into_any_element()}

            {demo_section(
                "顶部布局",
                "最常见的页面布局：顶部导航 Header + 内容区 + 页脚 Footer。",
                top_layout(&t),
                token,
            ).into_any_element()}

            {demo_section(
                "顶部-侧边布局",
                "顶部导航 + 左侧 Sider + 内容区；Sider 使用 light 主题与外部白色容器融合。",
                top_side_layout(&t),
                token,
            ).into_any_element()}

            {demo_section(
                "顶部-侧边布局-2",
                "顶部导航、左侧 Sider 与右侧内容区使用各自的背景色，形成分区层次。",
                top_side_2_layout(&t),
                token,
            ).into_any_element()}

            {demo_section(
                "侧边栏",
                "通过 collapsible + collapsed 受控折叠，onCollapse(collapsed, type) 返回 clickTrigger / responsive。",
                sider_layout(state, cx, &t),
                token,
            ).into_any_element()}

            {demo_section(
                "自定义触发器",
                "设置 trigger = null 隐藏默认底部触发器，通过 Header 中的自定义图标按钮控制折叠。",
                custom_trigger_layout(state, cx, &t),
                token,
            ).into_any_element()}

            {demo_section(
                "折叠覆盖内容区",
                "设置 collapsedWidth = 0，并绝对定位 Sider：展开时覆盖内容区，收起后在侧边显示零宽特殊触发器。",
                overlay_layout(state, cx, &t),
                token,
            ).into_any_element()}

            {demo_section(
                "响应式布局",
                "通过 breakpoint 设置响应式断点（此处为 lg = 992px）；缩小窗口使其低于断点时自动收起并触发 onCollapse(collapsed, \"responsive\")。",
                responsive_layout(state, viewport_width, cx, &t),
                token,
            ).into_any_element()}

            {demo_section(
                "组件 Token",
                "通过 LayoutToken / component_token 覆盖 bodyBg、headerBg、headerHeight、headerPadding、headerColor、siderBg 等组件 Token。",
                component_token_layout(&t),
                token,
            ).into_any_element()}

            {caption("提示：Menu / Breadcrumb 组件尚未复刻，本页菜单与面包屑使用轻量占位元素模拟 antd 视觉结构。", &t).into_any_element()}
        </div>
    }
}
