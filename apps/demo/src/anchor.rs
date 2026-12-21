//! Anchor 锚点页：对齐 antd 官方示例
//! （基础用法 / 静态位置 / 水平锚点 / 监听变化 / 点击事件 / 固定偏移 /
//!  单链接偏移 / 自定义高亮 / 组件 Token）。

use std::sync::Arc;

use antd::theme::{AnchorToken, GlobalToken, Rgba};
use antd::{Anchor, AnchorClickEvent, AnchorItem, AnchorTarget, Button};
use gpui::prelude::*;
use gpui::{
    div, px, ClickEvent, Context, FontWeight, IntoElement, ScrollHandle, SharedString,
    StatefulInteractiveElement,
};
use gpui_rsx::rsx;

use crate::{antd_scrollbar, card, section_title, DemoView};

/// Anchor 页交互状态（各示例独立滚动句柄与回调记录）。
#[derive(Clone)]
pub struct PageState {
    pub basic_scroll: ScrollHandle,
    pub horizontal_scroll: ScrollHandle,
    pub change_scroll: ScrollHandle,
    pub click_scroll: ScrollHandle,
    pub target_offset_scroll: ScrollHandle,
    pub per_link_scroll: ScrollHandle,
    pub highlight_scroll: ScrollHandle,
    pub token_scroll: ScrollHandle,
    pub change_log: SharedString,
    pub click_log: SharedString,
    pub pin_highlight: bool,
}

impl Default for PageState {
    fn default() -> Self {
        Self {
            basic_scroll: ScrollHandle::new(),
            horizontal_scroll: ScrollHandle::new(),
            change_scroll: ScrollHandle::new(),
            click_scroll: ScrollHandle::new(),
            target_offset_scroll: ScrollHandle::new(),
            per_link_scroll: ScrollHandle::new(),
            highlight_scroll: ScrollHandle::new(),
            token_scroll: ScrollHandle::new(),
            change_log: SharedString::from("（尚未触发）"),
            click_log: SharedString::from("（尚未触发）"),
            pin_highlight: false,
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

/// 目标区域背景色：模仿 antd 官方示例的淡红 / 淡绿 / 淡蓝。
fn target_tint(index: usize) -> Rgba {
    match index % 3 {
        0 => Rgba::from_bytes(0xff, 0x00, 0x00, 0x0f),
        1 => Rgba::from_bytes(0x00, 0x80, 0x00, 0x0f),
        _ => Rgba::from_bytes(0x00, 0x00, 0xff, 0x0f),
    }
}

/// 被锚定的目标区域（对应 antd 中 `<div id="part-1">`）。
fn target_section(
    id: impl Into<SharedString>,
    label: &'static str,
    height: f32,
    index: usize,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    let id = id.into();
    AnchorTarget::new(id.clone()).child(
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(4.))
            .w_full()
            .h(px(height))
            .bg(target_tint(index).to_hsla())
            .text_size(px(t.map.font_size as f32))
            .text_color(t.map.color_text.to_hsla())
            .child(label)
            .child(
                div()
                    .text_size(px(t.map.font_size_sm as f32))
                    .text_color(t.map.color_text_secondary.to_hsla())
                    .child(format!("#{id}")),
            ),
    )
}

/// 局部滚动容器：用于演示 Anchor 的滚动定位与滚动高亮。
fn scroll_view(
    id: &'static str,
    handle: &ScrollHandle,
    height: f32,
    content: impl IntoElement,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    div()
        .relative()
        .w_full()
        .h(px(height))
        .rounded(px(t.map.border_radius_lg as f32))
        .border_1()
        .border_color(t.map.color_border.to_hsla())
        .overflow_hidden()
        .child(
            div()
                .id(id)
                .size_full()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .track_scroll(handle)
                .child(content),
        )
        .child(antd_scrollbar(handle, token).into_any_element())
}

fn three_items(prefix: &'static str, titles: [&'static str; 3]) -> Vec<AnchorItem> {
    titles
        .into_iter()
        .enumerate()
        .map(|(index, title)| {
            let href = format!("#{prefix}-part-{}", index + 1);
            AnchorItem::new(title, href, title)
        })
        .collect()
}

fn three_targets(
    prefix: &'static str,
    titles: [&'static str; 3],
    height: f32,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .children(titles.into_iter().enumerate().map(|(index, title)| {
            let id = format!("{prefix}-part-{}", index + 1);
            target_section(id, title, height, index, token).into_any_element()
        }))
}

// ======================================================================
// 各示例预览
// ======================================================================

fn basic_preview(state: &PageState, token: &Arc<GlobalToken>) -> impl IntoElement {
    let titles = ["Part 1", "Part 2", "Part 3"];
    div()
        .flex()
        .gap(px(16.))
        .w_full()
        .child(
            div().flex_1().min_w(px(0.)).child(scroll_view(
                "anchor-basic-scroll",
                &state.basic_scroll,
                240.,
                three_targets("anchor-basic", titles, 200., token),
                token,
            )),
        )
        .child(
            div().w(px(160.)).flex_shrink_0().child(
                Anchor::new()
                    .theme(token.clone())
                    .scroll_handle(&state.basic_scroll)
                    .instance_key("anchor-basic")
                    .items(three_items("anchor-basic", titles)),
            ),
        )
}

fn static_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    let titles = ["Part 1", "Part 2", "Part 3"];
    div()
        .flex()
        .items_start()
        .gap(px(32.))
        .flex_wrap()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    Anchor::new()
                        .affix(false)
                        .theme(token.clone())
                        .instance_key("anchor-static-hidden")
                        .items(three_items("anchor-static", titles)),
                )
                .child(caption(
                    "affix = false · showInkInFixed = false（不显示 ink）",
                    token,
                )),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    Anchor::new()
                        .affix(false)
                        .show_ink_in_fixed(true)
                        .theme(token.clone())
                        .instance_key("anchor-static-shown")
                        .items(three_items("anchor-static", titles)),
                )
                .child(caption(
                    "affix = false · showInkInFixed = true（点击链接可切换高亮）",
                    token,
                )),
        )
}

