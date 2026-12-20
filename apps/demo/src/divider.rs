//! Divider 分割线页：对齐 antd 官方示例
//! （水平 / 带文字 / 间距大小 / 正文样式 / 垂直 / 变体 / 组件 Token）。

use std::sync::Arc;

use antd::theme::{DividerToken, GlobalToken};
use antd::{Divider, DividerSize, DividerVariant};
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::rsx;

use crate::{card, section_title};

const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed nonne merninisti licere mihi ista probare, quae sunt a te dicta? Refert tamen, quo modo.";

fn paragraph(text: &'static str, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    div()
        .text_size(px(t.map.font_size as f32))
        .line_height(relative(t.map.line_height as f32))
        .text_color(t.map.color_text.to_hsla())
        .child(text)
}

fn link_text(text: &'static str, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    div()
        .text_size(px(t.map.font_size as f32))
        .text_color(t.map.color_link.to_hsla())
        .child(text)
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

pub fn page(token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let text_color = t.map.color_text.to_hsla();

    let custom_token = DividerToken {
        text_padding_inline: 2.,
        orientation_margin: 0.2,
        vertical_margin_inline: 16.,
    };

    rsx! {
        <div class="flex flex-col gap-[24px] p-[32px] w-full">
            <div class="flex flex-col gap-[8px]">
                <div class="text-[28px] font-bold">{"Divider 分割线"}</div>
                <div class="text-[14px]">
                    {"区隔内容的分割线，支持水平 / 垂直、标题位置、间距尺寸、plain 样式与 solid / dashed / dotted 变体。"}
                </div>
            </div>

            {demo_section(
                "水平分割线",
                "Divider 默认为水平方向，不带文字时展示一条横向分割线；dashed 可切换为虚线。",
                div()
                    .flex()
                    .flex_col()
                    .text_color(text_color)
                    .child(paragraph(LOREM, token))
                    .child(Divider::new())
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().dashed())
                    .child(paragraph(LOREM, token)),
                token,
            ).into_any_element()}

            {demo_section(
                "带文字的分割线",
                "通过 text 设置标题；titlePlacement 支持 start / center / end，orientationMargin 设置文字与最近边缘的间距。",
                div()
                    .flex()
                    .flex_col()
                    .text_color(text_color)
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().text("Text"))
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().text("Left Text").start())
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().text("Right Text").end())
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().text("Left Text margin with 0").start().orientation_margin(0.))
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().text("Right Text margin with 50px").end().orientation_margin(50.))
                    .child(paragraph(LOREM, token)),
                token,
            ).into_any_element()}

            {demo_section(
                "设置分割线的间距大小",
                "通过 size 设置 small / medium / large 三种间距尺寸（仅水平方向生效）。",
                div()
                    .flex()
                    .flex_col()
                    .text_color(text_color)
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().size(DividerSize::Small))
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().size(DividerSize::Medium))
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().size(DividerSize::Large))
                    .child(paragraph(LOREM, token)),
                token,
            ).into_any_element()}

            {demo_section(
                "分割文字使用正文样式",
                "通过 plain 设置标题为正文字号、字重与颜色。",
                div()
                    .flex()
                    .flex_col()
                    .text_color(text_color)
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().text("Text").plain())
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().text("Left Text").start().plain())
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().text("Right Text").end().plain())
                    .child(paragraph(LOREM, token)),
                token,
            ).into_any_element()}

            {demo_section(
                "垂直分割线",
                "使用 orientation 为 vertical 或 vertical 简写创建垂直分割线，可用于行内文本与链接之间。",
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .text_size(px(t.map.font_size as f32))
                    .text_color(text_color)
                    .child(div().child("Text"))
                    .child(Divider::new().vertical())
                    .child(link_text("Link", token))
                    .child(Divider::new().orientation(antd::DividerOrientation::Vertical))
                    .child(link_text("Link", token))
                    .child(Divider::new().vertical().dotted())
                    .child(link_text("Link", token)),
                token,
            ).into_any_element()}

            {demo_section(
                "变体",
                "Divider 默认为 solid，可通过 variant 或 dashed / dotted 简写切换为虚线或点线。",
                div()
                    .flex()
                    .flex_col()
                    .text_color(text_color)
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().text("Solid").variant(DividerVariant::Solid))
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().text("Dotted").variant(DividerVariant::Dotted))
                    .child(paragraph(LOREM, token))
                    .child(Divider::new().text("Dashed").variant(DividerVariant::Dashed))
                    .child(paragraph(LOREM, token)),
                token,
            ).into_any_element()}

            {demo_section(
                "组件 Token",
                "通过 DividerToken 覆盖 textPaddingInline、orientationMargin 与 verticalMarginInline。",
                div()
                    .flex()
                    .flex_col()
                    .text_color(text_color)
                    .child(paragraph(LOREM, token))
                    .child(
                        Divider::new()
                            .text("Custom Token")
                            .start()
                            .component_token(custom_token.clone()),
                    )
                    .child(paragraph(LOREM, token))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .child(div().child("Text"))
                            .child(Divider::new().vertical().component_token(custom_token))
                            .child(div().child("Text")),
                    )
                    .child(paragraph(LOREM, token)),
                token,
            ).into_any_element()}
        </div>
    }
}
