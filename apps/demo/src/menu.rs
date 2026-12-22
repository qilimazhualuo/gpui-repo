//! Menu 导航菜单页：对齐 antd 官方示例
//! （顶部导航 / 内嵌菜单 / 折叠内嵌 / 垂直菜单 / 主题 / 子菜单与图标 /
//! 子菜单触发方式 / 受控展开与模式切换 / 分组与项状态 / 多选与 selectable /
//! 自定义展开图标与位置 / 组件 Token）。

use std::sync::Arc;

use antd::icons::{
    AppstoreOutlined, CalendarOutlined, HomeOutlined, MailOutlined, PlusSquareOutlined,
    SettingOutlined, TeamOutlined, UserOutlined,
};
use antd::theme::{GlobalToken, ThemeConfig};
use antd::{
    Button, Menu, MenuClickEvent, MenuExpandIconPosition, MenuItem, MenuMode,
    MenuOpenChangeEvent, MenuSelectEvent, MenuTitleClickEvent, MenuTriggerSubMenuAction,
};
use gpui::prelude::*;
use gpui::{div, px, ClickEvent, Context, FontWeight, IntoElement, SharedString, Window};
use gpui_rsx::rsx;

use crate::{card, section_title, DemoView};

/// Menu 页交互状态（回调记录、受控展开、模式与折叠状态）。
#[derive(Clone)]
pub struct PageState {
    pub last_click: SharedString,
    pub last_select: SharedString,
    pub last_deselect: SharedString,
    pub last_open: SharedString,
    pub last_title_click: SharedString,
    pub controlled_open: Vec<SharedString>,
    pub mode: MenuMode,
    pub collapsed: bool,
    pub selectable: bool,
}

