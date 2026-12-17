//! Button 按钮页：对齐 antd 官方文档全部示例
//! （类型 / 颜色与变体 / 图标 / 图标位置 / 尺寸 / 禁用 / 加载 / 组合 / 幽灵 / 危险 / Block / 渐变 / 汉字空格）。

use std::sync::Arc;
use std::time::Duration;

use antd::theme::{self, Algorithm, GlobalToken, Rgba, SeedTokenPatch, ThemeConfig, TokenPatch};
use antd::{
    Button, ButtonColor, ButtonIconPosition, ButtonShape, ButtonSize, ButtonVariant,
};
use antd_icons::{
    AntDesignOutlined, DownOutlined, DownloadOutlined, PoweroffOutlined, SearchOutlined,
    SyncOutlined,
};
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::{rsx, rsx_listener};

use crate::{card, section_title, DemoView};

/// Button 页互动状态（尺寸、图标位置、加载态、组合按钮菜单）。
#[derive(Clone)]
pub struct PageState {
    pub size: ButtonSize,
    pub icon_position: ButtonIconPosition,
    pub loadings: [bool; 4],
    pub menu_open: bool,
}

impl Default for PageState {
    fn default() -> Self {
        Self {
            // antd 尺寸示例默认选中 large；图标位置示例默认选中 end。
            size: ButtonSize::Large,
            icon_position: ButtonIconPosition::End,
            loadings: [false; 4],
            menu_open: false,
        }
    }
}

/// 局部主题：紫色 primary + 紧凑（演示同屏多主题）。
fn scoped_token() -> Arc<GlobalToken> {
    let config = ThemeConfig {
        token: TokenPatch {
            seed: SeedTokenPatch {
                color_primary: Some(Rgba::parse("#722ed1").unwrap()),
                ..Default::default()
            },
            ..Default::default()
        },
        algorithm: vec![Algorithm::Compact],
        ..Default::default()
    };
    theme::resolve(&config)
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
            {card(content, token).into_any_element()}
        </div>
    }
}

fn color_variant_row(color: ButtonColor, prefix: &'static str) -> impl IntoElement {
    // rsx 的 key 是列表稳定 id，不会转发到 Button::key；这里必须 builder。
    let variants = [
        ("Solid", ButtonVariant::Solid),
        ("Outlined", ButtonVariant::Outlined),
        ("Dashed", ButtonVariant::Dashed),
        ("Filled", ButtonVariant::Filled),
        ("Text", ButtonVariant::Text),
        ("Link", ButtonVariant::Link),
    ];
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .children(variants.into_iter().map(move |(label, variant)| {
            Button::new(label)
                .color(color)
                .variant(variant)
                .key(format!("cv-{prefix}-{label}"))
        }))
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

    // rounded_l / rounded_r 无对应 class，条件圆角走 builder。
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
        ("Large", ButtonSize::Large),
        ("Default", ButtonSize::Middle),
        ("Small", ButtonSize::Small),
    ];
    let option_count = options.len();
    // iterator child 必须走 children，rsx `{map}` 不会展开。
    div().flex().items_center().children(options.into_iter().enumerate().map(
        |(index, (label, size))| {
            let on_click = cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
                view.button_state.size = size;
                cx.notify();
            });
            radio_button(
                ("size-radio", index),
                label,
                state.size == size,
                index == 0,
                index == option_count - 1,
                on_click,
                token,
            )
        },
    ))
}

fn icon_position_radio(
    cx: &mut Context<DemoView>,
    token: &Arc<GlobalToken>,
    state: &PageState,
) -> impl IntoElement {
    let options = [
        ("start", ButtonIconPosition::Start),
        ("end", ButtonIconPosition::End),
    ];
    let option_count = options.len();
    div().flex().items_center().children(options.into_iter().enumerate().map(
        |(index, (label, position))| {
            let on_click = cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
                view.button_state.icon_position = position;
                cx.notify();
            });
            radio_button(
                ("icon-position-radio", index),
                label,
                state.icon_position == position,
                index == 0,
                index == option_count - 1,
                on_click,
                token,
            )
        },
    ))
}

