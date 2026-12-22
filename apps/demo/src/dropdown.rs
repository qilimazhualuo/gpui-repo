//! Dropdown 下拉菜单页：对齐 antd 官方示例
//! （基础用法 / 弹出位置 / 箭头 / 触发方式 / 点击事件 / 菜单项状态 / 图标与额外内容 /
//! 多级子菜单 / 分组 / 可选中 / 受控 open / Dropdown.Button / 组件 Token）。

use std::sync::Arc;

use antd::icons::{
    LogoutOutlined, SearchOutlined, SettingOutlined, SmileOutlined, UserOutlined,
};
use antd::theme::{DropdownToken, GlobalToken};
use antd::{
    Button, Dropdown, DropdownButton, DropdownMenuItem, DropdownOpenChangeEvent,
    DropdownPlacement,
};
use gpui::prelude::*;
use gpui::{div, px, ClickEvent, Context, FontWeight, IntoElement, SharedString, Window};
use gpui_rsx::rsx;

use crate::{card, section_title, DemoView};

/// Dropdown 页交互状态（回调记录、受控状态与可选中项）。
#[derive(Clone)]
pub struct PageState {
    pub last_click: SharedString,
    pub last_open: SharedString,
    pub last_button: SharedString,
    pub controlled_open: bool,
    pub selected_key: SharedString,
}

impl Default for PageState {
    fn default() -> Self {
        Self {
            last_click: SharedString::from("（尚未点击菜单项）"),
            last_open: SharedString::from("（尚未触发 onOpenChange）"),
            last_button: SharedString::from("（尚未点击按钮）"),
            controlled_open: false,
            selected_key: SharedString::from("1"),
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

fn log_menu_click(
    cx: &Context<DemoView>,
    label: &'static str,
) -> impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
        view.dropdown_state.last_click = SharedString::from(format!("点击菜单项：{label}"));
        cx.notify();
    })
}

fn log_open_change(
    cx: &Context<DemoView>,
) -> impl Fn(&DropdownOpenChangeEvent, &mut Window, &mut gpui::App) + 'static {
    cx.listener(move |view: &mut DemoView, event: &DropdownOpenChangeEvent, _window, cx| {
        view.dropdown_state.last_open = SharedString::from(format!(
            "open = {} · source = {}",
            event.open,
            event.source.as_str()
        ));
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
        DropdownMenuItem::new("1", "1st menu item").on_click(log_menu_click(cx, "1st menu item")),
        DropdownMenuItem::new("2", "2nd menu item").on_click(log_menu_click(cx, "2nd menu item")),
        DropdownMenuItem::new("3", "3rd menu item").on_click(log_menu_click(cx, "3rd menu item")),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .items_start()
        .child(
            Dropdown::new()
                .theme(token.clone())
                .instance_key("dd-basic")
                .items(items)
                .on_open_change(log_open_change(cx))
                .child(Button::new("Hover me")),
        )
        .child(caption(
            "默认 trigger 为 hover，鼠标移入按钮展开菜单，移出后延迟关闭。",
            token,
        ))
        .child(status_caption(
            format!("onOpenChange：{}", state.last_open),
            token,
        ))
}

fn placement_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    let placements = [
        ("BottomLeft", DropdownPlacement::BottomLeft),
        ("Bottom", DropdownPlacement::Bottom),
        ("BottomRight", DropdownPlacement::BottomRight),
        ("TopLeft", DropdownPlacement::TopLeft),
        ("Top", DropdownPlacement::Top),
        ("TopRight", DropdownPlacement::TopRight),
        ("Left", DropdownPlacement::Left),
        ("LeftTop", DropdownPlacement::LeftTop),
        ("LeftBottom", DropdownPlacement::LeftBottom),
        ("Right", DropdownPlacement::Right),
        ("RightTop", DropdownPlacement::RightTop),
        ("RightBottom", DropdownPlacement::RightBottom),
    ];
    let token_handle = token.clone();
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
                .children(placements.into_iter().map(move |(name, placement)| {
                    Dropdown::new()
                        .theme(token_handle.clone())
                        .instance_key(format!("dd-placement-{name}"))
                        .click()
                        .placement(placement)
                        .items([
                            DropdownMenuItem::new("1", format!("{name} · 1st")),
                            DropdownMenuItem::new("2", format!("{name} · 2nd")),
                            DropdownMenuItem::new("3", format!("{name} · 3rd")),
                        ])
                        .child(Button::new(name).small())
                })),
        )
        .child(caption(
            "placement 支持全部 12 个方位：Bottom / Top / Left / Right 及各自 Left / Right / Top / Bottom 对齐。",
            token,
        ))
}

