//! Splitter 分隔面板页：对齐 antd 官方示例
//! （基础用法 / 垂直分隔 / 尺寸约束 / 折叠 / 受控模式 / lazy 预览 / 重置 / 嵌套 / 自定义图标 / 组件 Token / 调试）。

use std::rc::Rc;
use std::sync::Arc;

use antd::icons::{
    CaretDownOutlined, CaretLeftOutlined, CaretRightOutlined, CaretUpOutlined, ColumnWidthOutlined,
};
use antd::theme::{GlobalToken, SplitterToken};
use antd::{
    Button, ShowCollapsibleIconMode, Splitter, SplitterIconSlot, SplitterPanel,
    SplitterPanelCollapsible, SplitterSize,
};
use gpui::prelude::*;
use gpui::{div, px, ClickEvent, Context, FontWeight, IntoElement, Window};
use gpui_rsx::rsx;

use crate::{card, section_title, DemoView};

/// Splitter 页交互状态。
#[derive(Clone)]
pub struct PageState {
    /// control 示例：受控尺寸。
    pub control_sizes: Vec<SplitterSize>,
    /// control 示例：是否可拖拽。
    pub control_enabled: bool,
    /// collapsible 示例：是否开启 motion。
    pub motion: bool,
    /// collapsibleIcon 示例：图标显示模式。
    pub icon_mode: ShowCollapsibleIconMode,
    /// reset 示例：受控尺寸。
    pub reset_sizes: Vec<SplitterSize>,
    /// size-mix 示例：尺寸桶。
    pub size_bucket: usize,
    /// nested-in-tabs 示例：当前 tab。
    pub tab: usize,
}

impl Default for PageState {
    fn default() -> Self {
        Self {
            control_sizes: vec![
                SplitterSize::Percent(0.5),
                SplitterSize::Percent(0.5),
            ],
            control_enabled: true,
            motion: true,
            icon_mode: ShowCollapsibleIconMode::True,
            reset_sizes: vec![
                SplitterSize::Percent(0.3),
                SplitterSize::Percent(0.4),
                SplitterSize::Percent(0.3),
            ],
            size_bucket: 1,
            tab: 0,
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

/// 面板内容占位。
fn desc(text: &'static str, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    rsx! {
        <div class="size-full flex items-center justify-center">
            <div class="text-[14px] font-bold" text_color={t.map.color_text_secondary.to_hsla()}>
                {text}
            </div>
        </div>
    }
}

/// 面板内容占位（带序号）。
fn desc_num(n: usize, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let text = format!("Panel {n}");
    rsx! {
        <div class="size-full flex items-center justify-center">
            <div class="text-[14px] font-bold" text_color={t.map.color_text_secondary.to_hsla()}>
                {text}
            </div>
        </div>
    }
}

// ======================================================================
// ==                          Demo 预览                               ==
// ======================================================================

/// 基础用法：3 个面板，第一个可折叠，第二个 start 可折叠。
fn multiple_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    Splitter::new()
        .h(px(200.))
        .theme(token.clone())
        .panel(SplitterPanel::new(desc_num(1, token)).collapsible(true))
        .panel(SplitterPanel::new(desc_num(2, token)).collapsible(
            SplitterPanelCollapsible::new().start(true),
        ))
        .panel(SplitterPanel::new(desc_num(3, token)))
}

/// 垂直分隔。
fn vertical_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    Splitter::new()
        .vertical()
        .h(px(300.))
        .theme(token.clone())
        .panel(SplitterPanel::new(desc("First", token)))
        .panel(SplitterPanel::new(desc("Second", token)))
}

/// 尺寸约束：defaultSize="40%" min="20%" max="70%"。
fn size_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    Splitter::new()
        .h(px(200.))
        .theme(token.clone())
        .panel(
            SplitterPanel::new(desc("First", token))
                .default_size(SplitterSize::Percent(0.4))
                .min(SplitterSize::Percent(0.2))
                .max(SplitterSize::Percent(0.7)),
        )
        .panel(SplitterPanel::new(desc("Second", token)))
}

