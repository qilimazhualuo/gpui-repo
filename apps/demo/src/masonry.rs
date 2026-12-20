//! Masonry 瀑布流页：对齐 antd 官方示例
//! （基础用法 / 响应式 / 图片 / 动态更新 / 持续更新 / 自定义样式）。

use std::sync::Arc;

use antd::theme::{GlobalToken, Rgba};
use antd::{
    Button, Masonry, MasonryColumns, MasonryGutter, MasonryItem, MasonryLayoutItem, Responsive,
    Screens,
};
use antd_icons::CloseOutlined;
use gpui::prelude::*;
use gpui::{
    div, linear_color_stop, linear_gradient, px, ClickEvent, Context, Div, FontWeight,
    IntoElement, SharedString, Window,
};
use gpui_rsx::rsx;

use crate::{card, section_title, DemoView};

/// 动态更新示例中的条目状态。
#[derive(Clone)]
pub struct DynamicItem {
    pub key: usize,
    pub height: f32,
    pub column: Option<usize>,
}

/// 持续更新示例中的条目状态。
#[derive(Clone)]
pub struct FreshItem {
    pub key: usize,
    pub height: f32,
}

/// Masonry 页交互状态（动态条目列表、持续更新高度状态）。
#[derive(Clone)]
pub struct PageState {
    pub dynamic_items: Vec<DynamicItem>,
    pub next_key: usize,
    pub fresh_items: Vec<FreshItem>,
    pub fresh_tick: usize,
}

