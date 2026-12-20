//! Flex 弹性布局页：对齐 antd 官方示例
//! （基础用法 / 对齐 / 间距 / 换行 / 组合布局）。

use std::sync::Arc;

use antd::theme::{GlobalToken, Rgba};
use antd::{Button, Flex, FlexAlign, FlexGap, FlexJustify, Title};
use gpui::prelude::*;
use gpui::{
    div, linear_color_stop, linear_gradient, px, relative, App, ClickEvent, FontWeight,
    IntoElement, Window,
};
use gpui_rsx::rsx;

use crate::{card, section_title, DemoView};

/// Flex 页交互状态（基础方向、主轴 / 交叉轴对齐、间距）。
#[derive(Clone)]
pub struct PageState {
    pub vertical: bool,
    pub justify: FlexJustify,
    pub align: FlexAlign,
    pub gap: FlexGap,
}

impl Default for PageState {
    fn default() -> Self {
        Self {
            vertical: false,
            justify: FlexJustify::FlexStart,
            align: FlexAlign::FlexStart,
            gap: FlexGap::Small,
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

fn radio_button(
    id: (&'static str, usize),
    label: &'static str,
    selected: bool,
    first: bool,
    last: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    let text_color = if selected {
        t.map.color_primary
    } else {
        t.map.color_text
    }
    .to_hsla();
    let border_color = if selected {
        t.map.color_primary
    } else {
        t.map.color_border
    }
    .to_hsla();

    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(30.))
        .px(px(15.))
        .text_size(px(t.map.font_size as f32))
        .bg(t.map.color_bg_container.to_hsla())
        .text_color(text_color)
        .border_1()
        .border_color(border_color)
        .when(first, |el| el.rounded_l(px(6.)))
        .when(last, |el| el.rounded_r(px(6.)))
        .when(!first, |el| el.ml(px(-1.)))
        .cursor_pointer()
        .on_click(on_click)
        .child(label)
}

fn basic_radio(
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
    state: &PageState,
) -> impl IntoElement {
    let options = [("horizontal", false), ("vertical", true)];
    let option_count = options.len();
    div().flex().items_center().children(options.into_iter().enumerate().map(
        |(index, (label, vertical))| {
            let on_click = cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
                view.flex_state.vertical = vertical;
                cx.notify();
            });
            radio_button(
                ("flex-basic-radio", index),
                label,
                state.vertical == vertical,
                index == 0,
                index == option_count - 1,
                on_click,
                token,
            )
        },
    ))
}

fn justify_radio(
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
    state: &PageState,
) -> impl IntoElement {
    let options = [
        ("flex-start", FlexJustify::FlexStart),
        ("center", FlexJustify::Center),
        ("flex-end", FlexJustify::FlexEnd),
        ("space-between", FlexJustify::SpaceBetween),
        ("space-around", FlexJustify::SpaceAround),
        ("space-evenly", FlexJustify::SpaceEvenly),
    ];
    let option_count = options.len();
    div().flex().items_center().flex_wrap().gap(px(8.)).children(
        options.into_iter().enumerate().map(|(index, (label, justify))| {
            let on_click = cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
                view.flex_state.justify = justify;
                cx.notify();
            });
            radio_button(
                ("flex-justify-radio", index),
                label,
                state.justify == justify,
                index == 0,
                index == option_count - 1,
                on_click,
                token,
            )
        }),
    )
}

fn align_radio(
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
    state: &PageState,
) -> impl IntoElement {
    let options = [
        ("flex-start", FlexAlign::FlexStart),
        ("center", FlexAlign::Center),
        ("flex-end", FlexAlign::FlexEnd),
    ];
    let option_count = options.len();
    div().flex().items_center().children(options.into_iter().enumerate().map(
        |(index, (label, align))| {
            let on_click = cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
                view.flex_state.align = align;
                cx.notify();
            });
            radio_button(
                ("flex-align-radio", index),
                label,
                state.align == align,
                index == 0,
                index == option_count - 1,
                on_click,
                token,
            )
        },
    ))
}

fn gap_radio(
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
    state: &PageState,
) -> impl IntoElement {
    let options = [
        ("small", FlexGap::Small),
        ("medium", FlexGap::Medium),
        ("large", FlexGap::Large),
        ("customize (32px)", FlexGap::Custom(32.)),
    ];
    let option_count = options.len();
    div().flex().items_center().flex_wrap().gap(px(8.)).children(
        options.into_iter().enumerate().map(|(index, (label, gap))| {
            let on_click = cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
                view.flex_state.gap = gap;
                cx.notify();
            });
            radio_button(
                ("flex-gap-radio", index),
                label,
                state.gap == gap,
                index == 0,
                index == option_count - 1,
                on_click,
                token,
            )
        }),
    )
}