/// 折叠：水平 + 垂直。
fn collapsible_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let motion = state.motion;
    let toggle_motion = cx.listener(
        move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
            view.splitter_state.motion = !view.splitter_state.motion;
            cx.notify();
        },
    );

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Button::new(if motion { "motion: on" } else { "motion: off" })
                .primary()
                .on_click(toggle_motion),
        )
        .child(
            Splitter::new()
                .h(px(200.))
                .collapsible_motion(motion)
                .theme(token.clone())
                .panel(
                    SplitterPanel::new(desc("First", token))
                        .collapsible(true)
                        .min(SplitterSize::Percent(0.2)),
                )
                .panel(SplitterPanel::new(desc("Second", token)).collapsible(true)),
        )
        .child(
            Splitter::new()
                .vertical()
                .h(px(300.))
                .collapsible_motion(motion)
                .theme(token.clone())
                .panel(
                    SplitterPanel::new(desc("First", token))
                        .collapsible(true)
                        .min(SplitterSize::Percent(0.2)),
                )
                .panel(SplitterPanel::new(desc("Second", token)).collapsible(true)),
        )
}

/// 受控模式：sizes + onResize + resizable 开关 + Reset。
fn control_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let sizes = state.control_sizes.clone();
    let enabled = state.control_enabled;

    let on_resize = cx.listener(
        move |view: &mut DemoView, sizes: &[f64], _window, cx| {
            let next: Vec<SplitterSize> = sizes.iter().map(|&v| SplitterSize::Px(v)).collect();
            view.splitter_state.control_sizes = next;
            cx.notify();
        },
    );

    let toggle_enabled = cx.listener(
        move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
            view.splitter_state.control_enabled = !view.splitter_state.control_enabled;
            cx.notify();
        },
    );

    let reset = cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
        view.splitter_state.control_sizes = vec![
            SplitterSize::Percent(0.5),
            SplitterSize::Percent(0.5),
        ];
        cx.notify();
    });

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Splitter::new()
                .h(px(200.))
                .theme(token.clone())
                .on_resize(on_resize)
                .panel(
                    SplitterPanel::new(desc("First", token))
                        .size(sizes[0])
                        .resizable(enabled),
                )
                .panel(SplitterPanel::new(desc("Second", token)).size(sizes[1])),
        )
        .child(
            div()
                .flex()
                .justify_between()
                .child(
                    Button::new(if enabled { "Enabled" } else { "Disabled" })
                        .primary()
                        .on_click(toggle_enabled),
                )
                .child(Button::new("Reset").on_click(reset)),
        )
}

/// lazy 预览：水平 + 垂直。
fn lazy_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Splitter::new()
                .lazy(true)
                .h(px(200.))
                .theme(token.clone())
                .panel(
                    SplitterPanel::new(desc("First", token))
                        .default_size(SplitterSize::Percent(0.4))
                        .min(SplitterSize::Percent(0.2))
                        .max(SplitterSize::Percent(0.7)),
                )
                .panel(SplitterPanel::new(desc("Second", token))),
        )
        .child(
            Splitter::new()
                .lazy(true)
                .vertical()
                .h(px(200.))
                .theme(token.clone())
                .panel(
                    SplitterPanel::new(desc("First", token))
                        .default_size(SplitterSize::Percent(0.4))
                        .min(SplitterSize::Percent(0.3))
                        .max(SplitterSize::Percent(0.7)),
                )
                .panel(SplitterPanel::new(desc("Second", token))),
        )
}

/// 重置：onDraggerDoubleClick 重置尺寸。
fn reset_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let sizes = state.reset_sizes.clone();

    let on_resize = cx.listener(
        move |view: &mut DemoView, sizes: &[f64], _window, cx| {
            let next: Vec<SplitterSize> = sizes.iter().map(|&v| SplitterSize::Px(v)).collect();
            view.splitter_state.reset_sizes = next;
            cx.notify();
        },
    );

    let on_double_click = cx.listener(
        move |view: &mut DemoView, _index: &usize, _window: &mut Window, cx: &mut Context<DemoView>| {
            view.splitter_state.reset_sizes = vec![
                SplitterSize::Percent(0.3),
                SplitterSize::Percent(0.4),
                SplitterSize::Percent(0.3),
            ];
            cx.notify();
        },
    );

    Splitter::new()
        .h(px(200.))
        .theme(token.clone())
        .on_resize(on_resize)
        .on_dragger_double_click(on_double_click)
        .panel(SplitterPanel::new(desc_num(1, token)).size(sizes[0]))
        .panel(SplitterPanel::new(desc_num(2, token)).size(sizes[1]))
        .panel(SplitterPanel::new(desc_num(3, token)).size(sizes[2]))
}