fn horizontal_preview(state: &PageState, token: &Arc<GlobalToken>) -> impl IntoElement {
    let titles = ["Part 1", "Part 2", "Part 3"];
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .w_full()
        .child(
            Anchor::new()
                .horizontal()
                .theme(token.clone())
                .scroll_handle(&state.horizontal_scroll)
                .instance_key("anchor-horizontal")
                .items(three_items("anchor-horizontal", titles)),
        )
        .child(scroll_view(
            "anchor-horizontal-scroll",
            &state.horizontal_scroll,
            200.,
            three_targets("anchor-horizontal", titles, 170., token),
            token,
        ))
}

fn change_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let on_change = cx.listener(move |view: &mut DemoView, link: &str, _window, cx| {
        view.anchor_state.change_log = if link.is_empty() {
            SharedString::from("（无）")
        } else {
            SharedString::from(link.to_string())
        };
        cx.notify();
    });

    let items = vec![
        AnchorItem::new("1", "#anchor-change-basic", "Basic demo"),
        AnchorItem::new("2", "#anchor-change-static", "Static demo"),
        AnchorItem::new("3", "#anchor-change-api", "API").children(vec![
            AnchorItem::new("4", "#anchor-change-props", "Anchor Props"),
            AnchorItem::new("5", "#anchor-change-link", "Link Props"),
        ]),
    ];

    let content = div().flex().flex_col().w_full().children([
        target_section("anchor-change-basic", "Basic demo", 150., 0, token).into_any_element(),
        target_section("anchor-change-static", "Static demo", 150., 1, token).into_any_element(),
        target_section("anchor-change-api", "API", 120., 2, token).into_any_element(),
        target_section("anchor-change-props", "Anchor Props", 150., 0, token).into_any_element(),
        target_section("anchor-change-link", "Link Props", 150., 1, token).into_any_element(),
    ]);

    div()
        .flex()
        .gap(px(16.))
        .w_full()
        .child(
            div().flex_1().min_w(px(0.)).child(scroll_view(
                "anchor-change-scroll",
                &state.change_scroll,
                260.,
                content,
                token,
            )),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .w(px(180.))
                .flex_shrink_0()
                .child(
                    Anchor::new()
                        .theme(token.clone())
                        .scroll_handle(&state.change_scroll)
                        .on_change(on_change)
                        .instance_key("anchor-change")
                        .items(items),
                )
                .child(status_caption(
                    format!("onChange: {}", state.change_log),
                    token,
                )),
        )
}

