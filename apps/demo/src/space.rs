//! Space 间距页：对齐 antd 官方示例
//! （基础用法 / 垂直间距 / 间距大小 / 对齐方式 / 自动换行 / 分隔符 / 行内换行间距）。

use std::sync::Arc;

use antd::theme::{GlobalToken, Rgba};
use antd::{Button, Divider, Link, Space, SpaceAlign, SpaceSize};
use gpui::prelude::*;
use gpui::{
    div, px, relative, ClickEvent, Context, FontWeight, IntoElement, Window,
};
use gpui_rsx::rsx;

use crate::{card, section_title, DemoView};

/// 间距大小示例中的选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeOption {
    Small,
    Medium,
    Large,
    Customize,
}

impl SizeOption {
    fn to_size(self) -> SpaceSize {
        match self {
            SizeOption::Small => SpaceSize::Small,
            SizeOption::Medium => SpaceSize::Medium,
            SizeOption::Large => SpaceSize::Large,
            SizeOption::Customize => SpaceSize::Custom(40.),
        }
    }
}

/// Space 页交互状态（间距大小、行内换行单列开关）。
#[derive(Clone)]
pub struct PageState {
    pub size: SizeOption,
    pub single_col: bool,
}

impl Default for PageState {
    fn default() -> Self {
        Self {
            size: SizeOption::Small,
            single_col: false,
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
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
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

fn size_radio(
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
    state: &PageState,
) -> impl IntoElement {
    let options = [
        ("small", SizeOption::Small),
        ("medium", SizeOption::Medium),
        ("large", SizeOption::Large),
        ("customize (40px)", SizeOption::Customize),
    ];
    let option_count = options.len();
    div().flex().items_center().flex_wrap().gap(px(8.)).children(
        options.into_iter().enumerate().map(|(index, (label, size))| {
            let on_click = cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
                view.space_state.size = size;
                cx.notify();
            });
            radio_button(
                ("space-size-radio", index),
                label,
                state.size == size,
                index == 0,
                index == option_count - 1,
                on_click,
                token,
            )
        }),
    )
}

fn mini_card(title: &'static str, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    div()
        .flex()
        .flex_col()
        .w_full()
        .rounded(px(t.map.border_radius_lg as f32))
        .border_1()
        .border_color(t.map.color_border.to_hsla())
        .bg(t.map.color_bg_container.to_hsla())
        .overflow_hidden()
        .child(
            div()
                .px(px(12.))
                .py(px(8.))
                .border_b_1()
                .border_color(t.map.color_border.to_hsla())
                .text_size(px(t.map.font_size as f32))
                .font_weight(FontWeight(600.))
                .text_color(t.map.color_text.to_hsla())
                .child(title),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .p(px(12.))
                .text_size(px(t.map.font_size as f32))
                .line_height(relative(t.map.line_height as f32))
                .text_color(t.map.color_text.to_hsla())
                .child("Card content")
                .child("Card content"),
        )
}

fn basic_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    Space::new()
        .theme(token.clone())
        .child(Button::new("Primary").primary())
        .child(Button::new("Default"))
        .child(Button::new("Dashed").dashed())
        .child(Button::new("Link").link())
}

fn vertical_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    Space::new()
        .vertical()
        .size(SpaceSize::Medium)
        .w_full()
        .theme(token.clone())
        .child(mini_card("Card", token))
        .child(mini_card("Card", token))
        .child(mini_card("Card", token))
}

fn size_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let buttons = Space::new()
        .size(state.size.to_size())
        .theme(token.clone())
        .child(Button::new("Primary").primary())
        .child(Button::new("Default"))
        .child(Button::new("Dashed").dashed())
        .child(Button::new("Link").link());

    let wrap_buttons = Space::new()
        .wrap()
        .size((SpaceSize::Custom(8.), SpaceSize::Custom(16.)))
        .w_full()
        .theme(token.clone())
        .children((0..20).map(|index| {
            Button::new("Button")
                .key(format!("space-size-wrap-btn-{index}"))
        }));

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(size_radio(cx, token, state))
        .child(buttons)
        .child(wrap_buttons)
}

fn align_box(label: &'static str, align: SpaceAlign, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let border = t.map.color_primary.to_hsla();
    let mock_bg = Rgba::from_bytes(0x96, 0x96, 0x96, 0x33).to_hsla();
    div()
        .m(px(4.))
        .p(px(4.))
        .border_1()
        .border_color(border)
        .child(
            Space::new()
                .align(align)
                .theme(token.clone())
                .child(label)
                .child(
                    Button::new("Primary")
                        .primary()
                        .key(format!("space-align-btn-{label}")),
                )
                .child(
                    div()
                        .px(px(16.))
                        .py(px(32.))
                        .bg(mock_bg)
                        .text_size(px(t.map.font_size as f32))
                        .text_color(t.map.color_text.to_hsla())
                        .child("Block"),
                ),
        )
}