/// 嵌套分组：左侧可折叠 + 右侧嵌套垂直 Splitter。
fn group_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    Splitter::new()
        .h(px(300.))
        .theme(token.clone())
        .panel(SplitterPanel::new(desc("Left", token)).collapsible(true))
        .panel(SplitterPanel::new(
            Splitter::new()
                .vertical()
                .h_full()
                .theme(token.clone())
                .panel(SplitterPanel::new(desc("Top", token)))
                .panel(SplitterPanel::new(desc("Bottom", token))),
        ))
}

/// collapsibleIcon：Radio 切换 showCollapsibleIcon 模式。
fn collapsible_icon_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let mode = state.icon_mode;
    let options = [
        ("Auto", ShowCollapsibleIconMode::Auto),
        ("True", ShowCollapsibleIconMode::True),
        ("False", ShowCollapsibleIconMode::False),
    ];
    let option_count = options.len();

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(token.map.font_size as f32))
                        .text_color(token.map.color_text.to_hsla())
                        .child("ShowCollapsibleIcon: "),
                )
                .children(options.into_iter().enumerate().map(|(index, (label, m))| {
                    let selected = mode == m;
                    let first = index == 0;
                    let last = index == option_count - 1;
                    let text_color = if selected {
                        token.map.color_primary
                    } else {
                        token.map.color_text
                    }
                    .to_hsla();
                    let border_color = if selected {
                        token.map.color_primary
                    } else {
                        token.map.color_border
                    }
                    .to_hsla();
                    let on_click = cx.listener(
                        move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
                            view.splitter_state.icon_mode = m;
                            cx.notify();
                        },
                    );
                    div()
                        .id(("splitter-icon-radio", index))
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(px(30.))
                        .px(px(15.))
                        .text_size(px(token.map.font_size as f32))
                        .bg(token.map.color_bg_container.to_hsla())
                        .text_color(text_color)
                        .border_1()
                        .border_color(border_color)
                        .when(first, |el| el.rounded_l(px(6.)))
                        .when(last, |el| el.rounded_r(px(6.)))
                        .when(!first, |el| el.ml(px(-1.)))
                        .cursor_pointer()
                        .on_click(on_click)
                        .child(label)
                })),
        )
        .child(
            Splitter::new()
                .h(px(200.))
                .theme(token.clone())
                .panel(
                    SplitterPanel::new(desc("First", token))
                        .collapsible(
                            SplitterPanelCollapsible::new()
                                .start(true)
                                .end(true)
                                .show_collapsible_icon(mode),
                        )
                        .min(SplitterSize::Percent(0.2)),
                )
                .panel(
                    SplitterPanel::new(desc("Second", token)).collapsible(
                        SplitterPanelCollapsible::new()
                            .start(true)
                            .end(true)
                            .show_collapsible_icon(mode),
                    ),
                )
                .panel(
                    SplitterPanel::new(desc("Third", token)).collapsible(
                        SplitterPanelCollapsible::new()
                            .start(true)
                            .end(true)
                            .show_collapsible_icon(mode),
                    ),
                ),
        )
}

/// customize：组件 Token 覆盖 + 自定义图标。
fn customize_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    let component_token = SplitterToken {
        split_bar_size: 1.,
        split_trigger_size: 16.,
        ..Default::default()
    };

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Splitter::new()
                .h(px(200.))
                .theme(token.clone())
                .component_token(component_token.clone())
                .dragger_icon(|| ColumnWidthOutlined)
                .collapsible_icons(
                    Some(SplitterIconSlot::Custom(Rc::new(|| {
                        CaretLeftOutlined.into_any_element()
                    }))),
                    Some(SplitterIconSlot::Custom(Rc::new(|| {
                        CaretRightOutlined.into_any_element()
                    }))),
                )
                .panel(
                    SplitterPanel::new(desc("Panel 1", token))
                        .default_size(SplitterSize::Percent(0.4))
                        .min(SplitterSize::Percent(0.2))
                        .max(SplitterSize::Percent(0.7))
                        .collapsible(true),
                )
                .panel(SplitterPanel::new(desc("Panel 2", token)).collapsible(true))
                .panel(SplitterPanel::new(desc("Panel 3", token)).resizable(false)),
        )
        .child(
            Splitter::new()
                .vertical()
                .h(px(200.))
                .theme(token.clone())
                .component_token(component_token)
                .dragger_icon_hidden()
                .collapsible_icons(
                    Some(SplitterIconSlot::Custom(Rc::new(|| {
                        CaretUpOutlined.into_any_element()
                    }))),
                    Some(SplitterIconSlot::Custom(Rc::new(|| {
                        CaretDownOutlined.into_any_element()
                    }))),
                )
                .panel(
                    SplitterPanel::new(desc("First", token))
                        .default_size(SplitterSize::Percent(0.4))
                        .min(SplitterSize::Percent(0.3))
                        .max(SplitterSize::Percent(0.7))
                        .collapsible(true),
                )
                .panel(SplitterPanel::new(desc("Second", token)).collapsible(true)),
        )
}

