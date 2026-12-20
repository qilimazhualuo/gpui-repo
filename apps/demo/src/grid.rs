//! Grid 栅格布局页：对齐 antd 官方示例
//! （基础栅格 / 间隔 / 偏移 / 排序 / 排版 / 对齐 / 顺序 / Flex 填充 / 响应式）。

use std::sync::Arc;

use antd::theme::GlobalToken;
use antd::{
    Breakpoint, Col, ColSize, Responsive, Row, RowAlign, RowJustify, Screens,
};
use gpui::prelude::*;
use gpui::{div, px, FontWeight, IntoElement, SharedString};
use gpui_rsx::rsx;

use crate::{card, section_title};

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

fn caption(text: &'static str, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    div()
        .text_size(px(12.))
        .text_color(t.map.color_text_secondary.to_hsla())
        .child(text)
}

fn block_h(
    label: impl Into<SharedString>,
    height: f32,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    let label: SharedString = label.into();
    div()
        .flex()
        .items_center()
        .justify_center()
        .w_full()
        .h(px(height))
        .px(px(8.))
        .bg(t.map.color_primary.to_hsla())
        .text_color(t.alias.color_text_light_solid.to_hsla())
        .text_size(px(t.map.font_size as f32))
        .rounded(px(t.map.border_radius_sm as f32))
        .child(label)
}

fn block(label: impl Into<SharedString>, token: &Arc<GlobalToken>) -> impl IntoElement {
    block_h(label, 36., token)
}

fn block_fill(label: impl Into<SharedString>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let label: SharedString = label.into();
    div()
        .flex()
        .items_center()
        .justify_center()
        .w_full()
        .h_full()
        .px(px(8.))
        .bg(t.map.color_primary.to_hsla())
        .text_color(t.alias.color_text_light_solid.to_hsla())
        .text_size(px(t.map.font_size as f32))
        .rounded(px(t.map.border_radius_sm as f32))
        .child(label)
}

fn section_stack(gap: f32, children: impl IntoIterator<Item = impl IntoElement>) -> impl IntoElement {
    div().flex().flex_col().gap(px(gap)).children(children)
}

fn justify_example(
    label: &'static str,
    justify: RowJustify,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    let cols = ["col-4"; 4].into_iter().map(|label| {
        Col::new()
            .span(4)
            .px(px(4.))
            .child(block(label, token))
    });
    section_stack(
        8.,
        [
            caption(label, token).into_any_element(),
            Row::new()
                .justify(justify)
                .p(px(8.))
                .bg(t.map.color_fill_secondary.to_hsla())
                .rounded(px(t.map.border_radius_sm as f32))
                .children(cols)
                .into_any_element(),
        ],
    )
}

fn align_example(
    label: &'static str,
    align: RowAlign,
    heights: [f32; 4],
    fill: bool,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    let cols = heights.into_iter().map(|height| {
        let content = if fill {
            block_fill("col-6", token).into_any_element()
        } else {
            block_h(format!("col-6 · h={height:.0}"), height, token).into_any_element()
        };
        Col::new()
            .span(6)
            .px(px(4.))
            .child(content)
    });
    section_stack(
        8.,
        [
            caption(label, token).into_any_element(),
            Row::new()
                .align(align)
                .h(px(132.))
                .p(px(8.))
                .bg(t.map.color_fill_secondary.to_hsla())
                .rounded(px(t.map.border_radius_sm as f32))
                .children(cols)
                .into_any_element(),
        ],
    )
}

fn flex_case(
    label: &'static str,
    content: impl IntoElement,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    section_stack(
        8.,
        [
            caption(label, token).into_any_element(),
            content.into_any_element(),
        ],
    )
}