impl Default for PageState {
    fn default() -> Self {
        Self {
            last_click: SharedString::from("（尚未点击菜单项）"),
            last_select: SharedString::from("（尚未选中）"),
            last_deselect: SharedString::from("（尚未取消选中）"),
            last_open: SharedString::from("（尚未触发 onOpenChange）"),
            last_title_click: SharedString::from("（尚未点击子菜单标题）"),
            controlled_open: vec![SharedString::from("sub1")],
            mode: MenuMode::Inline,
            collapsed: false,
            selectable: true,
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

fn format_keys(keys: &[SharedString]) -> String {
    if keys.is_empty() {
        "[]".to_string()
    } else {
        format!(
            "[{}]",
            keys.iter()
                .map(|key| key.as_ref())
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

fn on_click_log(
    cx: &mut Context<DemoView>,
) -> impl Fn(&MenuClickEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(|view: &mut DemoView, event: &MenuClickEvent, _window, cx| {
        view.menu_state.last_click = SharedString::from(format!(
            "onClick：key = {} · keyPath = {}",
            event.key,
            format_keys(&event.key_path)
        ));
        cx.notify();
    })
}

fn on_item_click_log(
    cx: &mut Context<DemoView>,
    label: &'static str,
) -> impl Fn(&MenuClickEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(move |view: &mut DemoView, event: &MenuClickEvent, _window, cx| {
        view.menu_state.last_click = SharedString::from(format!(
            "item onClick（{label}）：key = {} · keyPath = {}",
            event.key,
            format_keys(&event.key_path)
        ));
        cx.notify();
    })
}

fn on_select_log(
    cx: &mut Context<DemoView>,
) -> impl Fn(&MenuSelectEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(|view: &mut DemoView, event: &MenuSelectEvent, _window, cx| {
        view.menu_state.last_select = SharedString::from(format!(
            "onSelect：key = {} · selectedKeys = {}",
            event.key,
            format_keys(&event.selected_keys)
        ));
        cx.notify();
    })
}

fn on_deselect_log(
    cx: &mut Context<DemoView>,
) -> impl Fn(&MenuSelectEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(|view: &mut DemoView, event: &MenuSelectEvent, _window, cx| {
        view.menu_state.last_deselect = SharedString::from(format!(
            "onDeselect：key = {} · selectedKeys = {}",
            event.key,
            format_keys(&event.selected_keys)
        ));
        cx.notify();
    })
}

fn on_open_log(
    cx: &mut Context<DemoView>,
) -> impl Fn(&MenuOpenChangeEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(|view: &mut DemoView, event: &MenuOpenChangeEvent, _window, cx| {
        view.menu_state.last_open = SharedString::from(format!(
            "onOpenChange：openKeys = {}",
            format_keys(&event.open_keys)
        ));
        cx.notify();
    })
}

fn on_title_click_log(
    cx: &mut Context<DemoView>,
) -> impl Fn(&MenuTitleClickEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(|view: &mut DemoView, event: &MenuTitleClickEvent, _window, cx| {
        view.menu_state.last_title_click = SharedString::from(format!(
            "onTitleClick：key = {} · keyPath = {}",
            event.key,
            format_keys(&event.key_path)
        ));
        cx.notify();
    })
}

// ======================================================================
// 各示例预览
// ======================================================================

fn horizontal_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let items = vec![
        MenuItem::new("mail", "Mail").icon(MailOutlined),
        MenuItem::new("app", "App").icon(AppstoreOutlined),
        MenuItem::submenu(
            "settings",
            "Settings",
            [
                MenuItem::new("settings-1", "Option 1"),
                MenuItem::new("settings-2", "Option 2"),
            ],
        )
        .icon(SettingOutlined),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            Menu::new()
                .theme(token.clone())
                .instance_key("menu-horizontal")
                .horizontal()
                .items(items)
                .default_selected_keys(["mail"])
                .on_click(on_click_log(cx))
                .on_select(on_select_log(cx)),
        )
        .child(caption(
            "顶部导航（mode = horizontal）：子菜单向下弹出，选中项底部显示活动指示条，支持图标与 onSelect / onClick。",
            token,
        ))
        .child(status_caption(
            format!("{} · {}", state.last_click, state.last_select),
            token,
        ))
}

fn inline_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let items = vec![
        MenuItem::new("1", "Option 1").icon(MailOutlined),
        MenuItem::submenu(
            "sub1",
            "Navigation One",
            [
                MenuItem::new("2", "Option 2"),
                MenuItem::new("3", "Option 3"),
                MenuItem::submenu(
                    "sub1-1",
                    "Submenu",
                    [
                        MenuItem::new("4", "Option 4"),
                        MenuItem::new("5", "Option 5"),
                    ],
                ),
            ],
        )
        .icon(AppstoreOutlined),
        MenuItem::submenu(
            "sub2",
            "Navigation Two",
            [
                MenuItem::new("6", "Option 6"),
                MenuItem::new("7", "Option 7"),
            ],
        )
        .icon(SettingOutlined),
        MenuItem::new("8", "Option 8").icon(UserOutlined),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div().w(px(256.)).child(
                Menu::new()
                    .theme(token.clone())
                    .instance_key("menu-inline")
                    .inline()
                    .items(items)
                    .default_selected_keys(["2"])
                    .default_open_keys(["sub1"])
                    .on_click(on_click_log(cx))
                    .on_select(on_select_log(cx))
                    .on_open_change(on_open_log(cx)),
            ),
        )
        .child(caption(
            "内嵌菜单（mode = inline）：子菜单在列表内展开，嵌套子项按 inlineIndent 逐级缩进，点击标题切换展开。",
            token,
        ))
        .child(status_caption(
            format!("{} · {}", state.last_click, state.last_open),
            token,
        ))
}

fn collapsed_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let toggle = cx.listener(|view: &mut DemoView, _: &ClickEvent, _window, cx| {
        view.menu_state.collapsed = !view.menu_state.collapsed;
        cx.notify();
    });
    let collapsed = state.collapsed;
    let items = vec![
        MenuItem::new("1", "Option 1").icon(MailOutlined),
        MenuItem::submenu(
            "sub1",
            "Navigation One",
            [
                MenuItem::new("2", "Option 2"),
                MenuItem::new("3", "Option 3"),
                MenuItem::submenu(
                    "sub1-1",
                    "Submenu",
                    [MenuItem::new("4", "Option 4")],
                ),
            ],
        )
        .icon(AppstoreOutlined),
        MenuItem::new("5", "Option 5").icon(SettingOutlined),
    ];
    let width = if collapsed { 80. } else { 256. };
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(16.))
                .child(div().w(px(width)).child(
                    Menu::new()
                        .theme(token.clone())
                        .instance_key("menu-collapsed")
                        .inline()
                        .inline_collapsed(collapsed)
                        .items(items)
                        .default_selected_keys(["2"])
                        .on_click(on_click_log(cx))
                        .on_select(on_select_log(cx)),
                ))
                .child(
                    Button::new(if collapsed { "展开菜单" } else { "折叠菜单" })
                        .small()
                        .on_click(toggle),
                ),
        )
        .child(caption(
            "inlineCollapsed(true) 时菜单收窄为图标栏（默认 80px），子菜单改为悬浮弹出面板；点击按钮切换折叠态。",
            token,
        ))
        .child(status_caption(
            format!("collapsed = {} · {}", collapsed, state.last_click),
            token,
        ))
}

fn vertical_preview(cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let items = vec![
        MenuItem::new("1", "Option 1"),
        MenuItem::submenu(
            "sub1",
            "Navigation One",
            [
                MenuItem::new("2", "Option 2"),
                MenuItem::new("3", "Option 3"),
            ],
        ),
        MenuItem::submenu(
            "sub2",
            "Navigation Two",
            [
                MenuItem::new("4", "Option 4"),
                MenuItem::new("5", "Option 5"),
            ],
        ),
        MenuItem::new("6", "Option 6").disabled(true),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div().w(px(256.)).child(
                Menu::new()
                    .theme(token.clone())
                    .instance_key("menu-vertical")
                    .vertical()
                    .items(items)
                    .default_selected_keys(["1"])
                    .on_click(on_click_log(cx))
                    .on_select(on_select_log(cx)),
            ),
        )
        .child(caption(
            "垂直菜单（mode = vertical，默认模式）：子菜单在右侧弹出，禁用项不可点击。",
            token,
        ))
}

fn theme_preview(cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let make_items = || {
        vec![
            MenuItem::submenu(
                "sub1",
                "Navigation One",
                [
                    MenuItem::new("1", "Option 1"),
                    MenuItem::new("2", "Option 2"),
                ],
            )
            .icon(MailOutlined),
            MenuItem::submenu(
                "sub2",
                "Navigation Two",
                [
                    MenuItem::new("3", "Option 3"),
                    MenuItem::new("4", "Option 4").disabled(true),
                ],
            )
            .icon(AppstoreOutlined),
            MenuItem::new("5", "Option 5").icon(SettingOutlined),
        ]
    };
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(16.))
                .child(div().w(px(256.)).child(
                    Menu::new()
                        .theme(token.clone())
                        .instance_key("menu-theme-light")
                        .inline()
                        .light_theme()
                        .items(make_items())
                        .default_open_keys(["sub1"])
                        .default_selected_keys(["1"])
                        .on_click(on_click_log(cx))
                        .on_select(on_select_log(cx)),
                ))
                .child(div().w(px(256.)).child(
                    Menu::new()
                        .theme(token.clone())
                        .instance_key("menu-theme-dark")
                        .inline()
                        .dark_theme()
                        .items(make_items())
                        .default_open_keys(["sub1"])
                        .default_selected_keys(["1"]),
                )),
        )
        .child(caption(
            "theme = light / dark：暗色主题从 dark* 系列 Token 取背景、文字、选中与弹出面板颜色。",
            token,
        ))
}

