//! Breadcrumb 面包屑页：对齐 antd 官方示例
//! （基础用法 / 图标 / 分隔符 / 分隔符组件 / 路径参数 / 下拉菜单 / 组件 Token）。

use std::sync::Arc;

use antd::icons::{AppstoreOutlined, DashboardOutlined, DownOutlined, HomeOutlined, UserOutlined};
use antd::theme::{BreadcrumbToken, GlobalToken, Rgba};
use antd::{Breadcrumb, BreadcrumbItem, BreadcrumbMenuItem};
use gpui::prelude::*;
use gpui::{
    div, px, ClickEvent, Context, FontWeight, IntoElement, SharedString, Window,
};
use gpui_rsx::rsx;

use crate::{card, section_title, DemoView};

/// Breadcrumb 页交互状态（记录点击与菜单回调）。
#[derive(Clone)]
pub struct PageState {
    pub last_click: SharedString,
    pub last_menu_click: SharedString,
}

impl Default for PageState {
    fn default() -> Self {
        Self {
            last_click: SharedString::from("（尚未触发）"),
            last_menu_click: SharedString::from("（尚未触发）"),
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

fn status_caption(text: impl Into<SharedString>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    div()
        .px(px(10.))
        .py(px(6.))
        .rounded(px(t.map.border_radius_sm as f32))
        .bg(t.map.color_fill_secondary.to_hsla())
        .text_size(px(12.))
        .text_color(t.map.color_text.to_hsla())
        .child(text.into())
}

fn log_click(
    cx: &Context<DemoView>,
    label: &'static str,
) -> impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(move |view: &mut DemoView, _event: &ClickEvent, _window, cx| {
        view.breadcrumb_state.last_click = SharedString::from(format!("点击：{label}"));
        cx.notify();
    })
}

fn log_menu_click(
    cx: &Context<DemoView>,
    label: &'static str,
) -> impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(move |view: &mut DemoView, _event: &ClickEvent, _window, cx| {
        view.breadcrumb_state.last_menu_click = SharedString::from(format!("菜单项：{label}"));
        cx.notify();
    })
}

// ======================================================================
// 各示例预览
// ======================================================================

fn basic_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let items = vec![
        BreadcrumbItem::new("Home"),
        BreadcrumbItem::new("Application Center")
            .href("#/application-center")
            .on_click(log_click(cx, "Application Center")),
        BreadcrumbItem::new("Application List")
            .href("#/application-list")
            .on_click(log_click(cx, "Application List")),
        BreadcrumbItem::new("An Application"),
    ];

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Breadcrumb::new()
                .theme(token.clone())
                .instance_key("breadcrumb-basic")
                .items(items),
        )
        .child(status_caption(
            format!("onClick：{}", state.last_click),
            token,
        ))
}

fn icon_preview(cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let items = vec![
        BreadcrumbItem::new("Home")
            .href("")
            .icon(HomeOutlined)
            .on_click(log_click(cx, "Home")),
        BreadcrumbItem::new("Application List")
            .href("")
            .icon(UserOutlined)
            .on_click(log_click(cx, "Application List")),
        BreadcrumbItem::new("Dashboard")
            .href("")
            .icon(DashboardOutlined)
            .on_click(log_click(cx, "Dashboard")),
        BreadcrumbItem::new("Application"),
    ];

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Breadcrumb::new()
                .theme(token.clone())
                .instance_key("breadcrumb-icon")
                .items(items),
        )
        .child(caption(
            "标题可通过 icon(...) 添加图标（字号跟随 iconFontSize Token），也可通过 BreadcrumbItem::element(...) 传入任意自定义元素。",
            token,
        ))
}

