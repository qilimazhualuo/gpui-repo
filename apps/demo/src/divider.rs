//! Divider 分割线页：水平 / 带文字 / 对齐 / 虚线 / 垂直 / 简易样式。

use std::sync::Arc;

use antd::theme::GlobalToken;
use antd::Divider;
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::rsx;

use crate::{card, section_title};

fn paragraph(text: &'static str, token: &Arc<GlobalToken>) -> impl IntoElement {
    div()
        .text_size(px(token.map.font_size as f32))
        .text_color(token.map.color_text.to_hsla())
        .child(text)
}

pub fn page(token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let text_color = t.map.color_text.to_hsla();

    rsx! {
        <div class="flex flex-col gap-[24px] p-[32px] w-full">
            <div class="flex flex-col gap-[8px]">
                <div class="text-[28px] font-bold">{"Divider 分割线"}</div>
                <div class="text-[14px]">
                    {"区隔内容的分割线，支持水平 / 垂直、文字对齐、虚线与 plain 样式。"}
                </div>
            </div>

            {section_title("水平分割线", "最基础的用法，没有文字时展示一条横向分割线。", token).into_any_element()}
            {card(
                div()
                    .flex()
                    .flex_col()
                    .child(paragraph("A design language for background applications.", token))
                    .child(Divider::new())
                    .child(paragraph("A design language for background applications.", token))
                    .into_any_element(),
                token,
            ).into_any_element()}

            {section_title("带文字的分割线", "文字默认居中，也支持左对齐 / 右对齐与 orientationMargin。", token).into_any_element()}
            {card(
                div()
                    .flex()
                    .flex_col()
                    .child(Divider::new().text("Center Text"))
                    .child(Divider::new().text("Left Text").left())
                    .child(Divider::new().text("Right Text").right())
                    .child(Divider::new().text("Left Text with 0 orientationMargin").left().orientation_margin(0.))
                    .child(Divider::new().text("Right Text with 50px orientationMargin").right().orientation_margin(50.))
                    .child(Divider::new().text("Plain Text").plain())
                    .child(Divider::new().text("Left Plain Text").left().plain())
                    .into_any_element(),
                token,
            ).into_any_element()}

            {section_title("虚线分割线", "通过 dashed 设置虚线样式。", token).into_any_element()}
            {card(
                div()
                    .flex()
                    .flex_col()
                    .child(Divider::new().dashed())
                    .child(Divider::new().text("Dashed with text").dashed())
                    .child(paragraph("A design language for background applications.", token))
                    .into_any_element(),
                token,
            ).into_any_element()}

            {section_title("垂直分割线", "在行内使用 vertical 分隔文本。", token).into_any_element()}
            {card(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .text_size(px(t.map.font_size as f32))
                    .text_color(text_color)
                    .child(div().child("Link"))
                    .child(Divider::new().vertical().theme(token.clone()))
                    .child(div().child("Link"))
                    .child(Divider::new().vertical().theme(token.clone()))
                    .child(div().child("Link"))
                    .child(Divider::new().vertical().dashed().theme(token.clone()))
                    .child(div().child("Dashed"))
                    .into_any_element(),
                token,
            ).into_any_element()}
        </div>
    }
}