/// size-mix：不同尺寸单位与 min / max 约束，切换 bucket 时通过 instance_key 重置。
fn size_mix_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let bucket = state.size_bucket;

    let make_radio = |value: usize, label: &'static str, first: bool, last: bool| {
        let selected = bucket == value;
        let text_color = if selected {
            token.map.color_primary
        } else {
            token.map.color_text
        }
        .to_hsla();
        let border_color = if selected {
            token.map.color_primary
        } else {
            token.map.color_border
        }
        .to_hsla();
        let on_click = cx.listener(
            move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
                view.splitter_state.size_bucket = value;
                cx.notify();
            },
        );
        div()
            .id(("splitter-bucket-radio", value))
            .flex()
            .items_center()
            .justify_center()
            .h(px(30.))
            .px(px(15.))
            .text_size(px(token.map.font_size as f32))
            .bg(token.map.color_bg_container.to_hsla())
            .text_color(text_color)
            .border_1()
            .border_color(border_color)
            .when(first, |el| el.rounded_l(px(6.)))
            .when(last, |el| el.rounded_r(px(6.)))
            .when(!first, |el| el.ml(px(-1.)))
            .cursor_pointer()
            .on_click(on_click)
            .child(label)
    };

    let splitter = if bucket == 1 {
        Splitter::new()
            .h(px(300.))
            .instance_key(1usize)
            .theme(token.clone())
            .panel(
                SplitterPanel::new(desc_num(1, token))
                    .default_size(SplitterSize::Px(100.))
                    .min(SplitterSize::Px(100.))
                    .max(SplitterSize::Px(200.)),
            )
            .panel(
                SplitterPanel::new(desc_num(2, token))
                    .min(SplitterSize::Px(100.))
                    .max(SplitterSize::Px(200.)),
            )
            .panel(SplitterPanel::new(desc_num(3, token)).min(SplitterSize::Percent(0.2)))
    } else {
        Splitter::new()
            .h(px(300.))
            .instance_key(2usize)
            .theme(token.clone())
            .panel(SplitterPanel::new(desc_num(1, token)).min(SplitterSize::Px(300.)))
            .panel(
                SplitterPanel::new(desc_num(2, token))
                    .min(SplitterSize::Px(100.))
                    .max(SplitterSize::Px(200.)),
            )
            .panel(SplitterPanel::new(desc_num(3, token)).min(SplitterSize::Px(600.)))
    };

    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            div()
                .flex()
                .items_center()
                .child(make_radio(1, "Size Bucket 1", true, false))
                .child(make_radio(2, "Size Bucket 2", false, true)),
        )
        .child(splitter)
}

/// style-class：根容器样式定制（背景色 / 虚线边框）。
fn style_class_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    let border = token.map.color_border.to_hsla();
    let yellow_bg = gpui::hsla(50. / 360., 1., 0.937, 1.);
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Splitter::new()
                .bg(yellow_bg)
                .border_1()
                .border_color(border)
                .h(px(200.))
                .theme(token.clone())
                .panel(SplitterPanel::new(desc("First", token)))
                .panel(SplitterPanel::new(desc("Second", token))),
        )
        .child(
            Splitter::new()
                .border_1()
                .border_dashed()
                .border_color(border)
                .h(px(200.))
                .theme(token.clone())
                .panel(SplitterPanel::new(desc("First", token)))
                .panel(SplitterPanel::new(desc("Second", token))),
        )
}