fn separator_preview(cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let make_items = |cx: &mut Context<DemoView>| {
        vec![
            BreadcrumbItem::new("Home")
                .href("")
                .on_click(log_click(cx, "Home")),
            BreadcrumbItem::new("Application Center")
                .href("")
                .on_click(log_click(cx, "Application Center")),
            BreadcrumbItem::new("Application List")
                .href("")
                .on_click(log_click(cx, "Application List")),
            BreadcrumbItem::new("An Application"),
        ]
    };

    let primary = token.map.color_primary.to_hsla();
    let custom_items = vec![
        BreadcrumbItem::new("Home"),
        BreadcrumbItem::new("Application Center").href(""),
        BreadcrumbItem::new("Application List").href(""),
        BreadcrumbItem::new("An Application"),
    ];

    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .child(
            Breadcrumb::new()
                .separator(">")
                .theme(token.clone())
                .instance_key("breadcrumb-separator")
                .items(make_items(cx)),
        )
        .child(caption("通过 separator 设置全局分隔符文本。", token))
        .child(
            Breadcrumb::new()
                .separator_with(move || {
                    div()
                        .text_size(px(12.))
                        .text_color(primary)
                        .child("→")
                })
                .theme(token.clone())
                .instance_key("breadcrumb-separator-custom")
                .items(custom_items),
        )
        .child(caption(
            "通过 separator_with 使用任意元素工厂作为分隔符。",
            token,
        ))
}

fn separator_component_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let items = vec![
        BreadcrumbItem::new("Location"),
        BreadcrumbItem::separator_text(":"),
        BreadcrumbItem::new("Application Center")
            .href("")
            .on_click(log_click(cx, "Application Center")),
        BreadcrumbItem::separator(),
        BreadcrumbItem::new("Application List")
            .href("")
            .on_click(log_click(cx, "Application List")),
        BreadcrumbItem::separator(),
        BreadcrumbItem::new("An Application"),
    ];

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Breadcrumb::new()
                .separator("")
                .theme(token.clone())
                .instance_key("breadcrumb-separator-component")
                .items(items),
        )
        .child(caption(
            "items 支持 type = separator 的分隔符项：BreadcrumbItem::separator_text(\":\") 自定义内容，BreadcrumbItem::separator() 使用默认 \"/\"。",
            token,
        ))
        .child(status_caption(
            format!("onClick：{}", state.last_click),
            token,
        ))
}

fn params_preview(cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let param_items = vec![
        BreadcrumbItem::new("Users"),
        BreadcrumbItem::new(":id")
            .href("")
            .on_click(log_click(cx, "Users/:id")),
    ];

    let path_items = vec![
        BreadcrumbItem::new("Users")
            .path("users")
            .on_click(log_click(cx, "path: #/users")),
        BreadcrumbItem::new(":id")
            .path(":id")
            .on_click(log_click(cx, "path: #/users/1")),
    ];

    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .child(
            Breadcrumb::new()
                .theme(token.clone())
                .instance_key("breadcrumb-params")
                .items(param_items)
                .param("id", "1"),
        )
        .child(caption(
            "params 会将标题文本中的 :id 替换为参数值（显示为 Users / 1）。",
            token,
        ))
        .child(
            Breadcrumb::new()
                .theme(token.clone())
                .instance_key("breadcrumb-paths")
                .items(path_items)
                .params([("id", "1")]),
        )
        .child(caption(
            "path 会按前置路径拼接生成 href（#/users 与 #/users/1），并同样支持 :id 参数替换。",
            token,
        ))
}