fn submenu_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let items = vec![
        MenuItem::submenu(
            "sub1",
            "Navigation One",
            [
                MenuItem::new("1", "Option 1"),
                MenuItem::new("2", "Option 2")
                    .on_click(on_item_click_log(cx, "Option 2")),
                MenuItem::submenu(
                    "sub1-1",
                    "Submenu",
                    [
                        MenuItem::new("3", "Option 3"),
                        MenuItem::new("4", "Option 4"),
                    ],
                )
                .icon(TeamOutlined),
            ],
        )
        .icon(MailOutlined)
        .on_title_click(on_title_click_log(cx)),
        MenuItem::submenu(
            "sub2",
            "Navigation Two",
            [
                MenuItem::new("5", "Option 5"),
                MenuItem::new("6", "Option 6"),
            ],
        )
        .icon(AppstoreOutlined),
        MenuItem::new("7", "Custom label")
            .icon(CalendarOutlined)
            .label_element(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child("Custom label")
                    .child(
                        div()
                            .px(px(6.))
                            .rounded(px(4.))
                            .bg(token.map.color_primary_bg.to_hsla())
                            .text_size(px(11.))
                            .text_color(token.map.color_primary.to_hsla())
                            .child("Tag"),
                    ),
            ),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div().w(px(256.)).child(
                Menu::new()
                    .theme(token.clone())
                    .instance_key("menu-submenu")
                    .vertical()
                    .items(items)
                    .default_selected_keys(["2"])
                    .on_click(on_click_log(cx))
                    .on_select(on_select_log(cx)),
            ),
        )
        .child(caption(
            "子菜单支持图标与多级嵌套（右侧继续弹出），可设置 onTitleClick；菜单项支持自定义元素标签与单项 on_click。",
            token,
        ))
        .child(status_caption(
            format!("{} · {}", state.last_click, state.last_title_click),
            token,
        ))
}