fn arrow_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    let make = |name: &'static str,
                placement: DropdownPlacement,
                point_at_center: bool,
                token: &Arc<GlobalToken>| {
        Dropdown::new()
            .theme(token.clone())
            .instance_key(format!("dd-arrow-{name}"))
            .click()
            .placement(placement)
            .arrow(true)
            .arrow_point_at_center(point_at_center)
            .items([
                DropdownMenuItem::new("1", "1st menu item"),
                DropdownMenuItem::new("2", "2nd menu item"),
                DropdownMenuItem::new("3", "3rd menu item"),
            ])
            .child(Button::new(name))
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
                .child(make("Bottom Left Arrow", DropdownPlacement::BottomLeft, false, token))
                .child(make("Top Right Arrow", DropdownPlacement::TopRight, false, token))
                .child(make("Arrow Point At Center", DropdownPlacement::Bottom, true, token))
                .child(make("Left Arrow", DropdownPlacement::Left, false, token))
                .child(make("Right Arrow", DropdownPlacement::Right, false, token)),
        )
        .child(caption(
            "arrow(true) 显示箭头并按 placement 对齐；arrow_point_at_center(true) 让箭头指向触发元素中心。",
            token,
        ))
}

fn trigger_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    let items = || {
        [
            DropdownMenuItem::new("1", "1st menu item"),
            DropdownMenuItem::new("2", "2nd menu item"),
            DropdownMenuItem::new("3", "3rd menu item"),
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
                .items_center()
                .gap(px(8.))
                .child(
                    Dropdown::new()
                        .theme(token.clone())
                        .instance_key("dd-trigger-click")
                        .click()
                        .items(items())
                        .child(Button::new("Click me")),
                )
                .child(
                    Dropdown::new()
                        .theme(token.clone())
                        .instance_key("dd-trigger-hover")
                        .hover()
                        .items(items())
                        .child(Button::new("Hover me")),
                )
                .child(
                    Dropdown::new()
                        .theme(token.clone())
                        .instance_key("dd-trigger-context")
                        .context_menu()
                        .items(items())
                        .child(Button::new("Right click me")),
                ),
        )
        .child(caption(
            "trigger 支持 Click / Hover / ContextMenu，也可通过 triggers([...]) 组合多种触发方式。",
            token,
        ))
}

fn event_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let mut items = Vec::new();
    for label in ["1st menu item", "2nd menu item", "3rd menu item"] {
        let on_click = log_menu_click(cx, label);
        items.push(DropdownMenuItem::new(label, label).on_click(on_click));
    }
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .items_start()
        .child(
            Dropdown::new()
                .theme(token.clone())
                .instance_key("dd-event")
                .click()
                .items(items)
                .on_open_change(log_open_change(cx))
                .child(Button::new("Click me")),
        )
        .child(caption(
            "菜单项支持逐项 on_click；onOpenChange 回调收到新的 open 状态与 source（trigger / menu）。",
            token,
        ))
        .child(status_caption(
            format!("onClick：{} · onOpenChange：{}", state.last_click, state.last_open),
            token,
        ))
}