fn divider(label: &'static str, token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    rsx! {
        <div
            class="flex items-center gap-[12px]"
            text_size={px(t.map.font_size as f32)}
            text_color={t.map.color_text.to_hsla()}
        >
            {label}
            <div class="flex-1" h={px(1.)} bg={t.alias.color_split.to_hsla()} />
        </div>
    }
}

/// 点击后进入 3 秒加载态（对齐 antd loading 示例）。
fn loading_click(
    cx: &mut Context<DemoView>,
    index: usize,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
        if view.button_state.loadings[index] {
            return;
        }
        view.button_state.loadings[index] = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(3))
                .await;
            this.update(cx, |view, cx| {
                view.button_state.loadings[index] = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
    })
}

/// 按当前尺寸示例选项套一层 large / small。
fn apply_size(button: Button, size: ButtonSize) -> Button {
    match size {
        ButtonSize::Large => button.large(),
        ButtonSize::Middle => button,
        ButtonSize::Small => button.small(),
    }
}

/// `Dropdown.Button` 示例：左侧普通按钮 + 右侧菜单触发按钮。
fn split_dropdown_button(
    cx: &mut Context<DemoView>,
    state: &PageState,
    token: &Arc<GlobalToken>,
) -> impl IntoElement {
    let t = token.clone();
    let height = t.map.control_height as f32;
    let radius = t.seed.border_radius as f32;
    let font_size = t.map.font_size as f32;
    let border = t.map.color_border.to_hsla();
    let primary = t.map.color_primary.to_hsla();
    let text = t.map.color_text.to_hsla();
    let secondary = t.map.color_text_secondary.to_hsla();
    let fill_secondary = t.map.color_fill_secondary.to_hsla();
    let bg_container = t.map.color_bg_container.to_hsla();
    let trigger_bg = if state.menu_open {
        fill_secondary
    } else {
        Rgba::new(0., 0., 0., 0.).to_hsla()
    };

    let toggle = rsx_listener!(cx, notify, move |view, _, _, _| {
        view.button_state.menu_open = !view.button_state.menu_open;
    });

    // 菜单项 hover 需要动态 token 色，rsx hover: 只吃静态 class。
    let mut panel = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .p(px(4.))
        .w(px(112.))
        .rounded(px(8.))
        .bg(bg_container)
        .border_1()
        .border_color(t.map.color_border_secondary.to_hsla())
        .shadow(vec![gpui::BoxShadow {
            color: Rgba::from_bytes(0, 0, 0, 0x1a).to_hsla(),
            offset: point(px(0.), px(6.)),
            blur_radius: px(16.),
            spread_radius: px(0.),
            inset: false,
        }]);

    for (index, label) in ["1st item", "2nd item", "3rd item"].into_iter().enumerate() {
        let on_click = cx.listener(move |view: &mut DemoView, _: &ClickEvent, _window, cx| {
            println!("Dropdown.Button click: key = {}", index + 1);
            view.button_state.menu_open = false;
            cx.notify();
        });
        panel = panel.child(
            div()
                .id(("dropdown-menu-item", index))
                .flex()
                .items_center()
                .h(px(30.))
                .px(px(10.))
                .rounded(px(4.))
                .text_size(px(font_size))
                .text_color(text)
                .cursor_pointer()
                .hover(move |style| style.bg(fill_secondary))
                .on_click(on_click)
                .child(label),
        );
    }

    let label_el = div()
        .id("dropdown-button-label")
        .flex()
        .items_center()
        .h_full()
        .px(px(15.))
        .text_size(px(font_size))
        .text_color(text)
        .cursor_pointer()
        .hover(move |style| style.text_color(primary))
        .child("Actions");

    let trigger_el = div()
        .id("dropdown-button-trigger")
        .flex()
        .items_center()
        .justify_center()
        .h_full()
        .w(px(height))
        .rounded_r(px(radius))
        .border_l_1()
        .border_color(border)
        .bg(trigger_bg)
        .text_size(px(12.))
        .text_color(secondary)
        .cursor_pointer()
        .hover(move |style| style.bg(fill_secondary).text_color(primary))
        .on_click(toggle)
        .child(DownOutlined::new());

    let menu: AnyElement = if state.menu_open {
        deferred(
            anchored()
                .position_mode(AnchoredPositionMode::Local)
                .position(point(px(0.), px(height + 4.)))
                .snap_to_window_with_margin(px(8.))
                .child(panel),
        )
        .with_priority(1)
        .into_any_element()
    } else {
        div().into_any_element()
    };

    rsx! {
        <div
            class="relative flex items-center"
            h={px(height)}
            rounded={px(radius)}
            border_1
            border_color={border}
            bg={bg_container}
        >
            {label_el}
            {trigger_el}
            {menu}
        </div>
    }
}