fn click_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let titles = ["Part 1", "Part 2", "Part 3"];
    let on_click = cx.listener(
        move |view: &mut DemoView, event: &AnchorClickEvent, _window, cx| {
            view.anchor_state.click_log = SharedString::from(format!(
                "onClick: {} ({})",
                event.link.title, event.link.href
            ));
            cx.notify();
        },
    );

    div()
        .flex()
        .gap(px(16.))
        .w_full()
        .child(
            div().flex_1().min_w(px(0.)).child(scroll_view(
                "anchor-click-scroll",
                &state.click_scroll,
                220.,
                three_targets("anchor-click", titles, 190., token),
                token,
            )),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .w(px(200.))
                .flex_shrink_0()
                .child(
                    Anchor::new()
                        .theme(token.clone())
                        .scroll_handle(&state.click_scroll)
                        .on_click(on_click)
                        .instance_key("anchor-click")
                        .items(three_items("anchor-click", titles)),
                )
                .child(status_caption(
                    format!("{}", state.click_log),
                    token,
                )),
        )
}

fn target_offset_preview(state: &PageState, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let titles = ["Part 1", "Part 2", "Part 3"];
    let scroll = div().flex_1().min_w(px(0.)).relative().child(
        div()
            .flex()
            .flex_col()
            .w_full()
            .child(scroll_view(
                "anchor-offset-scroll",
                &state.target_offset_scroll,
                240.,
                three_targets("anchor-offset", titles, 200., token),
                token,
            ))
            .child(
                div()
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .right(px(0.))
                    .h(px(36.))
                    .flex()
                    .items_center()
                    .px(px(12.))
                    .bg(t.map.color_bg_container.to_hsla())
                    .border_b_1()
                    .border_color(t.map.color_border.to_hsla())
                    .text_size(px(12.))
                    .text_color(t.map.color_text_secondary.to_hsla())
                    .child("模拟固定头部 · targetOffset = 40px"),
            ),
    );

    div()
        .flex()
        .gap(px(16.))
        .w_full()
        .child(scroll)
        .child(
            div().w(px(160.)).flex_shrink_0().child(
                Anchor::new()
                    .theme(token.clone())
                    .scroll_handle(&state.target_offset_scroll)
                    .target_offset(40.)
                    .instance_key("anchor-offset")
                    .items(three_items("anchor-offset", titles)),
            ),
        )
}

fn per_link_offset_preview(state: &PageState, token: &Arc<GlobalToken>) -> impl IntoElement {
    let items = vec![
        AnchorItem::new("part-1", "#anchor-perlink-part-1", "Part 1（偏移 0）"),
        AnchorItem::new("part-2", "#anchor-perlink-part-2", "Part 2（偏移 60）")
            .target_offset(60.),
        AnchorItem::new("part-3", "#anchor-perlink-part-3", "Part 3（偏移 120）")
            .target_offset(120.),
    ];
    let titles = ["Part 1", "Part 2", "Part 3"];

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .w_full()
        .child(caption(
            "每个链接可通过 targetOffset 单独指定滚动偏移，优先级高于 Anchor 级 targetOffset / offsetTop。",
            token,
        ))
        .child(
            div()
                .flex()
                .gap(px(16.))
                .w_full()
                .child(
                    div().flex_1().min_w(px(0.)).child(scroll_view(
                        "anchor-perlink-scroll",
                        &state.per_link_scroll,
                        220.,
                        three_targets("anchor-perlink", titles, 200., token),
                        token,
                    )),
                )
                .child(
                    div().w(px(200.)).flex_shrink_0().child(
                        Anchor::new()
                            .theme(token.clone())
                            .scroll_handle(&state.per_link_scroll)
                            .instance_key("anchor-perlink")
                            .items(items),
                    ),
                ),
        )
}