fn trigger_preview(cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let make_items = || {
        vec![
            MenuItem::new("1", "Option 1"),
            MenuItem::submenu(
                "sub1",
                "Hover / Click Submenu",
                [
                    MenuItem::new("2", "Option 2"),
                    MenuItem::submenu(
                        "sub1-1",
                        "Nested Submenu",
                        [
                            MenuItem::new("3", "Option 3"),
                            MenuItem::new("4", "Option 4"),
                        ],
                    ),
                ],
            ),
            MenuItem::new("5", "Option 5"),
        ]
    };
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(16.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(caption("triggerSubMenuAction = hover（默认，带延迟）", token))
                        .child(
                            div().w(px(240.)).child(
                                Menu::new()
                                    .theme(token.clone())
                                    .instance_key("menu-trigger-hover")
                                    .vertical()
                                    .items(make_items())
                                    .trigger_sub_menu_action(MenuTriggerSubMenuAction::Hover)
                                    .sub_menu_open_delay(0.05)
                                    .sub_menu_close_delay(0.1)
                                    .on_click(on_click_log(cx))
                                    .on_select(on_select_log(cx)),
                            ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(caption("triggerSubMenuAction = click", token))
                        .child(
                            div().w(px(240.)).child(
                                Menu::new()
                                    .theme(token.clone())
                                    .instance_key("menu-trigger-click")
                                    .vertical()
                                    .items(make_items())
                                    .trigger_sub_menu_action(MenuTriggerSubMenuAction::Click)
                                    .force_sub_menu_render(true)
                                    .popup_offset((4., 2.))
                                    .on_click(on_click_log(cx))
                                    .on_select(on_select_log(cx)),
                            ),
                        ),
                ),
        )
        .child(caption(
            "vertical / horizontal 子菜单通过 Popover 弹出；支持 hover（可配 subMenuOpenDelay / subMenuCloseDelay 防抖）与 click 触发以及 popupOffset 偏移。",
            token,
        ))
}

fn controlled_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let set_inline = cx.listener(|view: &mut DemoView, _: &ClickEvent, _window, cx| {
        view.menu_state.mode = MenuMode::Inline;
        cx.notify();
    });
    let set_vertical = cx.listener(|view: &mut DemoView, _: &ClickEvent, _window, cx| {
        view.menu_state.mode = MenuMode::Vertical;
        cx.notify();
    });
    let open_sub = cx.listener(|view: &mut DemoView, _: &ClickEvent, _window, cx| {
        view.menu_state.controlled_open = vec![SharedString::from("sub1")];
        view.menu_state.last_open = SharedString::from("外部设置 openKeys = [sub1]");
        cx.notify();
    });
    let close_all = cx.listener(|view: &mut DemoView, _: &ClickEvent, _window, cx| {
        view.menu_state.controlled_open.clear();
        view.menu_state.last_open = SharedString::from("外部设置 openKeys = []");
        cx.notify();
    });
    let on_open = cx.listener(|view: &mut DemoView, event: &MenuOpenChangeEvent, _window, cx| {
        view.menu_state.controlled_open = event.open_keys.clone();
        view.menu_state.last_open = SharedString::from(format!(
            "onOpenChange：openKeys = {}",
            format_keys(&event.open_keys)
        ));
        cx.notify();
    });

    let items = vec![
        MenuItem::new("1", "Option 1"),
        MenuItem::submenu(
            "sub1",
            "Navigation One",
            [
                MenuItem::new("2", "Option 2"),
                MenuItem::new("3", "Option 3"),
            ],
        ),
        MenuItem::submenu(
            "sub2",
            "Navigation Two",
            [
                MenuItem::new("4", "Option 4"),
                MenuItem::new("5", "Option 5"),
            ],
        ),
    ];

    let inline_btn = Button::new("Inline");
    let inline_btn = if state.mode == MenuMode::Inline {
        inline_btn.primary()
    } else {
        inline_btn
    };
    let vertical_btn = Button::new("Vertical");
    let vertical_btn = if state.mode == MenuMode::Vertical {
        vertical_btn.primary()
    } else {
        vertical_btn
    };

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.))
                .child(inline_btn.small().on_click(set_inline))
                .child(vertical_btn.small().on_click(set_vertical))
                .child(Button::new("展开 sub1").small().on_click(open_sub))
                .child(Button::new("全部收起").small().on_click(close_all)),
        )
        .child(
            div().w(px(256.)).child(
                Menu::new()
                    .theme(token.clone())
                    .instance_key("menu-controlled")
                    .mode(state.mode)
                    .inline_indent(20.)
                    .items(items)
                    .open_keys(state.controlled_open.clone())
                    .on_open_change(on_open)
                    .on_click(on_click_log(cx))
                    .on_select(on_select_log(cx)),
            ),
        )
        .child(caption(
            "受控 openKeys：外部按钮与 onOpenChange 双向同步；按钮可在 Inline / Vertical 模式间切换，并演示 inlineIndent 缩进。",
            token,
        ))
        .child(status_caption(
            format!(
                "mode = {} · openKeys = {} · {}",
                state.mode.as_str(),
                format_keys(&state.controlled_open),
                state.last_open
            ),
            token,
        ))
}