pub fn page(
    token: &Arc<GlobalToken>,
    state: &PageState,
    cx: &mut Context<DemoView>,
) -> impl IntoElement {
    let t = token.clone();
    let text = t.map.color_text;
    let ghost_bg = Rgba::from_bytes(190, 200, 200, 0xff).to_hsla();
    let gradient_from = Rgba::parse("#6253e1").unwrap().to_hsla();
    let gradient_to = Rgba::parse("#04befe").unwrap().to_hsla();
    let size = state.size;
    let position = state.icon_position;

    let size_preview = rsx! {
        <div class="flex flex-col gap-[8px] items-start">
            <div class="flex flex-wrap items-center gap-[8px]">
                {apply_size(Button::new("Primary").primary(), size)}
                {apply_size(Button::new("Default"), size)}
                {apply_size(Button::new("Dashed").dashed(), size)}
            </div>
            {apply_size(Button::new("Link").link(), size)}
            <div class="flex flex-wrap items-center gap-[8px]">
                {apply_size(Button::new("").primary().icon(DownloadOutlined::new()), size)
                    .key("size-icon-only")}
                {apply_size(
                    Button::new("")
                        .primary()
                        .shape(ButtonShape::Circle)
                        .icon(DownloadOutlined::new()),
                    size,
                )
                .key("size-circle")}
                {apply_size(
                    Button::new("")
                        .primary()
                        .shape(ButtonShape::Round)
                        .icon(DownloadOutlined::new()),
                    size,
                )
                .key("size-round-icon")}
                {apply_size(
                    Button::new("Download")
                        .primary()
                        .shape(ButtonShape::Round)
                        .icon(DownloadOutlined::new()),
                    size,
                )
                .key("size-round-download")}
                {apply_size(
                    Button::new("Download")
                        .primary()
                        .icon(DownloadOutlined::new()),
                    size,
                )
                .key("size-download")}
            </div>
        </div>
    };

    let icon_position_preview = rsx! {
        <div class="flex flex-col gap-[8px]">
            <div class="flex flex-wrap items-center gap-[8px]">
                {Button::new("")
                    .primary()
                    .circle()
                    .icon(SearchOutlined::new())
                    .tooltip("search")
                    .key("ip-circle-primary")}
                {Button::new("A").primary().circle().key("ip-a")}
                {Button::new("Search")
                    .primary()
                    .icon(SearchOutlined::new())
                    .icon_position(position)
                    .key("ip-search-primary")}
                {Button::new("")
                    .circle()
                    .icon(SearchOutlined::new())
                    .tooltip("search")
                    .key("ip-circle-default-1")}
                {Button::new("Search")
                    .icon(SearchOutlined::new())
                    .icon_position(position)
                    .key("ip-search-default-1")}
            </div>
            <div class="flex flex-wrap items-center gap-[8px]">
                {Button::new("")
                    .circle()
                    .icon(SearchOutlined::new())
                    .tooltip("search")
                    .key("ip-circle-default-2")}
                {Button::new("Search")
                    .text()
                    .icon(SearchOutlined::new())
                    .icon_position(position)
                    .key("ip-search-text")}
                {Button::new("")
                    .dashed()
                    .circle()
                    .icon(SearchOutlined::new())
                    .tooltip("search")
                    .key("ip-circle-dashed")}
                {Button::new("Search")
                    .dashed()
                    .icon(SearchOutlined::new())
                    .icon_position(position)
                    .key("ip-search-dashed")}
                {Button::new("")
                    .icon(SearchOutlined::new())
                    .href("https://www.google.com")
                    .key("ip-href")}
                {Button::new("Loading")
                    .primary()
                    .loading()
                    .icon_position(position)
                    .key("ip-loading")}
            </div>
        </div>
    };

    let loading_preview = rsx! {
        <div class="flex flex-col gap-[8px]">
            <div class="flex flex-wrap items-center gap-[8px]">
                <Button("Loading") primary loading />
                <Button("Loading") primary small loading />
                {Button::new("")
                    .primary()
                    .icon(PoweroffOutlined::new())
                    .loading()
                    .key("loading-static-icon")}
                <Button("Loading Icon") primary loading loading_icon={SyncOutlined::new().spin(true)} />
            </div>
            <div class="flex flex-wrap items-center gap-[8px]">
                <Button("Icon Start")
                    primary
                    set_loading={state.loadings[0]}
                    on_click={loading_click(cx, 0)}
                />
                <Button("Icon End")
                    primary
                    set_loading={state.loadings[2]}
                    icon_position={ButtonIconPosition::End}
                    on_click={loading_click(cx, 2)}
                />
                <Button("Icon Replace")
                    primary
                    icon={PoweroffOutlined::new()}
                    set_loading={state.loadings[1]}
                    on_click={loading_click(cx, 1)}
                />
                {Button::new("")
                    .primary()
                    .icon(PoweroffOutlined::new())
                    .set_loading(state.loadings[3])
                    .on_click(loading_click(cx, 3))
                    .key("loading-icon-only")}
                {Button::new("Loading Icon")
                    .primary()
                    .icon(PoweroffOutlined::new())
                    .set_loading(state.loadings[3])
                    .loading_icon(SyncOutlined::new().spin(true))
                    .on_click(loading_click(cx, 3))
                    .key("loading-custom-icon")}
            </div>
        </div>
    };

    let scoped_preview = theme::scoped(scoped_token(), || {
        let scoped = scoped_token();
        rsx! {
            <div class="flex items-center gap-[8px]">
                <Button("紫色主按钮") primary />
                <Button("紫色默认按钮") />
                <Button("小号紫色按钮") primary small />
                <div
                    class="flex items-center px-[12px]"
                    h={px(scoped.map.control_height as f32)}
                    rounded={px(scoped.seed.border_radius as f32)}
                    bg={scoped.map.color_primary_bg.to_hsla()}
                    text_color={scoped.map.color_primary_text.to_hsla()}
                >
                    {"colorPrimary: #722ed1 · compact"}
                </div>
            </div>
        }
    });

    rsx! {
        <div class="flex flex-col gap-[24px] p-[32px] w-full">
            <div class="flex flex-col gap-[8px]">
                <div class="text-[28px] font-bold">{"Button 按钮"}</div>
                <div class="text-[14px]" text_color={text.to_hsla()}>
                    {"按钮用于开始一个即时操作。本页示例对齐 antd 官方按钮文档（含图标示例），Design Token 由 crates/antd 的主题系统驱动。"}
                </div>
            </div>

            {demo_section(
                "按钮类型",
                "按钮有五种类型：主按钮、默认按钮、虚线按钮、文本按钮和链接按钮。",
                rsx! {
                    <div class="flex flex-wrap items-center gap-[8px]">
                        <Button("Primary Button") primary />
                        <Button("Default Button") />
                        <Button("Dashed Button") dashed />
                        <Button("Text Button") text />
                        <Button("Link Button") link />
                    </div>
                },
                token,
            ).into_any_element()}

            {demo_section(
                "颜色与变体",
                "同时设置 color 和 variant 属性，可以衍生出更多的变体按钮。",
                rsx! {
                    <div class="flex flex-col gap-[8px]">
                        {color_variant_row(ButtonColor::Default, "default").into_any_element()}
                        {color_variant_row(ButtonColor::Primary, "primary").into_any_element()}
                        {color_variant_row(ButtonColor::Danger, "danger").into_any_element()}
                        {color_variant_row(ButtonColor::Pink, "pink").into_any_element()}
                        {color_variant_row(ButtonColor::Purple, "purple").into_any_element()}
                        {color_variant_row(ButtonColor::Cyan, "cyan").into_any_element()}
                    </div>
                },
                token,
            ).into_any_element()}

            {demo_section(
                "按钮图标",
                "可设置 icon 属性添加图标，图标颜色与尺寸继承按钮文字样式。",
                rsx! {
                    <div class="flex flex-col gap-[8px]">
                        <div class="flex flex-wrap items-center gap-[8px]">
                            {Button::new("")
                                .primary()
                                .circle()
                                .icon(SearchOutlined::new())
                                .tooltip("search")
                                .key("icon-primary-circle")}
                            {Button::new("A").primary().circle().key("icon-a")}
                            {Button::new("Search")
                                .primary()
                                .icon(SearchOutlined::new())
                                .key("icon-primary-search")}
                            {Button::new("")
                                .circle()
                                .icon(SearchOutlined::new())
                                .tooltip("search")
                                .key("icon-default-circle-1")}
                            {Button::new("Search")
                                .icon(SearchOutlined::new())
                                .key("icon-default-search-1")}
                        </div>
                        <div class="flex flex-wrap items-center gap-[8px]">
                            {Button::new("")
                                .circle()
                                .icon(SearchOutlined::new())
                                .tooltip("search")
                                .key("icon-default-circle-2")}
                            {Button::new("Search")
                                .icon(SearchOutlined::new())
                                .key("icon-default-search-2")}
                            {Button::new("")
                                .dashed()
                                .circle()
                                .icon(SearchOutlined::new())
                                .tooltip("search")
                                .key("icon-dashed-circle")}
                            {Button::new("Search")
                                .dashed()
                                .icon(SearchOutlined::new())
                                .key("icon-dashed-search")}
                            {Button::new("")
                                .icon(SearchOutlined::new())
                                .href("https://www.google.com")
                                .key("icon-href")}
                        </div>
                    </div>
                },
                token,
            ).into_any_element()}

            {demo_section(
                "按钮图标位置",
                "设置 iconPosition 可以改变图标位置（支持 start / end）。",
                rsx! {
                    <div class="flex flex-col gap-[12px]">
                        {icon_position_radio(cx, token, state).into_any_element()}
                        {divider("Preview", token).into_any_element()}
                        {icon_position_preview.into_any_element()}
                    </div>
                },
                token,
            ).into_any_element()}

            {demo_section(
                "按钮尺寸",
                "按钮有大、中、小三种尺寸。通过 size 切换预览。",
                rsx! {
                    <div class="flex flex-col gap-[12px]">
                        {size_radio(cx, token, state).into_any_element()}
                        {divider("Preview", token).into_any_element()}
                        {size_preview.into_any_element()}
                    </div>
                },
                token,
            ).into_any_element()}

            {demo_section(
                "不可用状态",
                "添加 disabled 属性即可让按钮处于不可用状态，同时按钮样式也会改变。",
                rsx! {
                    <div class="flex flex-col gap-[8px]">
                        <div class="flex flex-wrap items-center gap-[8px]">
                            <Button("Primary") primary />
                            <Button("Primary(disabled)") primary disabled />
                        </div>
                        <div class="flex flex-wrap items-center gap-[8px]">
                            <Button("Default") />
                            <Button("Default(disabled)") disabled />
                        </div>
                        <div class="flex flex-wrap items-center gap-[8px]">
                            <Button("Dashed") dashed />
                            <Button("Dashed(disabled)") dashed disabled />
                        </div>
                        <div class="flex flex-wrap items-center gap-[8px]">
                            <Button("Text") text />
                            <Button("Text(disabled)") text disabled />
                        </div>
                        <div class="flex flex-wrap items-center gap-[8px]">
                            <Button("Link") link />
                            <Button("Link(disabled)") link disabled />
                        </div>
                        <div class="flex flex-wrap items-center gap-[8px]">
                            <Button("Href Primary") primary href="https://ant.design/index-cn" />
                            <Button("Href Primary(disabled)") primary href="https://ant.design/index-cn" disabled />
                        </div>
                        <div class="flex flex-wrap items-center gap-[8px]">
                            <Button("Danger Default") danger />
                            <Button("Danger Default(disabled)") danger disabled />
                        </div>
                        <div class="flex flex-wrap items-center gap-[8px]">
                            <Button("Danger Text") danger text />
                            <Button("Danger Text(disabled)") danger text disabled />
                        </div>
                        <div class="flex flex-wrap items-center gap-[8px]">
                            <Button("Danger Link") danger link />
                            <Button("Danger Link(disabled)") danger link disabled />
                        </div>
                        <div class="flex gap-[8px] p-[16px]" rounded={px(6.)} bg={ghost_bg}>
                            <Button("Ghost") ghost />
                            <Button("Ghost(disabled)") ghost disabled />
                        </div>
                    </div>
                },
                token,
            ).into_any_element()}

            {demo_section(
                "加载中状态",
                "添加 loading 属性即可让按钮处于加载状态，最后几个按钮演示点击后进入 3 秒加载状态。",
                loading_preview,
                token,
            ).into_any_element()}

            {demo_section(
                "多个按钮组合",
                "按钮组合使用时，推荐使用按钮组，其中 Dropdown.Button 用于展示下拉菜单。",
                rsx! {
                    <div class="flex flex-col items-start gap-[8px]">
                        <Button("primary") primary />
                        <Button("secondary") />
                        {split_dropdown_button(cx, state, token).into_any_element()}
                    </div>
                },
                token,
            ).into_any_element()}

            {demo_section(
                "幽灵按钮",
                "幽灵按钮背景透明，常用在有色背景上。",
                rsx! {
                    <div
                        class="flex flex-wrap items-center gap-[8px] p-[16px]"
                        rounded={px(6.)}
                        bg={ghost_bg}
                    >
                        <Button("Primary") primary ghost />
                        <Button("Default") ghost />
                        <Button("Dashed") dashed ghost />
                        <Button("Danger") primary danger ghost />
                    </div>
                },
                token,
            ).into_any_element()}

            {demo_section(
                "危险按钮",
                "当操作具有破坏性时，使用危险按钮。",
                rsx! {
                    <div class="flex flex-wrap items-center gap-[8px]">
                        <Button("Primary") primary danger />
                        <Button("Default") danger />
                        <Button("Dashed") dashed danger />
                        <Button("Text") text danger />
                        <Button("Link") link danger />
                    </div>
                },
                token,
            ).into_any_element()}

            {demo_section(
                "Block 按钮",
                "block 属性将使按钮适合父元素宽度。",
                rsx! {
                    <div class="flex flex-col gap-[8px] w-full">
                        <Button("Primary") primary block />
                        <Button("Default") block />
                        <Button("Dashed") dashed block />
                        <Button("disabled") block disabled />
                        <Button("text") text block />
                        <Button("Link") link block />
                    </div>
                },
                token,
            ).into_any_element()}

            {demo_section(
                "渐变按钮",
                "通过自定义渐变背景实现渐变主按钮，悬停时显示主色。",
                rsx! {
                    <div class="flex flex-wrap items-center gap-[8px]">
                        {Button::new("Gradient Button")
                            .primary()
                            .large()
                            .icon(AntDesignOutlined::new())
                            .gradient_bg(gradient_from, gradient_to)}
                        <Button("Button") large />
                    </div>
                },
                token,
            ).into_any_element()}

            {demo_section(
                "移除两个汉字之间的空格",
                "两个汉字会自动添加空格，可以通过 autoInsertSpace 属性关闭。",
                rsx! {
                    <div class="flex flex-wrap items-center gap-[8px]">
                        <Button("确定") primary auto_insert_space={false} />
                        <Button("确定") primary auto_insert_space={true} />
                    </div>
                },
                token,
            ).into_any_element()}

            {demo_section(
                "局部主题（嵌套主题）",
                "紫色主题 + 紧凑模式只作用于本区域，对应 antd 嵌套 ConfigProvider。",
                scoped_preview,
                token,
            ).into_any_element()}
        </div>
    }
}