fn highlight_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let titles = ["Part 1", "Part 2", "Part 3"];
    let toggle = cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
        view.anchor_state.pin_highlight = !view.anchor_state.pin_highlight;
        cx.notify();
    });

    let anchor = Anchor::new()
        .theme(token.clone())
        .scroll_handle(&state.highlight_scroll)
        .instance_key("anchor-highlight")
        .items(three_items("anchor-highlight", titles));
    let anchor = if state.pin_highlight {
        anchor.get_current_anchor(|_| SharedString::from("#anchor-highlight-part-1"))
    } else {
        anchor.get_current_anchor(|link| SharedString::from(link))
    };

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    Button::new(if state.pin_highlight {
                        "固定高亮：Part 1"
                    } else {
                        "跟随滚动"
                    })
                    .primary()
                    .on_click(toggle),
                )
                .child(caption(
                    "getCurrentAnchor：把滚动命中的原始链接转换为展示高亮。",
                    token,
                )),
        )
        .child(
            div()
                .flex()
                .gap(px(16.))
                .w_full()
                .child(
                    div().flex_1().min_w(px(0.)).child(scroll_view(
                        "anchor-highlight-scroll",
                        &state.highlight_scroll,
                        220.,
                        three_targets("anchor-highlight", titles, 190., token),
                        token,
                    )),
                )
                .child(
                    div().w(px(160.)).flex_shrink_0().child(anchor),
                ),
        )
}

fn token_preview(state: &PageState, token: &Arc<GlobalToken>) -> impl IntoElement {
    let titles = ["Part 1", "Part 2", "Part 3"];
    let custom_token = AnchorToken {
        link_padding_block: 8.,
        link_padding_inline_start: 24.,
    };

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .w_full()
        .child(caption(
            "通过 AnchorToken 覆盖 linkPaddingBlock 与 linkPaddingInlineStart（缩进 / 间距）。",
            token,
        ))
        .child(
            div()
                .flex()
                .gap(px(16.))
                .w_full()
                .child(
                    div().flex_1().min_w(px(0.)).child(scroll_view(
                        "anchor-token-scroll",
                        &state.token_scroll,
                        220.,
                        three_targets("anchor-token", titles, 190., token),
                        token,
                    )),
                )
                .child(
                    div().w(px(180.)).flex_shrink_0().child(
                        Anchor::new()
                            .theme(token.clone())
                            .scroll_handle(&state.token_scroll)
                            .component_token(custom_token)
                            .instance_key("anchor-token")
                            .items(three_items("anchor-token", titles)),
                    ),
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
                <div class="text-[28px] font-bold">{"Anchor 锚点"}</div>
                <div class="text-[14px]">
                    {"用于跳转到页面指定位置并高亮当前锚点，支持垂直 / 水平、嵌套链接、滚动高亮、自定义高亮与组件 Token。"}
                </div>
            </div>

            {demo_section(
                "基础用法",
                "最基础的锚点导航。点击链接滚动到目标区域，滚动时根据目标位置自动高亮当前锚点（垂直方向）。",
                basic_preview(state, token),
                token,
            ).into_any_element()}

            {demo_section(
                "静态位置",
                "通过 affix = false 让锚点保持在文档流中；showInkInFixed 控制固定态是否仍显示 ink 指示条。",
                static_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "水平锚点",
                "设置 direction = AnchorDirection::Horizontal 创建水平锚点导航，底部指示条跟随高亮项。",
                horizontal_preview(state, token),
                token,
            ).into_any_element()}

            {demo_section(
                "监听锚点变化",
                "通过 onChange 监听高亮锚点变化；items 支持 children 嵌套子链接（垂直方向）。",
                change_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "点击事件",
                "通过 onClick 监听链接点击，回调接收包含 link 信息与原始点击事件的事件对象。",
                click_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "固定偏移",
                "通过 targetOffset 设置点击滚动后的目标顶部偏移，使目标区域避开固定头部（示例中模拟 40px 固定头部）。",
                target_offset_preview(state, token),
                token,
            ).into_any_element()}

            {demo_section(
                "每个链接独立偏移",
                "在 AnchorItem 上设置 targetOffset，可为不同链接指定不同的滚动偏移量。",
                per_link_offset_preview(state, token),
                token,
            ).into_any_element()}

            {demo_section(
                "自定义高亮",
                "通过 getCurrentAnchor 将默认命中的锚点转换为自定义高亮，按钮可切换跟随滚动 / 固定高亮 Part 1。",
                highlight_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "组件 Token",
                "通过 AnchorToken 覆盖链接纵向内间距与横向内间距（缩进）。",
                token_preview(state, token),
                token,
            ).into_any_element()}
        </div>
    }
}