/// nested-in-tabs：在 Tab 切换中嵌套 Splitter。
fn nested_in_tabs_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let tab = state.tab;
    let make_tab = |value: usize, label: &'static str| {
        let selected = tab == value;
        let text_color = if selected {
            token.map.color_primary
        } else {
            token.map.color_text
        }
        .to_hsla();
        let on_click = cx.listener(
            move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
                view.splitter_state.tab = value;
                cx.notify();
            },
        );
        div()
            .id(("splitter-tab", value))
            .flex()
            .items_center()
            .justify_center()
            .h(px(36.))
            .px(px(16.))
            .text_size(px(token.map.font_size as f32))
            .text_color(text_color)
            .when(selected, |el| el.border_b_2().border_color(token.map.color_primary.to_hsla()))
            .cursor_pointer()
            .on_click(on_click)
            .child(label)
    };

    let content = if tab == 0 {
        div()
            .p(px(16.))
            .text_size(px(token.map.font_size as f32))
            .text_color(token.map.color_text.to_hsla())
            .child("Content of Tab Pane 1")
            .into_any_element()
    } else {
        Splitter::new()
            .h(px(200.))
            .theme(token.clone())
            .panel(SplitterPanel::new(desc_num(1, token)).collapsible(true))
            .panel(
                SplitterPanel::new(desc_num(2, token))
                    .collapsible(SplitterPanelCollapsible::new().start(true)),
            )
            .panel(SplitterPanel::new(desc_num(3, token)))
            .into_any_element()
    };

    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .border_b_1()
                .border_color(token.map.color_border.to_hsla())
                .child(make_tab(0, "General"))
                .child(make_tab(1, "Splitter Tab")),
        )
        .child(content)
}

/// 调试：min / max / resizable 边界情况。
fn debug_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Splitter::new()
                .h(px(200.))
                .theme(token.clone())
                .panel(SplitterPanel::new(desc_num(1, token)))
                .panel(
                    SplitterPanel::new(desc_num(2, token)).default_size(SplitterSize::Px(0.)),
                )
                .panel(SplitterPanel::new(desc_num(3, token)).resizable(false)),
        )
        .child(
            Splitter::new()
                .h(px(200.))
                .theme(token.clone())
                .panel(
                    SplitterPanel::new(desc_num(1, token))
                        .min(SplitterSize::Px(50.))
                        .max(SplitterSize::Px(100.)),
                )
                .panel(SplitterPanel::new(desc_num(2, token))),
        )
}

// ======================================================================
// ==                          Page                                    ==
// ======================================================================

pub fn page(
    token: &Arc<GlobalToken>,
    state: &PageState,
    cx: &mut Context<DemoView>,
) -> impl IntoElement {
    rsx! {
        <div class="flex flex-col gap-[24px] p-[32px] w-full">
            <div class="flex flex-col gap-[8px]">
                <div class="text-[28px] font-bold">{"Splitter 分隔面板"}</div>
                <div class="text-[14px]">
                    {"自由切分和调整面板区域大小，支持水平 / 垂直分隔、折叠展开、拖拽调整、lazy 预览与受控模式。"}
                </div>
            </div>

            {demo_section(
                "基础用法",
                "通过 Splitter.Panel 划分面板，相邻面板之间自动生成分隔条，可拖拽调整大小。",
                multiple_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "垂直分隔",
                "设置 vertical 切换为垂直分隔。",
                vertical_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "尺寸约束",
                "通过 default_size / min / max 控制面板初始尺寸与可调整范围。",
                size_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "尺寸混合",
                "不同面板混用像素与百分比尺寸，并在切换尺寸桶时重置分隔面板。",
                size_mix_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "折叠",
                "通过 collapsible 配置面板可折叠，点击折叠按钮收起 / 展开面板。",
                collapsible_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "受控模式",
                "通过 size + on_resize 实现受控尺寸，resizable 控制是否可拖拽。",
                control_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "lazy 预览",
                "开启 lazy 后拖拽时显示预览线，松开鼠标才真正调整尺寸。",
                lazy_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "重置",
                "双击分隔条触发 on_dragger_double_click，可重置面板尺寸。",
                reset_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "嵌套分组",
                "Splitter 可嵌套使用，实现复杂的面板布局。",
                group_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "折叠图标",
                "通过 show_collapsible_icon 控制折叠按钮图标的显示模式。",
                collapsible_icon_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "自定义样式与图标",
                "通过组件 Token 调整分隔条尺寸，通过 dragger_icon / collapsible_icons 自定义图标。",
                customize_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "样式定制",
                "通过 Styled 定制 Splitter 根容器背景、边框等样式。",
                style_class_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "嵌套在标签页中",
                "Splitter 可以嵌套在 Tabs 等容器中，切换后正确测量容器尺寸。",
                nested_in_tabs_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "边界调试",
                "min / max / resizable 等边界情况。",
                debug_preview(token),
                token,
            ).into_any_element()}
        </div>
    }
}