fn overlay_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let menu_items = vec![
        BreadcrumbMenuItem::new("general", "General")
            .on_click(log_menu_click(cx, "General")),
        BreadcrumbMenuItem::new("layout", "Layout").on_click(log_menu_click(cx, "Layout")),
        BreadcrumbMenuItem::new("navigation", "Navigation")
            .on_click(log_menu_click(cx, "Navigation")),
    ];
    let items = vec![
        BreadcrumbItem::new("Home")
            .href("")
            .on_click(log_click(cx, "Home")),
        BreadcrumbItem::new("Application Center")
            .href("")
            .on_click(log_click(cx, "Application Center")),
        BreadcrumbItem::new("Application List").menu(menu_items),
        BreadcrumbItem::new("An Application"),
    ];

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Breadcrumb::new()
                .theme(token.clone())
                .dropdown_icon_with(|| DownOutlined)
                .instance_key("breadcrumb-overlay")
                .items(items),
        )
        .child(caption(
            "设置 menu 后标题右侧显示下拉箭头（默认 DownOutlined），点击条目打开下拉菜单；菜单项支持 disabled 与 onClick。",
            token,
        ))
        .child(status_caption(
            format!(
                "onClick：{} · {}",
                state.last_click, state.last_menu_click
            ),
            token,
        ))
}

fn token_preview(cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let custom_token = BreadcrumbToken {
        item_color: Rgba::parse("#b02121").unwrap(),
        last_item_color: Rgba::parse("#0f3a88").unwrap(),
        icon_font_size: 28.,
        link_color: Rgba::parse("#979a42").unwrap(),
        link_hover_color: Rgba::parse("#9450c0").unwrap(),
        separator_color: Rgba::parse("#b41b60").unwrap(),
        separator_margin: 22.,
    };

    let items = vec![
        BreadcrumbItem::new("Home")
            .href("")
            .icon(HomeOutlined)
            .on_click(log_click(cx, "Home")),
        BreadcrumbItem::new("Application Center")
            .href("")
            .icon(AppstoreOutlined)
            .on_click(log_click(cx, "Application Center")),
        BreadcrumbItem::new("General")
            .href("")
            .icon(UserOutlined)
            .on_click(log_click(cx, "General")),
        BreadcrumbItem::new("Application List").icon(UserOutlined),
    ];

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Breadcrumb::new()
                .separator(">")
                .theme(token.clone())
                .component_token(custom_token)
                .instance_key("breadcrumb-token")
                .items(items),
        )
        .child(caption(
            "通过 BreadcrumbToken 覆盖 itemColor、lastItemColor、iconFontSize、linkColor、linkHoverColor、separatorColor 与 separatorMargin。",
            token,
        ))
}

pub fn page(
    token: &Arc<GlobalToken>,
    state: &PageState,
    cx: &mut Context<DemoView>,
) -> impl IntoElement {
    rsx! {
        <div class="flex flex-col gap-[24px] p-[32px] w-full">
            <div class="flex flex-col gap-[8px]">
                <div class="text-[28px] font-bold">{"Breadcrumb 面包屑"}</div>
                <div class="text-[14px]">
                    {"显示当前页面在系统层级结构中的位置，并能向上返回；支持路径参数、自定义分隔符、图标、下拉菜单与组件 Token。"}
                </div>
            </div>

            {demo_section(
                "基础用法",
                "最基本的面包屑用法，最后一项为当前页面；可点击项通过 href / onClick 处理导航与回调。",
                basic_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "带图标",
                "在标题前添加图标（HomeOutlined / UserOutlined / DashboardOutlined），图标字号跟随 iconFontSize Token。",
                icon_preview(cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "分隔符",
                "通过 separator 自定义全局分隔符，或通过 separator_with 使用自定义元素作为分隔符。",
                separator_preview(cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "分隔符组件",
                "使用分隔符项（type = separator）在指定位置插入自定义分隔符，top-level separator 置空后仅显式分隔符项可见。",
                separator_component_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "带参数",
                "通过 params 在标题与 path 中替换 :param 参数，path 会拼接成 href（如 #/users/1）。",
                params_preview(cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "带下拉菜单",
                "条目设置 menu 后显示下拉箭头，点击打开菜单面板；菜单项支持点击回调与禁用状态。",
                overlay_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "组件 Token",
                "通过 BreadcrumbToken 覆盖条目颜色、链接颜色、图标字号、分隔符颜色与间距。",
                token_preview(cx, token),
                token,
            ).into_any_element()}
        </div>
    }
}