fn item_state_preview(
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let items = vec![
        DropdownMenuItem::new("1", "1st menu item").on_click(log_menu_click(cx, "1st menu item")),
        DropdownMenuItem::new("2", "2nd menu item")
            .danger(true)
            .on_click(log_menu_click(cx, "2nd menu item (danger)")),
        DropdownMenuItem::new("3", "3rd menu item")
            .disabled(true)
            .on_click(log_menu_click(cx, "3rd menu item (disabled)")),
        DropdownMenuItem::divider(),
        DropdownMenuItem::new("4", "4th menu item").extra("Ctrl+E"),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .items_start()
        .child(
            Dropdown::new()
                .theme(token.clone())
                .instance_key("dd-item-state")
                .click()
                .items(items)
                .child(Button::new("Menu item states")),
        )
        .child(caption(
            "菜单项支持 danger、disabled、divider 与右侧 extra 内容；禁用项不响应点击与悬浮子菜单。",
            token,
        ))
}

fn icon_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    let items = vec![
        DropdownMenuItem::new("1", "Search")
            .icon(SearchOutlined)
            .extra("⌘K"),
        DropdownMenuItem::new("2", "Settings").icon(SettingOutlined),
        DropdownMenuItem::new("3", "Profile").icon(UserOutlined),
        DropdownMenuItem::divider(),
        DropdownMenuItem::new("4", "Sign out")
            .icon(LogoutOutlined)
            .danger(true),
        DropdownMenuItem::element(
            "custom",
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(SmileOutlined)
                .child("Custom element label"),
        )
        .extra_element(
            div()
                .px(px(6.))
                .py(px(1.))
                .rounded(px(4.))
                .bg(antd::theme::Rgba::from_bytes(22, 119, 255, 0x24).to_hsla())
                .text_size(px(11.))
                .child("New"),
        ),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .items_start()
        .child(
            Dropdown::new()
                .theme(token.clone())
                .instance_key("dd-icon")
                .click()
                .items(items)
                .child(Button::new("Icons & extras")),
        )
        .child(caption(
            "DropdownMenuItem 支持 icon、extra / extra_element，以及 element(..) / label_element(..) 自定义标签元素。",
            token,
        ))
}

fn submenu_preview(
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let items = vec![
        DropdownMenuItem::submenu(
            "sub1",
            "Expand Down",
            [
                DropdownMenuItem::submenu(
                    "sub1-1",
                    "Expand Left",
                    [
                        DropdownMenuItem::new("sub1-1-1", "Option 1")
                            .on_click(log_menu_click(cx, "Option 1")),
                        DropdownMenuItem::new("sub1-1-2", "Option 2")
                            .on_click(log_menu_click(cx, "Option 2")),
                    ],
                ),
                DropdownMenuItem::submenu(
                    "sub1-2",
                    "Expand Right",
                    [
                        DropdownMenuItem::new("sub1-2-1", "Option 3")
                            .on_click(log_menu_click(cx, "Option 3")),
                        DropdownMenuItem::new("sub1-2-2", "Option 4")
                            .disabled(true),
                    ],
                ),
                DropdownMenuItem::new("sub1-3", "Option 5")
                    .on_click(log_menu_click(cx, "Option 5")),
            ],
        ),
        DropdownMenuItem::submenu(
            "sub2",
            "More submenus",
            [DropdownMenuItem::new("sub2-1", "Option 6")
                .on_click(log_menu_click(cx, "Option 6"))],
        ),
        DropdownMenuItem::new("plain", "Plain item").on_click(log_menu_click(cx, "Plain item")),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .items_start()
        .child(
            Dropdown::new()
                .theme(token.clone())
                .instance_key("dd-submenu")
                .click()
                .items(items)
                .child(Button::new("Expand menu")),
        )
        .child(caption(
            "带 children 的菜单项渲染为子菜单：悬浮或点击展开右侧子菜单，支持多级嵌套与禁用项。",
            token,
        ))
}

fn group_preview(
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let items = vec![
        DropdownMenuItem::group("Group title")
            .children([
                DropdownMenuItem::new("g1", "Option 1").on_click(log_menu_click(cx, "Option 1")),
                DropdownMenuItem::new("g2", "Option 2").on_click(log_menu_click(cx, "Option 2")),
            ])
            .children([
                DropdownMenuItem::new("g3", "Option 3").on_click(log_menu_click(cx, "Option 3")),
                DropdownMenuItem::new("g4", "Option 4").on_click(log_menu_click(cx, "Option 4")),
            ]),
        DropdownMenuItem::divider(),
        DropdownMenuItem::new("g5", "Option 5").on_click(log_menu_click(cx, "Option 5")),
    ];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .items_start()
        .child(
            Dropdown::new()
                .theme(token.clone())
                .instance_key("dd-group")
                .click()
                .items(items)
                .child(Button::new("Grouped menu")),
        )
        .child(caption(
            "DropdownMenuItem::group 创建分组标题，children 为组内菜单项。",
            token,
        ))
}

fn selectable_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let mut items = Vec::new();
    for key in ["1", "2", "3"] {
        let selected = state.selected_key.as_ref() == key;
        let on_click = cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
            view.dropdown_state.selected_key = SharedString::from(key);
            view.dropdown_state.last_click =
                SharedString::from(format!("选中菜单项：Option {key}"));
            cx.notify();
        });
        items.push(
            DropdownMenuItem::new(key, format!("Option {key}"))
                .selected(selected)
                .on_click(on_click),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .items_start()
        .child(
            Dropdown::new()
                .theme(token.clone())
                .instance_key("dd-selectable")
                .click()
                .items(items)
                .child(Button::new(format!("Selected: {}", state.selected_key))),
        )
        .child(caption(
            "selected(true) 以 colorPrimaryBg / colorPrimaryText 高亮当前选中项，点击后在回调中更新选中状态。",
            token,
        ))
}

fn controlled_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let toggle = cx.listener(|view: &mut DemoView, _: &ClickEvent, _window, cx| {
        let open = !view.dropdown_state.controlled_open;
        view.dropdown_state.controlled_open = open;
        view.dropdown_state.last_open = SharedString::from(format!(
            "受控切换 open = {open} · source = trigger"
        ));
        cx.notify();
    });
    let on_open = cx.listener(|view: &mut DemoView, event: &DropdownOpenChangeEvent, _window, cx| {
        view.dropdown_state.controlled_open = event.open;
        view.dropdown_state.last_open = SharedString::from(format!(
            "open = {} · source = {}",
            event.open,
            event.source.as_str()
        ));
        cx.notify();
    });
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .items_start()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(Button::new("Toggle open").on_click(toggle))
                .child(
                    Dropdown::new()
                        .theme(token.clone())
                        .instance_key("dd-controlled")
                        .click()
                        .open(state.controlled_open)
                        .on_open_change(on_open)
                        .items([
                            DropdownMenuItem::new("1", "1st menu item")
                                .on_click(log_menu_click(cx, "1st menu item")),
                            DropdownMenuItem::new("2", "2nd menu item")
                                .on_click(log_menu_click(cx, "2nd menu item")),
                        ])
                        .child(Button::new("Controlled dropdown")),
                ),
        )
        .child(caption(
            "open(bool) 受控模式：由外部按钮或 onOpenChange 同步状态，菜单展开状态与受控值保持一致。",
            token,
        ))
        .child(status_caption(
            format!(
                "controlled open = {} · onOpenChange：{}",
                state.controlled_open, state.last_open
            ),
            token,
        ))
}

