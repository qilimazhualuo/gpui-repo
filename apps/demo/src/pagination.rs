//! Pagination 分页页：对齐 antd 官方示例
//! （基础用法 / 更多页数 / 每页条数切换 / 快速跳转 / 总数 / 简易模式 / 禁用状态 / 小尺寸 / 组件 Token）。

use std::sync::Arc;

use antd::theme::{GlobalToken, PaginationToken, Rgba};
use antd::{Pagination, PaginationAlign, PaginationSimple, PaginationSize};
use gpui::prelude::*;
use gpui::{div, px, AnyElement, Context, FontWeight, IntoElement, SharedString, Window};
use gpui_rsx::rsx;

use crate::{card, section_title, DemoView};

/// Pagination 页交互状态（回调记录与受控示例）。
#[derive(Clone)]
pub struct PageState {
    pub last_change: SharedString,
    pub last_size_change: SharedString,
    pub controlled_current: usize,
    pub controlled_page_size: usize,
}

impl Default for PageState {
    fn default() -> Self {
        Self {
            last_change: SharedString::from("（尚未触发）"),
            last_size_change: SharedString::from("（尚未触发）"),
            controlled_current: 3,
            controlled_page_size: 10,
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

fn on_change_log(
    cx: &mut Context<DemoView>,
) -> impl Fn(usize, usize, &mut Window, &mut gpui::App) + 'static {
    let view = cx.weak_entity();
    move |page, page_size, _window, cx| {
        let _ = view.update(cx, |view: &mut DemoView, cx| {
            view.pagination_state.last_change =
                SharedString::from(format!("onChange：第 {page} 页 · {page_size} 条/页"));
            cx.notify();
        });
    }
}

fn on_size_change_log(
    cx: &mut Context<DemoView>,
) -> impl Fn(usize, usize, &mut Window, &mut gpui::App) + 'static {
    let view = cx.weak_entity();
    move |current, size, _window, cx| {
        let _ = view.update(cx, |view: &mut DemoView, cx| {
            view.pagination_state.last_size_change =
                SharedString::from(format!("onShowSizeChange：current = {current} · size = {size}"));
            cx.notify();
        });
    }
}

fn total_renderer(token: &Arc<GlobalToken>) -> impl Fn(usize, (usize, usize)) -> AnyElement + 'static {
    let t = token.clone();
    move |total, range| {
        div()
            .text_color(t.map.color_text_secondary.to_hsla())
            .child(format!("第 {} - {} 条 / 共 {} 条", range.0, range.1, total))
            .into_any_element()
    }
}


fn basic_preview(cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            Pagination::new()
                .theme(token.clone())
                .instance_key("pagination-basic")
                .total(50)
                .default_current(1)
                .on_change(on_change_log(cx)),
        )
        .child(caption(
            "基础用法：total = 50，默认每页 10 条；页码、上一页 / 下一页与向前向后跳转省略项。",
            token,
        ))
}

fn more_preview(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let renderer = total_renderer(token);
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            Pagination::new()
                .theme(token.clone())
                .instance_key("pagination-more")
                .total(500)
                .show_size_changer(true)
                .show_quick_jumper(true)
                .show_total(move |total, range| renderer(total, range))
                .on_change(on_change_log(cx))
                .on_show_size_change(on_size_change_log(cx)),
        )
        .child(caption(
            "更多页数：total = 500，显示总数、每页条数切换（10 / 20 / 50 / 100 条/页）与快速跳转。",
            token,
        ))
        .child(status_caption(
            format!("{} · {}", state.last_change, state.last_size_change),
            token,
        ))
}

fn controlled_preview(cx: &mut Context<DemoView>, state: &PageState, token: &Arc<GlobalToken>) -> impl IntoElement {
    let current = state.controlled_current;
    let page_size = state.controlled_page_size;
    let prev_view = cx.weak_entity();
    let next_view = cx.weak_entity();
    let prev_page = current.saturating_sub(1).max(1);
    let next_page = (current + 1).min(5);
    let prev = move |_event: &gpui::ClickEvent, _window: &mut Window, cx: &mut gpui::App| {
        let _ = prev_view.update(cx, |view: &mut DemoView, cx| {
            view.pagination_state.controlled_current = prev_page;
            cx.notify();
        });
    };
    let next = move |_event: &gpui::ClickEvent, _window: &mut Window, cx: &mut gpui::App| {
        let _ = next_view.update(cx, |view: &mut DemoView, cx| {
            view.pagination_state.controlled_current = next_page;
            cx.notify();
        });
    };
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            Pagination::new()
                .theme(token.clone())
                .instance_key("pagination-controlled")
                .total(50)
                .current(current)
                .page_size(page_size)
                .on_change(on_change_log(cx)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    antd::Button::new("上一页")
                        .small()
                        .when(current <= 1, |button| button.disabled())
                        .on_click(prev),
                )
                .child(
                    antd::Button::new("下一页")
                        .small()
                        .when(current >= 5, |button| button.disabled())
                        .on_click(next),
                ),
        )
        .child(caption(
            "受控 current：外部按钮修改 current 后分页器同步更新，点击分页项仅触发 onChange。",
            token,
        ))
}