impl Default for PageState {
    fn default() -> Self {
        let dynamic_heights = [
            150., 50., 90., 70., 110., 150., 130., 80., 50., 90., 100., 150., 70., 50., 80.,
        ];
        let dynamic_items = dynamic_heights
            .into_iter()
            .enumerate()
            .map(|(index, height)| DynamicItem {
                key: index,
                height,
                column: Some(index % 4),
            })
            .collect();
        let fresh_heights = [
            150., 50., 90., 70., 110., 150., 130., 80., 50., 90., 100., 150., 60., 50., 80.,
        ];
        let fresh_items = fresh_heights
            .into_iter()
            .enumerate()
            .map(|(index, height)| FreshItem {
                key: index,
                height,
            })
            .collect();
        Self {
            next_key: dynamic_heights.len(),
            dynamic_items,
            fresh_items,
            fresh_tick: 0,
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

fn status_caption(text: String, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    div()
        .px(px(10.))
        .py(px(6.))
        .rounded(px(t.map.border_radius_sm as f32))
        .bg(t.map.color_fill_secondary.to_hsla())
        .text_size(px(12.))
        .text_color(t.map.color_text.to_hsla())
        .child(text)
}

fn section_stack(gap: f32, children: impl IntoIterator<Item = impl IntoElement>) -> impl IntoElement {
    div().flex().flex_col().gap(px(gap)).children(children)
}

/// 仿 antd Card（small）的基础容器样式：默认填充、边框、圆角与文字颜色。
fn card_base(token: &Arc<GlobalToken>) -> Div {
    let t = token;
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .bg(t.map.color_bg_container.to_hsla())
        .text_color(t.map.color_text.to_hsla())
        .text_size(px(t.map.font_size as f32))
        .border_1()
        .border_color(t.map.color_border_secondary.to_hsla())
        .rounded(px(t.map.border_radius_lg as f32))
        .overflow_hidden()
}

fn special_card(token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let cover_start = Rgba::parse("#1677ff").unwrap();
    let cover_end = Rgba::parse("#b37feb").unwrap();
    let white = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff);

    let cover = div()
        .w_full()
        .h(px(72.))
        .relative()
        .bg(linear_gradient(
            135.,
            linear_color_stop(cover_start.to_hsla(), 0.),
            linear_color_stop(cover_end.to_hsla(), 1.),
        ))
        .child(
            div()
                .absolute()
                .right(px(-16.))
                .top(px(-16.))
                .size(px(76.))
                .rounded(px(999.))
                .bg(Rgba::from_bytes(0xff, 0xff, 0xff, 0x33).to_hsla()),
        )
        .child(
            div()
                .absolute()
                .left(px(10.))
                .bottom(px(8.))
                .px(px(8.))
                .py(px(2.))
                .rounded(px(999.))
                .bg(Rgba::from_bytes(0, 0, 0, 0x40).to_hsla())
                .text_size(px(11.))
                .text_color(white.to_hsla())
                .child("Cover"),
        );

    let body = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .p(px(12.))
        .child(
            div()
                .text_size(px(t.map.font_size as f32))
                .font_weight(FontWeight(600.))
                .child("I'm Special"),
        )
        .child(
            div()
                .text_size(px(t.map.font_size_sm as f32))
                .text_color(t.map.color_text_secondary.to_hsla())
                .child("Let's have a meal"),
        );

    card_base(token)
        .w_full()
        .items_start()
        .justify_start()
        .child(cover)
        .child(body)
}

fn numbered_card<L: Into<SharedString>>(label: L, token: &Arc<GlobalToken>) -> Div {
    card_base(token).size_full().child(label.into())
}

fn basic_demo(token: &Arc<GlobalToken>) -> impl IntoElement {
    const HEIGHTS: [f32; 15] = [
        150., 50., 90., 70., 110., 150., 130., 80., 50., 90., 100., 150., 60., 50., 80.,
    ];
    let items: Vec<MasonryItem> = HEIGHTS
        .into_iter()
        .enumerate()
        .map(|(index, height)| {
            if index == 4 {
                MasonryItem::new(special_card(token)).key(format!("item-{index}"))
            } else {
                MasonryItem::new(numbered_card(format!("{}", index + 1), token))
                    .key(format!("item-{index}"))
                    .height(height)
            }
        })
        .collect();

    Masonry::new().columns(4).gutter(16).items(items)
}

fn responsive_demo(viewport_width: f32, token: &Arc<GlobalToken>) -> impl IntoElement {
    const HEIGHTS: [f32; 15] = [
        120., 55., 85., 160., 95., 140., 75., 110., 65., 130., 90., 145., 55., 100., 80.,
    ];
    let columns = MasonryColumns::from(
        Responsive::new()
            .xs(1usize)
            .sm(2usize)
            .md(3usize)
            .lg(4usize),
    );
    let gutter = MasonryGutter::from(
        Responsive::new()
            .xs(8.)
            .sm(12.)
            .md(16.),
    );
    let screens = Screens::from_width(viewport_width, token.as_ref());
    let resolved_columns = columns.resolve(viewport_width, token.as_ref());
    let (gutter_h, gutter_v) = gutter.resolve(viewport_width, token.as_ref());

    let items: Vec<MasonryItem> = HEIGHTS
        .into_iter()
        .enumerate()
        .map(|(index, height)| {
            MasonryItem::new(numbered_card(format!("{}", index + 1), token))
                .key(format!("item-{index}"))
                .height(height)
        })
        .collect();

    let info = format!(
        "当前视口 {:.0}px · breakpoint = {} · columns = {} · gutter = ({:.0}, {:.0})",
        viewport_width,
        screens.current().as_str(),
        resolved_columns,
        gutter_h,
        gutter_v
    );

    section_stack(
        12.,
        [
            status_caption(info, token).into_any_element(),
            Masonry::new()
                .columns(columns)
                .gutter(gutter)
                .items(items)
                .into_any_element(),
        ],
    )
}

const IMAGE_GRADIENTS: [(&str, &str); 8] = [
    ("#1677ff", "#91caff"),
    ("#722ed1", "#d3adf7"),
    ("#13c2c2", "#87e8de"),
    ("#eb2f96", "#ffadd2"),
    ("#fa8c16", "#ffd591"),
    ("#52c41a", "#b7eb8f"),
    ("#2f54eb", "#adc6ff"),
    ("#fa541c", "#ffbb96"),
];

fn image_card(index: usize, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token;
    let (start, end) = IMAGE_GRADIENTS[index % IMAGE_GRADIENTS.len()];
    let start = Rgba::parse(start).unwrap();
    let end = Rgba::parse(end).unwrap();
    let white = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff);

    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .rounded(px(t.map.border_radius_lg as f32))
        .bg(linear_gradient(
            135.,
            linear_color_stop(start.to_hsla(), 0.),
            linear_color_stop(end.to_hsla(), 1.),
        ))
        .child(
            div()
                .absolute()
                .right(px(-20.))
                .top(px(-20.))
                .size(px(96.))
                .rounded(px(999.))
                .bg(Rgba::from_bytes(0xff, 0xff, 0xff, 0x2e).to_hsla()),
        )
        .child(
            div()
                .absolute()
                .left(px(12.))
                .right(px(12.))
                .bottom(px(10.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .text_color(white.to_hsla())
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight(600.))
                        .child(format!("Image #{}", index + 1)),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(Rgba::from_bytes(0xff, 0xff, 0xff, 0xcc).to_hsla())
                        .child("sample cover"),
                ),
        )
}

fn image_demo(token: &Arc<GlobalToken>) -> impl IntoElement {
    const HEIGHTS: [f32; 16] = [
        180., 120., 220., 140., 160., 100., 200., 130., 170., 110., 150., 190., 120., 140., 210.,
        160.,
    ];
    let items: Vec<MasonryItem> = HEIGHTS
        .into_iter()
        .enumerate()
        .map(|(index, height)| {
            MasonryItem::new(image_card(index, token))
                .key(format!("image-{index}"))
                .height(height)
        })
        .collect();

    Masonry::new().columns(4).gutter(16).items(items)
}

fn dynamic_demo(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    let items: Vec<MasonryItem> = state
        .dynamic_items
        .iter()
        .map(|item| {
            let key = item.key;
            let on_remove = cx.listener(
                move |view: &mut DemoView,
                      _: &ClickEvent,
                      _: &mut Window,
                      cx: &mut Context<DemoView>| {
                    view.masonry_state
                        .dynamic_items
                        .retain(|entry| entry.key != key);
                    cx.notify();
                },
            );
            let remove_button = div()
                .id(("masonry-remove", key))
                .absolute()
                .top(px(8.))
                .right(px(8.))
                .size(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .bg(t.map.color_fill_secondary.to_hsla())
                .hover({
                    let hover_bg = t.map.color_fill.to_hsla();
                    move |style| style.bg(hover_bg)
                })
                .cursor_pointer()
                .on_click(on_remove)
                .child(
                    CloseOutlined::new()
                        .size(px(12.))
                        .text_color(t.map.color_text_secondary.to_hsla()),
                );

            let card = card_base(token)
                .size_full()
                .relative()
                .child(format!("{}", item.key + 1))
                .child(remove_button);

            let mut masonry_item = MasonryItem::new(card)
                .key(item.key.to_string())
                .height(item.height);
            if let Some(column) = item.column {
                masonry_item = masonry_item.column(column);
            }
            masonry_item
        })
        .collect();

    let on_layout_change = cx.listener(
        |view: &mut DemoView,
         layout: &[MasonryLayoutItem],
         _: &mut Window,
         cx: &mut Context<DemoView>| {
            let mut changed = false;
            for item in &mut view.masonry_state.dynamic_items {
                let key = item.key.to_string();
                if let Some(placement) = layout.iter().find(|entry| entry.key.as_ref() == key) {
                    if item.column != Some(placement.column) {
                        item.column = Some(placement.column);
                        changed = true;
                    }
                }
            }
            if changed {
                cx.notify();
            }
        },
    );

    let on_add = cx.listener(
        |view: &mut DemoView,
              _: &ClickEvent,
              _: &mut Window,
              cx: &mut Context<DemoView>| {
            let key = view.masonry_state.next_key;
            view.masonry_state.next_key += 1;
            let height = 50. + ((key * 37 + 17) % 101) as f32;
            view.masonry_state.dynamic_items.push(DynamicItem {
                key,
                height,
                column: None,
            });
            cx.notify();
        },
    );

    section_stack(
        16.,
        [
            Masonry::new()
                .columns(4)
                .gutter(16)
                .items(items)
                .on_layout_change(on_layout_change)
                .into_any_element(),
            Button::new("Add Item")
                .block()
                .on_click(on_add)
                .into_any_element(),
        ],
    )
}

fn fresh_demo(
    state: &PageState,
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let items: Vec<MasonryItem> = state
        .fresh_items
        .iter()
        .map(|item| {
            let key = item.key;
            let height = item.height;
            let on_click = cx.listener(
                move |view: &mut DemoView,
                      _: &ClickEvent,
                      _: &mut Window,
                      cx: &mut Context<DemoView>| {
                    let tick = (view.masonry_state.fresh_tick + 1) % 997;
                    view.masonry_state.fresh_tick = tick;
                    if let Some(target) = view
                        .masonry_state
                        .fresh_items
                        .iter_mut()
                        .find(|entry| entry.key == key)
                    {
                        target.height = 50. + (((key * 37 + tick * 53) % 101) as f32);
                    }
                    cx.notify();
                },
            );

            let card = card_base(token)
                .id(("masonry-fresh", key))
                .w_full()
                .h(px(height))
                .cursor_pointer()
                .on_click(on_click)
                .child(format!("{} - Click", key + 1));

            // 不传高度：由内容自然高度驱动瀑布流自动测量并重新排布。
            MasonryItem::new(card).key(key.to_string())
        })
        .collect();

    Masonry::new()
        .fresh(true)
        .columns(4)
        .gutter(16)
        .items(items)
}

fn style_card<L: Into<SharedString>>(
    label: L,
    height: f32,
    accent: Rgba,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    card_base(token)
        .w_full()
        .h(px(height))
        .bg(t.map.color_bg_container.to_hsla())
        .border_color(accent.to_hsla())
        .rounded(px(12.))
        .text_color(t.map.color_text.to_hsla())
        .child(label.into())
}

fn style_demo(token: &Arc<GlobalToken>) -> impl IntoElement {
    const HEIGHTS: [f32; 8] = [120., 80., 100., 60., 140., 90., 110., 70.];
    let t = token.clone();
    let primary = t.map.color_primary;
    let success = t.map.color_success;

    let items_a: Vec<MasonryItem> = HEIGHTS
        .into_iter()
        .enumerate()
        .map(|(index, height)| {
            MasonryItem::new(style_card(
                format!("{}", index + 1),
                height,
                primary,
                token,
            ))
            .key(format!("style-a-{index}"))
            .height(height)
        })
        .collect();
    let items_b: Vec<MasonryItem> = HEIGHTS
        .into_iter()
        .take(6)
        .enumerate()
        .map(|(index, height)| {
            MasonryItem::new(style_card(
                format!("{}", index + 1),
                height,
                success,
                token,
            ))
            .key(format!("style-b-{index}"))
            .height(height)
        })
        .collect();

    let first = Masonry::new()
        .instance_key("style-a")
        .columns(4)
        .gutter(16)
        .items(items_a)
        .p(px(16.))
        .rounded(px(8.))
        .border_1()
        .border_color(primary.to_hsla())
        .bg(t.map.color_primary_bg.to_hsla());

    let second = Masonry::new()
        .instance_key("style-b")
        .columns(3)
        .gutter(12)
        .items(items_b)
        .p(px(20.))
        .rounded(px(12.))
        .border_1()
        .border_color(success.to_hsla())
        .bg(t.map.color_success_bg.to_hsla());

    section_stack(
        24.,
        [
            section_stack(
                8.,
                [
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight(600.))
                        .text_color(t.map.color_text.to_hsla())
                        .child("Styled 根容器 + 自定义卡片样式（4 列 / gutter 16）")
                        .into_any_element(),
                    caption(
                        "根容器使用 Styled 的 p / rounded / border / bg，条目卡片自定义边框色与圆角。",
                        token,
                    )
                    .into_any_element(),
                    first.into_any_element(),
                ],
            )
            .into_any_element(),
            section_stack(
                8.,
                [
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight(600.))
                        .text_color(t.map.color_text.to_hsla())
                        .child("不同列数与间距（3 列 / gutter 12）")
                        .into_any_element(),
                    caption(
                        "同一组高度数据在 3 列布局下按最短列优先重新排列，切换主题时跟随全局 Token。",
                        token,
                    )
                    .into_any_element(),
                    second.into_any_element(),
                ],
            )
            .into_any_element(),
        ],
    )
}