fn dropdown_button_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let make_on_click = |label: &'static str| {
        cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
            view.dropdown_state.last_button =
                SharedString::from(format!("点击 Dropdown.Button：{label}"));
            cx.notify();
        })
    };
    let items = || {
        [
            DropdownMenuItem::new("1", "1st menu item").on_click(log_menu_click(cx, "1st menu item")),
            DropdownMenuItem::new("2", "2nd menu item").on_click(log_menu_click(cx, "2nd menu item")),
            DropdownMenuItem::new("3", "3rd menu item").on_click(log_menu_click(cx, "3rd menu item")),
        ]
    };
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .items_start()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.))
                .child(
                    DropdownButton::new("Dropdown")
                        .theme(token.clone())
                        .instance_key("dd-button")
                        .click()
                        .items(items())
                        .on_click(make_on_click("Dropdown")),
                )
                .child(
                    DropdownButton::new("Loading")
                        .theme(token.clone())
                        .instance_key("dd-button-loading")
                        .click()
                        .loading()
                        .items(items()),
                )
                .child(
                    DropdownButton::new("Danger")
                        .theme(token.clone())
                        .instance_key("dd-button-danger")
                        .click()
                        .danger()
                        .items(items())
                        .on_click(make_on_click("Danger")),
                ),
        )
        .child(caption(
            "DropdownButton 复用 Button 样式并在末尾追加 DownOutlined 箭头，支持 loading / danger / 尺寸 / 变体转发。",
            token,
        ))
        .child(status_caption(
            format!("按钮点击：{}", state.last_button),
            token,
        ))
}