pub fn page(token: &Arc<GlobalToken>, viewport_width: f32) -> impl IntoElement {
    let t = token.clone();
    let text_color = t.map.color_text.to_hsla();

    let current = Breakpoint::from_width(viewport_width, &t);
    let screens = Screens::from_width(viewport_width, &t);
    let active_breakpoints = Breakpoint::ALL
        .iter()
        .filter(|bp| screens.matches(**bp))
        .map(|bp| bp.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let breakpoint_info = format!(
        "当前视口 {:.0}px · 当前断点 {} · 命中断点: {}",
        viewport_width,
        current.as_str(),
        active_breakpoints
    );

    // ===== 基础栅格 =====
    let basic_grid = section_stack(
        12.,
        [
            Row::new()
                .children([
                    Col::new().span(8).child(block("col-8", token)),
                    Col::new().span(8).child(block("col-8", token)),
                    Col::new().span(8).child(block("col-8", token)),
                ])
                .into_any_element(),
            Row::new()
                .children([
                    Col::new().span(12).child(block("col-12", token)),
                    Col::new().span(12).child(block("col-12", token)),
                ])
                .into_any_element(),
            Row::new()
                .children([
                    Col::new().span(6).child(block("col-6", token)),
                    Col::new().span(6).child(block("col-6", token)),
                    Col::new().span(6).child(block("col-6", token)),
                    Col::new().span(6).child(block("col-6", token)),
                ])
                .into_any_element(),
            Row::new()
                .children([Col::new().span(24).child(block("col-24", token))])
                .into_any_element(),
        ],
    );

    // ===== 栅格间隔 =====
    let gutter_grid = section_stack(
        16.,
        [
            flex_case(
                "Horizontal（gutter = 16）",
                Row::new().gutter(16.).children(
                    ["col-6"; 4]
                        .into_iter()
                        .map(|label| Col::new().span(6).child(block(label, token))),
                ),
                token,
            )
            .into_any_element(),
            flex_case(
                "Responsive（xs=8 / sm=16 / md=24 / lg=32）",
                Row::new()
                    .gutter(Responsive::new().xs(8.).sm(16.).md(24.).lg(32.))
                    .children(
                        ["col-6"; 4]
                            .into_iter()
                            .map(|label| Col::new().span(6).child(block(label, token))),
                    ),
                token,
            )
            .into_any_element(),
            flex_case(
                "Vertical（gutter = [16, 16]）",
                Row::new().gutter((16., 16.)).children(
                    (0..8).map(|_| Col::new().span(6).child(block("col-6", token))),
                ),
                token,
            )
            .into_any_element(),
        ],
    );

    // ===== 列偏移 =====
    let offset_grid = section_stack(
        12.,
        [
            Row::new()
                .children([
                    Col::new().span(8).child(block("col-8", token)),
                    Col::new()
                        .span(8)
                        .offset(8)
                        .child(block("col-8 offset-8", token)),
                ])
                .into_any_element(),
            Row::new()
                .children([
                    Col::new()
                        .span(6)
                        .offset(6)
                        .child(block("col-6 offset-6", token)),
                    Col::new().span(6).child(block("col-6", token)),
                ])
                .into_any_element(),
            Row::new()
                .children([Col::new()
                    .span(12)
                    .offset(6)
                    .child(block("col-12 offset-6", token))])
                .into_any_element(),
        ],
    );

    // ===== 栅格排序（push / pull） =====
    let sort_grid = Row::new()
        .children([
            Col::new()
                .span(18)
                .push(6)
                .child(block("col-18 push-6", token)),
            Col::new()
                .span(6)
                .pull(18)
                .child(block("col-6 pull-18", token)),
        ])
        .into_any_element();

    // ===== 排版（justify） =====
    let typesetting_grid = section_stack(
        12.,
        [
            justify_example("sub-element align left", RowJustify::Start, token)
                .into_any_element(),
            justify_example("sub-element align center", RowJustify::Center, token)
                .into_any_element(),
            justify_example("sub-element align right", RowJustify::End, token)
                .into_any_element(),
            justify_example("sub-element monospaced arrangement", RowJustify::SpaceBetween, token)
                .into_any_element(),
            justify_example("sub-element align full", RowJustify::SpaceAround, token)
                .into_any_element(),
            justify_example("sub-element align evenly", RowJustify::SpaceEvenly, token)
                .into_any_element(),
        ],
    );

    // ===== 对齐（align） =====
    let align_grid = section_stack(
        16.,
        [
            align_example("Align Top", RowAlign::Top, [40., 72., 52., 88.], false, token)
                .into_any_element(),
            align_example("Align Middle", RowAlign::Middle, [40., 72., 52., 88.], false, token)
                .into_any_element(),
            align_example("Align Bottom", RowAlign::Bottom, [40., 72., 52., 88.], false, token)
                .into_any_element(),
            align_example("Align Stretch", RowAlign::Stretch, [0.; 4], true, token)
                .into_any_element(),
        ],
    );

    // ===== 顺序（order） =====
    let order_grid = section_stack(
        16.,
        [
            flex_case(
                "Normal（order = 4, 3, 2, 1）",
                Row::new()
                    .p(px(8.))
                    .bg(t.map.color_fill_secondary.to_hsla())
                    .rounded(px(t.map.border_radius_sm as f32))
                    .children([
                        Col::new()
                            .span(6)
                            .order(4)
                            .px(px(4.))
                            .child(block("1 col-order-4", token)),
                        Col::new()
                            .span(6)
                            .order(3)
                            .px(px(4.))
                            .child(block("2 col-order-3", token)),
                        Col::new()
                            .span(6)
                            .order(2)
                            .px(px(4.))
                            .child(block("3 col-order-2", token)),
                        Col::new()
                            .span(6)
                            .order(1)
                            .px(px(4.))
                            .child(block("4 col-order-1", token)),
                    ]),
                token,
            )
            .into_any_element(),
            flex_case(
                "Responsive（xs / sm / md / lg 不同顺序）",
                Row::new()
                    .p(px(8.))
                    .bg(t.map.color_fill_secondary.to_hsla())
                    .rounded(px(t.map.border_radius_sm as f32))
                    .children([
                        Col::new()
                            .span(6)
                            .xs(ColSize::new().order(1))
                            .sm(ColSize::new().order(2))
                            .md(ColSize::new().order(3))
                            .lg(ColSize::new().order(4))
                            .px(px(4.))
                            .child(block("1 col-order-responsive", token)),
                        Col::new()
                            .span(6)
                            .xs(ColSize::new().order(2))
                            .sm(ColSize::new().order(1))
                            .md(ColSize::new().order(4))
                            .lg(ColSize::new().order(3))
                            .px(px(4.))
                            .child(block("2 col-order-responsive", token)),
                        Col::new()
                            .span(6)
                            .xs(ColSize::new().order(3))
                            .sm(ColSize::new().order(4))
                            .md(ColSize::new().order(2))
                            .lg(ColSize::new().order(1))
                            .px(px(4.))
                            .child(block("3 col-order-responsive", token)),
                        Col::new()
                            .span(6)
                            .xs(ColSize::new().order(4))
                            .sm(ColSize::new().order(3))
                            .md(ColSize::new().order(1))
                            .lg(ColSize::new().order(2))
                            .px(px(4.))
                            .child(block("4 col-order-responsive", token)),
                    ]),
                token,
            )
            .into_any_element(),
        ],
    );

    // ===== Flex 填充（Col flex） =====
    let flex_stretch_grid = section_stack(
        16.,
        [
            flex_case(
                "Percentage columns",
                Row::new().gutter(8.).children([
                    Col::new().flex(2).child(block("2 / 5", token)),
                    Col::new().flex(3).child(block("3 / 5", token)),
                ]),
                token,
            )
            .into_any_element(),
            flex_case(
                "Fill rest",
                Row::new().gutter(8.).children([
                    Col::new().flex_px(100.).child(block("100px", token)),
                    Col::new().flex_auto().child(block("Fill Rest", token)),
                ]),
                token,
            )
            .into_any_element(),
            flex_case(
                "Raw flex style",
                Row::new().gutter(8.).children([
                    Col::new()
                        .flex_custom(1., 1., px(200.))
                        .child(block("1 1 200px", token)),
                    Col::new()
                        .flex_custom(0., 1., px(300.))
                        .child(block("0 1 300px", token)),
                ]),
                token,
            )
            .into_any_element(),
            flex_case(
                "none / auto with no-wrap",
                Row::new().wrap(false).children([
                    Col::new().flex_none().child(
                        div()
                            .px(px(12.))
                            .py(px(8.))
                            .bg(t.map.color_primary.to_hsla())
                            .text_color(t.alias.color_text_light_solid.to_hsla())
                            .text_size(px(t.map.font_size as f32))
                            .rounded(px(t.map.border_radius_sm as f32))
                            .child("none"),
                    ),
                    Col::new().flex_auto().child(block("auto with no-wrap", token)),
                ]),
                token,
            )
            .into_any_element(),
        ],
    );

    // ===== 响应式 =====
    let responsive_info = div()
        .flex()
        .items_center()
        .px(px(12.))
        .py(px(8.))
        .bg(t.map.color_primary_bg.to_hsla())
        .text_color(t.map.color_primary_text.to_hsla())
        .text_size(px(t.map.font_size as f32))
        .rounded(px(t.map.border_radius_sm as f32))
        .child(breakpoint_info);

    let responsive_cols = (0..12).map(|_| {
        Col::new()
            .xs(24)
            .sm(12)
            .md(8)
            .lg(6)
            .xl(4)
            .xxl(3)
            .child(block("col", token))
    });

    let responsive_grid = section_stack(
        16.,
        [
            responsive_info.into_any_element(),
            Row::new()
                .gutter((16., 16.))
                .children(responsive_cols)
                .into_any_element(),
        ],
    );

    let more_responsive = section_stack(
        12.,
        [
            caption(
                "More responsive: span / offset / order 可组合写入 ColSize",
                token,
            )
            .into_any_element(),
            Row::new()
                .gutter((16., 16.))
                .children([
                    Col::new()
                        .span(24)
                        .md(ColSize::new().span(12).offset(6))
                        .child(block("xs: span 24 · md: span 12 offset 6", token)),
                    Col::new()
                        .span(6)
                        .xs(ColSize::new().span(24).order(2))
                        .sm(ColSize::new().span(12).order(1))
                        .md(ColSize::new().span(6).order(4))
                        .lg(ColSize::new().span(6).order(1))
                        .child(block("responsive order", token)),
                    Col::new()
                        .span(24)
                        .lg(ColSize::new().span(12))
                        .child(block("xs/md: span 24 · lg: span 12", token)),
                ])
                .into_any_element(),
        ],
    );

    rsx! {
        <div class="flex flex-col gap-[24px] p-[32px] w-full">
            <div class="flex flex-col gap-[8px]">
                <div class="text-[28px] font-bold">{"Grid 栅格布局"}</div>
                <div class="text-[14px]">
                    {"24 栅格系统：通过 Row / Col 进行栅格划分，支持 gutter 间隔、offset 偏移、push / pull、order 排序、align / justify、flex 填充与 xs~xxxl 响应式断点。"}
                </div>
            </div>

            {demo_section(
                "基础栅格",
                "从堆叠到水平排列：使用单一 Row 和 Col 组合，所有列（Col）都应放在 Row 内。",
                basic_grid,
                token,
            ).into_any_element()}

            {demo_section(
                "栅格间隔",
                "通过 Row 的 gutter 设置栅格间距，支持水平间距、响应式间距以及 [水平, 垂直] 双方向间距。",
                gutter_grid,
                token,
            ).into_any_element()}

            {demo_section(
                "列偏移",
                "通过 Col 的 offset 将列向右侧偏移指定栅格数。",
                offset_grid,
                token,
            ).into_any_element()}

            {demo_section(
                "栅格排序（Sort）",
                "通过 push / pull 相对定位改变列的位置；实际业务中更推荐使用 order。",
                sort_grid,
                token,
            ).into_any_element()}

            {demo_section(
                "排版",
                "通过 Row 的 justify 设置子元素在主轴上的排列方式。",
                typesetting_grid,
                token,
            ).into_any_element()}

            {demo_section(
                "对齐方式",
                "通过 Row 的 align 设置子元素在交叉轴上的对齐方式：top / middle / bottom / stretch。",
                align_grid,
                token,
            ).into_any_element()}

            {demo_section(
                "栅格顺序",
                "通过 Col 的 order 调整显示顺序；也支持在 xs / sm / md / lg 等断点下设置不同 order。",
                order_grid,
                token,
            ).into_any_element()}

            {demo_section(
                "Flex 填充",
                "Col 支持 flex 属性：数字、像素值、auto / none 以及自定义 grow / shrink / basis。",
                flex_stretch_grid,
                token,
            ).into_any_element()}

            {demo_section(
                "响应式布局",
                "基于视口宽度与 Token 断点（sm=576 / md=768 / lg=992 / xl=1200 / xxl=1600 / xxxl=1920）自动切换 Col 配置。",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(24.))
                    .text_color(text_color)
                    .child(responsive_grid)
                    .child(more_responsive),
                token,
            ).into_any_element()}
        </div>
    }
}