fn basic_preview(state: &PageState, token: &Arc<GlobalToken>) -> impl IntoElement {
    let primary = token.map.color_primary;
    let boxes = (0..4).map(move |index| {
        let bg = if index % 2 == 0 {
            primary.set_a(0.75)
        } else {
            primary
        };
        div().w(relative(0.25)).h(px(54.)).bg(bg.to_hsla())
    });
    Flex::new()
        .w_full()
        .gap(FlexGap::Medium)
        .set_vertical(state.vertical)
        .children(boxes)
}

fn align_preview(state: &PageState, token: &Arc<GlobalToken>) -> impl IntoElement {
    let border = token.map.color_primary.to_hsla();
    let buttons = (0..4).map(|index| {
        Button::new("Primary")
            .primary()
            .key(format!("flex-align-btn-{index}"))
    });
    Flex::new()
        .w_full()
        .h(px(120.))
        .px(px(16.))
        .rounded(px(6.))
        .border_1()
        .border_color(border)
        .justify(state.justify)
        .align(state.align)
        .children(buttons)
}

fn gap_preview(state: &PageState, token: &Arc<GlobalToken>) -> impl IntoElement {
    let buttons = [
        Button::new("Primary").primary().key("flex-gap-primary"),
        Button::new("Default").key("flex-gap-default"),
        Button::new("Dashed").dashed().key("flex-gap-dashed"),
        Button::new("Link").link().key("flex-gap-link"),
    ];
    Flex::new()
        .w_full()
        .gap(state.gap)
        .theme(token.clone())
        .children(buttons)
}

fn wrap_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    let buttons = (0..24).map(|index| {
        Button::new("Button")
            .primary()
            .key(format!("flex-wrap-btn-{index}"))
    });
    Flex::new()
        .w_full()
        .wrap()
        .gap(FlexGap::Small)
        .theme(token.clone())
        .children(buttons)
}

fn combination_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let start = Rgba::parse("#1677ff").unwrap().to_hsla();
    let end = Rgba::parse("#69b1ff").unwrap().to_hsla();
    let text_color = t.map.color_text.to_hsla();

    Flex::new()
        .w_full()
        .justify(FlexJustify::SpaceBetween)
        .align(FlexAlign::Center)
        .gap(FlexGap::Large)
        .child(
            div()
                .w(px(240.))
                .h(px(180.))
                .flex_shrink_0()
                .rounded(px(t.map.border_radius_lg as f32))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(22.))
                .font_weight(FontWeight(600.))
                .text_color(Rgba::from_bytes(0xff, 0xff, 0xff, 0xff).to_hsla())
                .bg(linear_gradient(
                    135.,
                    linear_color_stop(start, 0.),
                    linear_color_stop(end, 1.),
                ))
                .child("Ant Design"),
        )
        .child(
            Flex::new()
                .vertical()
                .flex_1()
                .h(px(180.))
                .p(px(16.))
                .gap(FlexGap::Large)
                .justify(FlexJustify::SpaceBetween)
                .align(FlexAlign::End)
                .child(
                    Title::new("“antd is an enterprise-class UI design language and React UI library.”")
                        .level(4)
                        .m_0()
                        .theme(token.clone()),
                )
                .child(Button::new("Get Started").primary()),
        )
        .text_color(text_color)
}

pub fn page(
    token: &Arc<GlobalToken>,
    state: &PageState,
    cx: &mut Context<DemoView>,
) -> impl IntoElement {
    let t = token.clone();

    rsx! {
        <div class="flex flex-col gap-[24px] p-[32px] w-full">
            <div class="flex flex-col gap-[8px]">
                <div class="text-[28px] font-bold">{"Flex 弹性布局"}</div>
                <div class="text-[14px]">
                    {"用于快速进行行内 / 块级元素的弹性布局：方向、主轴与交叉轴对齐、间距、换行及嵌套组合。"}
                </div>
            </div>

            {demo_section(
                "基础用法",
                "默认水平排列；通过 vertical 或 orientation 切换为垂直方向。",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(basic_radio(cx, token, state))
                    .child(basic_preview(state, token)),
                token,
            ).into_any_element()}

            {demo_section(
                "对齐方式",
                "通过 justify 设置主轴对齐，通过 align 设置交叉轴对齐。",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .text_size(px(t.map.font_size as f32))
                    .text_color(t.map.color_text.to_hsla())
                    .child(div().child("Select justify :"))
                    .child(justify_radio(cx, token, state))
                    .child(div().child("Select align :"))
                    .child(align_radio(cx, token, state))
                    .child(align_preview(state, token)),
                token,
            ).into_any_element()}

            {demo_section(
                "间距",
                "通过 gap 设置元素间距，支持 small / medium / large 预设与自定义像素值。",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(gap_radio(cx, token, state))
                    .child(gap_preview(state, token)),
                token,
            ).into_any_element()}

            {demo_section(
                "自动换行",
                "设置 wrap 后子元素会自动换行，gap 同时作用于行间距与列间距。",
                wrap_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "组合布局",
                "通过嵌套 Flex 组合出更复杂的布局结构。",
                combination_preview(token),
                token,
            ).into_any_element()}
        </div>
    }
}