fn align_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .items_start()
        .gap(px(4.))
        .text_size(px(token.map.font_size as f32))
        .text_color(token.map.color_text.to_hsla())
        .child(align_box("center", SpaceAlign::Center, token))
        .child(align_box("start", SpaceAlign::Start, token))
        .child(align_box("end", SpaceAlign::End, token))
        .child(align_box("baseline", SpaceAlign::Baseline, token))
        .child(align_box("stretch", SpaceAlign::Stretch, token))
}

fn wrap_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    Space::new()
        .wrap()
        .size((SpaceSize::Custom(8.), SpaceSize::Custom(16.)))
        .w_full()
        .theme(token.clone())
        .children((0..20).map(|index| {
            Button::new("Button").key(format!("space-wrap-btn-{index}"))
        }))
}

fn separator_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    let links = Space::new()
        .separator_with(|| Divider::new().vertical())
        .theme(token.clone())
        .child(Link::new("Link 1").theme(token.clone()))
        .child(Link::new("Link 2").theme(token.clone()))
        .child(Link::new("Link 3").theme(token.clone()));

    let text_separator = Space::new()
        .separator("|")
        .size(SpaceSize::Medium)
        .theme(token.clone())
        .child(Link::new("Ant Design").theme(token.clone()))
        .child(Link::new("Github").theme(token.clone()))
        .child(Link::new("Ant Design Pro").theme(token.clone()));

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .text_size(px(token.map.font_size as f32))
        .text_color(token.map.color_text.to_hsla())
        .child(links)
        .child(text_separator)
}

fn gap_in_line_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let width = if state.single_col { 307. } else { 310. };
    let on_toggle = cx.listener(
        |view: &mut DemoView, _: &ClickEvent, _window, cx| {
            view.space_state.single_col = !view.space_state.single_col;
            cx.notify();
        },
    );

    let red = Rgba::from_bytes(0xff, 0x00, 0x00, 0xff).to_hsla();
    let blue = Rgba::from_bytes(0x00, 0x00, 0xff, 0xff).to_hsla();
    let green = Rgba::from_bytes(0x00, 0x80, 0x00, 0xff).to_hsla();

    let boxes = (0..4).map(|_| div().w(px(150.)).h(px(100.)).bg(red));

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            Button::new(if state.single_col {
                "Single column: on"
            } else {
                "Single column: off"
            })
            .on_click(on_toggle),
        )
        .child(
            div().p(px(4.)).border_1().border_color(green).child(
                Space::new()
                    .wrap()
                    .size((SpaceSize::Custom(8.), SpaceSize::Custom(8.)))
                    .w(px(width))
                    .bg(blue)
                    .theme(token.clone())
                    .children(boxes),
            ),
        )
}

pub fn page(
    token: &Arc<GlobalToken>,
    state: &PageState,
    cx: &mut Context<DemoView>,
) -> impl IntoElement {
    rsx! {
        <div class="flex flex-col gap-[24px] p-[32px] w-full">
            <div class="flex flex-col gap-[8px]">
                <div class="text-[28px] font-bold">{"Space 间距"}</div>
                <div class="text-[14px]">
                    {"设置组件之间的间距，支持水平 / 垂直排列、预设与自定义间距、对齐方式、自动换行与分隔符。"}
                </div>
            </div>

            {demo_section(
                "基础用法",
                "相邻组件水平间距，默认使用 small（paddingXS）间距并垂直居中对齐。",
                basic_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "垂直间距",
                "使用 vertical 或 orientation 设置为垂直排列，size 设置间距大小。",
                vertical_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "间距大小",
                "通过 size 设置 small / medium / large 预设或自定义像素值，也支持 [水平, 垂直] 双轴间距。",
                size_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "对齐方式",
                "通过 align 设置交叉轴对齐：start / end / center / baseline / stretch。",
                align_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "自动换行",
                "设置 wrap 后子元素自动换行，gap 同时作用于行间距与列间距。",
                wrap_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "分隔符",
                "通过 separator 设置分隔符，支持文本与任意元素（通过 separator_with 传入元素工厂）；split 为兼容旧版别名。",
                separator_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "行内换行间距",
                "size 传入 [8, 8] 并开启 wrap，容器宽度变化时子元素按间距自动换行。",
                gap_in_line_preview(state, cx, token),
                token,
            ).into_any_element()}
        </div>
    }
}