fn simple_preview(cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Pagination::new()
                .theme(token.clone())
                .instance_key("pagination-simple")
                .total(50)
                .simple(true)
                .on_change(on_change_log(cx)),
        )
        .child(
            Pagination::new()
                .theme(token.clone())
                .instance_key("pagination-simple-readonly")
                .total(50)
                .default_current(2)
                .simple(PaginationSimple::read_only()),
        )
        .child(caption(
            "简易模式：simple(true) 可输入页码并回车跳转；simple(PaginationSimple::read_only()) 仅展示当前页 / 总页数。",
            token,
        ))
}

fn states_preview(token: &Arc<GlobalToken>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            Pagination::new()
                .theme(token.clone())
                .instance_key("pagination-disabled")
                .total(50)
                .disabled(true)
                .show_quick_jumper(true)
                .show_size_changer(true),
        )
        .child(
            Pagination::new()
                .theme(token.clone())
                .instance_key("pagination-small")
                .total(200)
                .size(PaginationSize::Small)
                .show_size_changer(true)
                .show_quick_jumper(true),
        )
        .child(
            div().w(px(620.)).child(
                Pagination::new()
                    .theme(token.clone())
                    .instance_key("pagination-align-center")
                    .total(120)
                    .align(PaginationAlign::Center),
            ),
        )
        .child(
            div().w(px(620.)).child(
                Pagination::new()
                    .theme(token.clone())
                    .instance_key("pagination-align-end")
                    .total(120)
                    .align(PaginationAlign::End)
                    .show_less_items(true),
            ),
        )
        .child(caption(
            "disabled 禁用全部交互；size = small 使用 24px 控件；align 控制 start / center / end 对齐；showLessItems 减少展示页码。",
            token,
        ))
}

fn token_preview(cx: &mut Context<DemoView>, token: &Arc<GlobalToken>) -> impl IntoElement {
    let custom_token = PaginationToken {
        item_bg: Rgba::parse("#fff7e6").unwrap(),
        item_size: 36.,
        item_size_sm: 26.,
        item_active_bg: Rgba::parse("#fff1b8").unwrap(),
        item_link_bg: Rgba::parse("#fff7e6").unwrap(),
        item_active_color_disabled: Rgba::parse("#8c8c8c").unwrap(),
        item_active_bg_disabled: Rgba::parse("#f5f5f5").unwrap(),
        item_input_bg: Rgba::parse("#fffbe6").unwrap(),
        mini_options_size_changer_top: 0.,
        padding_inline: 10.,
        ellipsis_letter_spacing: 2.,
        ellipsis_text_indent: 0.13,
        slash_margin_inline_start: 12.,
        slash_margin_inline_end: 12.,
        mini_options_margin_inline_start: 2.,
        quick_jumper_input_width: 50.,
        mini_quick_jumper_input_width: 44.,
    };

    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            Pagination::new()
                .theme(token.clone())
                .instance_key("pagination-token")
                .total(150)
                .component_token(custom_token)
                .show_size_changer(true)
                .show_quick_jumper(true)
                .on_change(on_change_log(cx)),
        )
        .child(caption(
            "通过 PaginationToken 覆盖 itemSize、itemBg、itemActiveBg、itemInputBg、paddingInline 等组件 Token。",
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
                <div class="text-[28px] font-bold">{"Pagination 分页"}</div>
                <div class="text-[14px]">
                    {"采用分页的形式分隔长列表，每次只加载一个页面；支持受控 / 非受控当前页与每页条数、快速跳转、简易模式、禁用态、小尺寸与组件 Token。"}
                </div>
            </div>

            {demo_section(
                "基础用法",
                "基础分页，total 决定总页数，默认每页 10 条。",
                basic_preview(cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "更多页数",
                "页数较多时显示向前 / 向后跳转省略项，悬停切换为双箭头；可配合快速跳转与每页条数切换。",
                more_preview(state, cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "受控页码",
                "通过 current 受控当前页，外部按钮与 on_change 配合更新状态。",
                controlled_preview(cx, state, token),
                token,
            ).into_any_element()}

            {demo_section(
                "简易模式",
                "simple(true) 提供紧凑输入框；只读模式仅展示当前页 / 总页数。",
                simple_preview(cx, token),
                token,
            ).into_any_element()}

            {demo_section(
                "禁用、小尺寸与对齐",
                "展示 disabled、size = small、align 与 showLessItems。",
                states_preview(token),
                token,
            ).into_any_element()}

            {demo_section(
                "组件 Token",
                "通过 PaginationToken 自定义分页项尺寸、背景、内边距与输入框配色。",
                token_preview(cx, token),
                token,
            ).into_any_element()}
        </div>
    }
}