fn group_preview(cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let items = vec![
        MenuItem::group("Navigation One").children([
            MenuItem::new("g1", "Option 1").icon(HomeOutlined),
            MenuItem::new("g2", "Option 2").icon(UserOutlined).extra("New"),
        ]),
        MenuItem::divider(),
        MenuItem::group("Navigation Two").children([
            MenuItem::new("g3", "Danger item").icon(SettingOutlined).danger(true),
            MenuItem::new("g4", "Disabled item").icon(SettingOutlined).disabled(true),
            MenuItem::new("g5", "Disabled + selected")
                .icon(SettingOutlined)
                .disabled(true),
        ]),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div().w(px(256.)).child(
                Menu::new()
                    .theme(token.clone())
                    .instance_key("menu-group")
                    .vertical()
                    .items(items)
                    .default_selected_keys(["g1", "g5"])
                    .on_click(on_click_log(cx))
                    .on_select(on_select_log(cx)),
            ),
        )
        .child(caption(
            "菜单项分组（MenuItem::group）、分割线（MenuItem::divider）、danger / disabled 状态与右侧 extra 内容。",
            token,
        ))
}

fn multiple_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let toggle_selectable = cx.listener(|view: &mut DemoView, _: &ClickEvent, _window, cx| {
        view.menu_state.selectable = !view.menu_state.selectable;
        cx.notify();
    });
    let items = vec![
        MenuItem::new("m1", "Option 1").icon(MailOutlined),
        MenuItem::new("m2", "Option 2").icon(AppstoreOutlined),
        MenuItem::new("m3", "Option 3").icon(SettingOutlined),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(16.))
                .child(
                    div().w(px(256.)).child(
                        Menu::new()
                            .theme(token.clone())
                            .instance_key("menu-multiple")
                            .vertical()
                            .multiple(true)
                            .selectable(state.selectable)
                            .items(items)
                            .default_selected_keys(["m1"])
                            .on_click(on_click_log(cx))
                            .on_select(on_select_log(cx))
                            .on_deselect(on_deselect_log(cx)),
                    ),
                )
                .child(
                    Button::new(if state.selectable {
                        "selectable = true"
                    } else {
                        "selectable = false"
                    })
                    .small()
                    .on_click(toggle_selectable),
                ),
        )
        .child(caption(
            "multiple(true) 支持多选与再次点击取消选中（触发 onDeselect）；selectable(false) 时仅触发 on_click 而不改变选中状态。",
            token,
        ))
        .child(status_caption(
            format!(
                "selectable = {} · {} · {}",
                state.selectable, state.last_select, state.last_deselect
            ),
            token,
        ))
}