pub fn page(
    token: &Arc<GlobalToken>,
    state: &PageState,
    viewport_width: f32,
    cx: &mut Context<DemoView>,
) -> impl IntoElement {
    let t = token.clone();
    let desc = "瀑布流布局组件，用于展示不同高度的内容：按最短列自动排布，支持列数 / 间距响应式、手动指定列、显式高度与内容自适应测量、布局回调。";

    div()
        .flex()
        .flex_col()
        .gap(px(24.))
        .p(px(32.))
        .w_full()
        .text_color(t.map.color_text.to_hsla())
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(px(28.))
                        .font_weight(FontWeight(700.))
                        .child("Masonry 瀑布流"),
                )
                .child(div().text_size(px(14.)).child(desc)),
        )
        .child(demo_section(
            "基础用法",
            "最简单的用法：columns={4}、gutter={16}，不同高度的卡片按最短列优先排列；其中一个条目使用自定义内容（Cover + Meta）。",
            basic_demo(token),
            token,
        ))
        .child(demo_section(
            "响应式",
            "columns={{ xs: 1, sm: 2, md: 3, lg: 4 }}、gutter={{ xs: 8, sm: 12, md: 16 }}，随视口宽度切换列数与间距。",
            responsive_demo(viewport_width, token),
            token,
        ))
        .child(demo_section(
            "图片",
            "模拟不同宽高比的图片卡片：条目使用显式高度，列宽自动均分，图片占满卡片宽度。",
            image_demo(token),
            token,
        ))
        .child(demo_section(
            "动态更新",
            "条目支持手动指定列；布局变化时通过 onLayoutChange 回写 key 与 column。点击卡片右上角图标删除条目，点击 Add Item 新增条目。",
            dynamic_demo(state, cx, token),
            token,
        ))
        .child(demo_section(
            "持续更新",
            "条目未设置显式高度时按内容自然高度渲染并自动测量；点击卡片随机改变高度（fresh），瀑布流自动重新排布。",
            fresh_demo(state, cx, token),
            token,
        ))
        .child(demo_section(
            "自定义样式",
            "通过 Styled（padding / border / rounded / bg）自定义瀑布流根容器，通过条目内容自定义卡片样式。",
            style_demo(token),
            token,
        ))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .text_size(px(12.))
                .text_color(t.map.color_text_tertiary.to_hsla())
                .child(format!(
                    "当前视口宽度 {:.0}px · 列数响应式断点复用 Grid token（screenSm = {:.0}px 起）",
                    viewport_width, t.alias.screen_sm_min
                ))
                .child(
                    "布局算法：compute_masonry_positions（最短列优先 / 手动列钳制 / 总高度 = 最高列 - verticalGutter）",
                ),
        )
}