fn token_preview(
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let custom = DropdownToken {
        padding_block: 12.,
        z_index_popup: 1200.,
    };
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .items_start()
        .child(
            Dropdown::new()
                .theme(token.clone())
                .component_token(custom)
                .instance_key("dd-token")
                .click()
                .arrow(true)
                .placement(DropdownPlacement::Bottom)
                .items([
                    DropdownMenuItem::new("1", "1st menu item")
                        .on_click(log_menu_click(cx, "1st menu item")),
                    DropdownMenuItem::new("2", "2nd menu item")
                        .on_click(log_menu_click(cx, "2nd menu item")),
                    DropdownMenuItem::new("3", "3rd menu item")
                        .on_click(log_menu_click(cx, "3rd menu item")),
                ])
                .child(Button::new("Custom token")),
        )
        .child(caption(
            "通过 DropdownToken 覆盖 paddingBlock（面板纵向内边距）与 zIndexPopup（层级 Token）。",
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
                <div class="text-[28px] font-bold">{"Dropdown 下拉菜单"}</div>
                <div class="text-[14px]">
                    {"向下弹出的菜单列表；支持 12 种弹出位置、arrow 箭头、click / hover / contextMenu 触发、多级子菜单、分组、可选中项、受控 open、DropdownButton 与组件 Token。"}
                </div>
            </div>

            {demo_section(
                "基础用法",
                "悬浮触发的基本下拉菜单。",
                basic_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "弹出位置",
                "支持 12 个弹出方向，点击按钮查看菜单相对触发元素的定位。",
                placement_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "箭头",
                "通过 arrow 与 arrowPointAtCenter 控制箭头显示及对齐方式。",
                arrow_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "触发方式",
                "trigger 支持 click / hover / contextMenu 以及组合触发。",
                trigger_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "点击事件",
                "菜单项点击回调与 onOpenChange 回调（区分 trigger / menu 来源）。",
                event_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "菜单项状态",
                "danger、disabled、divider、extra 状态与额外内容。",
                item_state_preview(cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "图标与自定义内容",
                "菜单项图标、右侧额外内容以及自定义元素标签。",
                icon_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "多级子菜单",
                "嵌套子菜单在右侧展开，支持多级嵌套与禁用子项。",
                submenu_preview(cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "分组",
                "使用分组标题组织菜单项。",
                group_preview(cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "可选中菜单",
                "selected(true) 高亮当前选中项。",
                selectable_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "受控 open",
                "open(bool) 受控模式与 onOpenChange 状态同步。",
                controlled_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "DropdownButton",
                "带下拉箭头的按钮，支持 loading、danger 与点击回调。",
                dropdown_button_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "组件 Token",
                "通过 DropdownToken 覆盖面板内边距与层级 Token。",
                token_preview(cx, token),
                token,
            ).into_any_element()}
        </div>
    }
}