fn expand_icon_preview(cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let make_items = || {
        vec![
            MenuItem::new("1", "Option 1"),
            MenuItem::submenu(
                "sub1",
                "Navigation One",
                [
                    MenuItem::new("2", "Option 2"),
                    MenuItem::new("3", "Option 3"),
                ],
            ),
            MenuItem::submenu(
                "sub2",
                "Navigation Two",
                [MenuItem::new("4", "Option 4")],
            ),
        ]
    };
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .gap(px(16.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(caption("expandIconWith 自定义图标", token))
                        .child(
                            div().w(px(220.)).child(
                                Menu::new()
                                    .theme(token.clone())
                                    .instance_key("menu-icon-custom")
                                    .inline()
                                    .items(make_items())
                                    .expand_icon_with(|| PlusSquareOutlined)
                                    .default_open_keys(["sub1"])
                                    .on_click(on_click_log(cx)),
                            ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(caption("expandIconPosition = start", token))
                        .child(
                            div().w(px(220.)).child(
                                Menu::new()
                                    .theme(token.clone())
                                    .instance_key("menu-icon-start")
                                    .inline()
                                    .items(make_items())
                                    .expand_icon_position(MenuExpandIconPosition::Start)
                                    .default_open_keys(["sub1"])
                                    .on_click(on_click_log(cx)),
                            ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(caption("hideExpandIcon()（对齐 expandIcon = null）", token))
                        .child(
                            div().w(px(220.)).child(
                                Menu::new()
                                    .theme(token.clone())
                                    .instance_key("menu-icon-hidden")
                                    .inline()
                                    .items(make_items())
                                    .hide_expand_icon()
                                    .default_open_keys(["sub1"])
                                    .on_click(on_click_log(cx)),
                            ),
                        ),
                ),
        )
        .child(caption(
            "展开图标支持自定义工厂 expandIconWith(...)、位置 expandIconPosition(start / end) 与隐藏 hideExpandIcon()。",
            token,
        ))
}

fn token_preview(cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let mut custom = token.menu_token(&ThemeConfig::default());
    custom.item_height = 46.;
    custom.item_border_radius = 12.;
    custom.item_padding_inline = 20.;
    custom.icon_size = 16.;
    custom.icon_margin_inline_end = 10.;
    custom.item_selected_bg = antd::theme::Rgba::parse("#f0f5ff").unwrap();
    custom.item_selected_color = antd::theme::Rgba::parse("#2f54eb").unwrap();
    custom.item_hover_bg = antd::theme::Rgba::parse("#f8faff").unwrap();
    custom.item_hover_color = antd::theme::Rgba::parse("#2f54eb").unwrap();
    custom.group_title_color = antd::theme::Rgba::parse("#8c8c8c").unwrap();

    let items = vec![
        MenuItem::submenu(
            "sub1",
            "Navigation One",
            [
                MenuItem::new("1", "Option 1"),
                MenuItem::new("2", "Option 2"),
            ],
        )
        .icon(MailOutlined),
        MenuItem::new("3", "Option 3").icon(AppstoreOutlined),
        MenuItem::group("Group").children([MenuItem::new("4", "Grouped option")]),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div().w(px(256.)).child(
                Menu::new()
                    .theme(token.clone())
                    .component_token(custom)
                    .instance_key("menu-token")
                    .inline()
                    .items(items)
                    .default_open_keys(["sub1"])
                    .default_selected_keys(["1"])
                    .on_click(on_click_log(cx))
                    .on_select(on_select_log(cx)),
            ),
        )
        .child(caption(
            "通过 MenuToken 覆盖 itemHeight、itemBorderRadius、itemPaddingInline、iconSize、iconMarginInlineEnd、选中 / 悬浮颜色与 groupTitleColor。",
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
                <div class="text-[28px] font-bold">{"Menu 导航菜单"}</div>
                <div class="text-[14px]">
                    {"为页面和功能提供导航的菜单列表；支持 vertical / horizontal / inline 模式、inlineCollapsed、light / dark 主题、子菜单、分组、多选、受控 openKeys 与组件 Token。"}
                </div>
            </div>

            {demo_section(
                "顶部导航",
                "水平菜单，子菜单向下弹出，选中项底部带活动指示条。",
                horizontal_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "内嵌菜单",
                "内嵌模式下子菜单在列表内展开，子项按 inlineIndent 缩进。",
                inline_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "折叠内嵌菜单",
                "inlineCollapsed 将内嵌菜单折叠为仅图标栏，子菜单改为悬浮弹出。",
                collapsed_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "垂直菜单",
                "垂直模式下子菜单在右侧弹出。",
                vertical_preview(cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "主题",
                "light / dark 两套主题配色。",
                theme_preview(cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "子菜单与图标",
                "图标、多级子菜单、onTitleClick、单项 on_click 与自定义元素标签。",
                submenu_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "子菜单触发方式",
                "triggerSubMenuAction 支持 hover / click，并支持展开收起延迟与 popupOffset。",
                trigger_preview(cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "受控展开与切换模式",
                "openKeys 受控、onOpenChange 回调，并在 inline / vertical 模式间切换。",
                controlled_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "分组、分割线与项状态",
                "MenuItem::group 分组、MenuItem::divider 分割线、danger / disabled / extra。",
                group_preview(cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "多选与 selectable",
                "multiple 支持多选与取消选中，selectable 控制是否允许选中。",
                multiple_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "自定义展开图标与位置",
                "expandIconWith 自定义图标、expandIconPosition 切换位置、hideExpandIcon 隐藏箭头。",
                expand_icon_preview(cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "组件 Token",
                "通过 MenuToken 覆盖菜单项高度、圆角、内边距、图标与选中 / 悬浮配色。",
                token_preview(cx, token),
                token,
            ).into_any_element()}
        </div>
    }
}
