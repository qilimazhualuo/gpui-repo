//! antd 风格 Button（builder API，gpui 实现）。

use std::hash::{Hash, Hasher};
use std::panic::Location;
use std::sync::Arc;

use antd_icons::LoadingOutlined;
use gpui::prelude::*;
use gpui::{
    div, linear_color_stop, linear_gradient, px, AnyElement, App, ClickEvent, Context, Hsla,
    Render, SharedString, Window,
};

use crate::theme::{
    self, AliasToken, ButtonToken, GlobalToken, MapToken, PresetPalette, Rgba,
};

/// 按钮变体（对齐 antd `variant`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonVariant {
    Solid,
    #[default]
    Outlined,
    Dashed,
    Filled,
    Text,
    Link,
}

/// 按钮颜色（对齐 antd `color`，支持语义色与预设色）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonColor {
    #[default]
    Default,
    Primary,
    Danger,
    Blue,
    Purple,
    Cyan,
    Green,
    Magenta,
    Pink,
    Red,
    Orange,
    Yellow,
    Volcano,
    Geekblue,
    Gold,
    Lime,
}

/// 按钮形状（对齐 antd `shape`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonShape {
    #[default]
    Default,
    Circle,
    Round,
}

/// 图标位置（对齐 antd `iconPosition`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonIconPosition {
    #[default]
    Start,
    End,
}

/// 按钮尺寸（对齐 antd `size`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonSize {
    Large,
    #[default]
    Middle,
    Small,
}

/// antd Button。用法：
/// ```ignore
/// Button("主要按钮").primary().on_click(...)
/// Button("搜索").primary().icon(SearchOutlined::new())
/// ```
#[derive(gpui::IntoElement)]
pub struct Button {
    label: SharedString,
    variant: ButtonVariant,
    color: ButtonColor,
    shape: ButtonShape,
    icon: Option<AnyElement>,
    icon_position: ButtonIconPosition,
    loading_icon: Option<AnyElement>,
    auto_insert_space: bool,
    ghost: bool,
    block: bool,
    size: ButtonSize,
    disabled: bool,
    loading: bool,
    theme: Option<Arc<GlobalToken>>,
    href: Option<SharedString>,
    tooltip: Option<SharedString>,
    gradient_bg: Option<(Hsla, Hsla)>,
    key: Option<SharedString>,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    /// 构造调用点，用于生成跨帧稳定的元素 ID（点击配对依赖它）。
    caller: &'static Location<'static>,
}

impl Button {
    #[track_caller]
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: ButtonVariant::Outlined,
            color: ButtonColor::Default,
            shape: ButtonShape::Default,
            icon: None,
            icon_position: ButtonIconPosition::Start,
            loading_icon: None,
            auto_insert_space: true,
            ghost: false,
            block: false,
            size: ButtonSize::Middle,
            disabled: false,
            loading: false,
            theme: None,
            href: None,
            tooltip: None,
            gradient_bg: None,
            key: None,
            on_click: None,
            caller: Location::caller(),
        }
    }

    /// 由调用点 + 文案 + 关键配置推导的稳定元素 ID。
    fn element_id(&self) -> (&'static str, usize) {
        let mut hasher = std::hash::DefaultHasher::new();
        self.caller.file().hash(&mut hasher);
        self.caller.line().hash(&mut hasher);
        self.caller.column().hash(&mut hasher);
        self.label.hash(&mut hasher);
        self.key.hash(&mut hasher);
        self.color.hash(&mut hasher);
        self.variant.hash(&mut hasher);
        self.shape.hash(&mut hasher);
        self.size.hash(&mut hasher);
        self.ghost.hash(&mut hasher);
        self.block.hash(&mut hasher);
        ("antd-button", hasher.finish() as usize)
    }

    pub fn primary(mut self) -> Self {
        self.color = ButtonColor::Primary;
        self.variant = ButtonVariant::Solid;
        self
    }
    pub fn dashed(mut self) -> Self {
        self.variant = ButtonVariant::Dashed;
        self
    }
    pub fn text(mut self) -> Self {
        self.variant = ButtonVariant::Text;
        self
    }
    pub fn link(mut self) -> Self {
        self.variant = ButtonVariant::Link;
        self
    }
    pub fn solid(mut self) -> Self {
        self.variant = ButtonVariant::Solid;
        self
    }
    pub fn outlined(mut self) -> Self {
        self.variant = ButtonVariant::Outlined;
        self
    }
    pub fn filled(mut self) -> Self {
        self.variant = ButtonVariant::Filled;
        self
    }
    pub fn danger(mut self) -> Self {
        self.color = ButtonColor::Danger;
        self
    }
    pub fn color(mut self, color: ButtonColor) -> Self {
        self.color = color;
        self
    }
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }
    pub fn ghost(mut self) -> Self {
        self.ghost = true;
        self
    }
    pub fn block(mut self) -> Self {
        self.block = true;
        self
    }
    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.shape = shape;
        self
    }
    pub fn circle(mut self) -> Self {
        self.shape = ButtonShape::Circle;
        self
    }
    pub fn round(mut self) -> Self {
        self.shape = ButtonShape::Round;
        self
    }
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }
    pub fn icon_position(mut self, position: ButtonIconPosition) -> Self {
        self.icon_position = position;
        self
    }
    pub fn icon_end(mut self) -> Self {
        self.icon_position = ButtonIconPosition::End;
        self
    }
    pub fn icon_start(mut self) -> Self {
        self.icon_position = ButtonIconPosition::Start;
        self
    }
    pub fn loading_icon(mut self, icon: impl IntoElement) -> Self {
        self.loading_icon = Some(icon.into_any_element());
        self
    }
    pub fn auto_insert_space(mut self, auto: bool) -> Self {
        self.auto_insert_space = auto;
        self
    }
    pub fn large(mut self) -> Self {
        self.size = ButtonSize::Large;
        self
    }
    pub fn small(mut self) -> Self {
        self.size = ButtonSize::Small;
        self
    }
    /// 显式设置按钮尺寸。
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
    pub fn loading(mut self) -> Self {
        self.loading = true;
        self
    }
    pub fn set_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn set_loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
    /// 显式主题句柄（优先级高于环境栈/全局）。
    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }
    /// 链接地址：点击按钮时在系统中打开 URL（对齐 antd `href`）。
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }
    /// 悬停提示文案（对齐 antd `Tooltip` 包裹示例）。
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
    /// 自定义线性渐变背景（对齐 antd 渐变按钮示例的 `::before` 渐变）。
    pub fn gradient_bg(mut self, from: impl Into<Hsla>, to: impl Into<Hsla>) -> Self {
        self.gradient_bg = Some((from.into(), to.into()));
        self
    }
    /// 显式元素 key，用于区分同一调用点的重复按钮（如多个同名图标按钮）。
    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }
    pub fn on_click(
        mut self,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

struct ButtonTooltip {
    text: SharedString,
}

impl Render for ButtonTooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let token = theme::current(cx);
        div()
            .px(px(8.))
            .py(px(6.))
            .rounded(px(6.))
            .text_size(px(token.map.font_size as f32))
            .whitespace_nowrap()
            .bg(token.map.color_bg_spotlight.to_hsla())
            .text_color(token.alias.color_text_light_solid.to_hsla())
            .child(self.text.clone())
    }
}

/// 单个状态的样式解算结果。
#[derive(Debug, Clone)]
struct Style {
    bg: Rgba,
    text: Rgba,
    border: Rgba,
    dashed: bool,
    shadow: theme::ShadowList,
}

fn transparent() -> Rgba {
    Rgba::new(0., 0., 0., 0.)
}

fn preset_palette(map: &MapToken, color: ButtonColor) -> Option<&PresetPalette> {
    let p = &map.palettes;
    match color {
        ButtonColor::Blue => Some(&p.blue),
        ButtonColor::Purple => Some(&p.purple),
        ButtonColor::Cyan => Some(&p.cyan),
        ButtonColor::Green => Some(&p.green),
        ButtonColor::Magenta => Some(&p.magenta),
        ButtonColor::Pink => Some(&p.pink),
        ButtonColor::Red => Some(&p.red),
        ButtonColor::Orange => Some(&p.orange),
        ButtonColor::Yellow => Some(&p.yellow),
        ButtonColor::Volcano => Some(&p.volcano),
        ButtonColor::Geekblue => Some(&p.geekblue),
        ButtonColor::Gold => Some(&p.gold),
        ButtonColor::Lime => Some(&p.lime),
        _ => None,
    }
}

/// 按 antd Button 颜色/变体/幽灵规则解算 base/hover/active 三段样式。
fn resolve_styles(
    color: ButtonColor,
    variant: ButtonVariant,
    ghost: bool,
    map: &MapToken,
    alias: &AliasToken,
    btn: &ButtonToken,
) -> (Style, Style, Style) {
    let none_shadow = theme::ShadowList::default();
    let no_shadow = |bg: Rgba, text: Rgba, border: Rgba| Style {
        bg,
        text,
        border,
        dashed: variant == ButtonVariant::Dashed,
        shadow: none_shadow.clone(),
    };
    let with_shadow = |bg: Rgba, text: Rgba, border: Rgba, shadow: &theme::ShadowList| Style {
        bg,
        text,
        border,
        dashed: variant == ButtonVariant::Dashed,
        shadow: shadow.clone(),
    };

    let (mut base, mut hover, mut active) = match color {
        ButtonColor::Default => match variant {
            ButtonVariant::Solid => (
                with_shadow(map.color_bg_solid, btn.solid_text_color, map.color_bg_solid, &btn.default_shadow),
                with_shadow(map.color_bg_solid_hover, btn.solid_text_color, map.color_bg_solid_hover, &btn.default_shadow),
                with_shadow(map.color_bg_solid_active, btn.solid_text_color, map.color_bg_solid_active, &btn.default_shadow),
            ),
            ButtonVariant::Outlined | ButtonVariant::Dashed => (
                with_shadow(btn.default_bg, btn.default_color, btn.default_border_color, &btn.default_shadow),
                with_shadow(btn.default_hover_bg, btn.default_hover_color, btn.default_hover_border_color, &btn.default_shadow),
                with_shadow(btn.default_active_bg, btn.default_active_color, btn.default_active_border_color, &btn.default_shadow),
            ),
            ButtonVariant::Filled => (
                no_shadow(map.color_fill_tertiary, btn.default_color, transparent()),
                no_shadow(map.color_fill_secondary, btn.default_color, transparent()),
                no_shadow(map.color_fill, btn.default_color, transparent()),
            ),
            ButtonVariant::Text => (
                no_shadow(transparent(), btn.text_text_color, transparent()),
                no_shadow(btn.text_hover_bg, btn.text_text_hover_color, transparent()),
                no_shadow(alias.color_bg_text_active, btn.text_text_active_color, transparent()),
            ),
            ButtonVariant::Link => (
                no_shadow(transparent(), map.color_link, transparent()),
                no_shadow(btn.link_hover_bg, map.color_link_hover, transparent()),
                no_shadow(btn.link_hover_bg, map.color_link_active, transparent()),
            ),
        },
        ButtonColor::Primary => match variant {
            ButtonVariant::Solid => (
                with_shadow(map.color_primary, btn.primary_color, map.color_primary, &btn.primary_shadow),
                with_shadow(map.color_primary_hover, btn.primary_color, map.color_primary_hover, &btn.primary_shadow),
                with_shadow(map.color_primary_active, btn.primary_color, map.color_primary_active, &btn.primary_shadow),
            ),
            ButtonVariant::Outlined | ButtonVariant::Dashed => (
                with_shadow(map.color_bg_container, map.color_primary, map.color_primary, &btn.primary_shadow),
                with_shadow(map.color_bg_container, map.color_primary_text_hover, map.color_primary_hover, &btn.primary_shadow),
                with_shadow(map.color_bg_container, map.color_primary_text_active, map.color_primary_active, &btn.primary_shadow),
            ),
            ButtonVariant::Filled => (
                no_shadow(map.color_primary_bg, map.color_primary, transparent()),
                no_shadow(map.color_primary_bg_hover, map.color_primary, transparent()),
                no_shadow(map.color_primary_border, map.color_primary, transparent()),
            ),
            ButtonVariant::Text => (
                no_shadow(transparent(), map.color_primary_text, transparent()),
                no_shadow(map.color_primary_bg, map.color_primary_text_hover, transparent()),
                no_shadow(map.color_primary_border, map.color_primary_text_active, transparent()),
            ),
            ButtonVariant::Link => (
                no_shadow(transparent(), map.color_primary_text, transparent()),
                no_shadow(btn.link_hover_bg, map.color_primary_text_hover, transparent()),
                no_shadow(btn.link_hover_bg, map.color_primary_text_active, transparent()),
            ),
        },
        ButtonColor::Danger => match variant {
            ButtonVariant::Solid => (
                with_shadow(map.color_error, btn.danger_color, map.color_error, &btn.danger_shadow),
                with_shadow(map.color_error_hover, btn.danger_color, map.color_error_hover, &btn.danger_shadow),
                with_shadow(map.color_error_active, btn.danger_color, map.color_error_active, &btn.danger_shadow),
            ),
            ButtonVariant::Outlined | ButtonVariant::Dashed => (
                with_shadow(map.color_bg_container, map.color_error, map.color_error, &btn.danger_shadow),
                with_shadow(map.color_bg_container, map.color_error_hover, map.color_error_border_hover, &btn.danger_shadow),
                with_shadow(map.color_bg_container, map.color_error_active, map.color_error_active, &btn.danger_shadow),
            ),
            ButtonVariant::Filled => (
                no_shadow(map.color_error_bg, map.color_error, transparent()),
                no_shadow(map.color_error_bg_filled_hover, map.color_error, transparent()),
                no_shadow(map.color_error_bg_active, map.color_error, transparent()),
            ),
            ButtonVariant::Text => (
                no_shadow(transparent(), map.color_error, transparent()),
                no_shadow(map.color_error_bg, map.color_error_hover, transparent()),
                no_shadow(map.color_error_bg_active, map.color_error_hover, transparent()),
            ),
            ButtonVariant::Link => (
                no_shadow(transparent(), map.color_error, transparent()),
                no_shadow(btn.link_hover_bg, map.color_error_hover, transparent()),
                no_shadow(btn.link_hover_bg, map.color_error_active, transparent()),
            ),
        },
        other => {
            let Some(p) = preset_palette(map, other) else {
                return resolve_styles(ButtonColor::Default, variant, ghost, map, alias, btn);
            };
            let dark = p.colors[5];
            let light = p.colors[0];
            let hover_color = p.hover;
            let light_hover = p.colors[1];
            let light_border = p.colors[2];
            let active_color = p.active;
            let solid_text = alias.color_text_light_solid;
            match variant {
                ButtonVariant::Solid => (
                    with_shadow(dark, solid_text, dark, &btn.default_shadow),
                    with_shadow(hover_color, solid_text, hover_color, &btn.default_shadow),
                    with_shadow(active_color, solid_text, active_color, &btn.default_shadow),
                ),
                ButtonVariant::Outlined | ButtonVariant::Dashed => (
                    with_shadow(map.color_bg_container, dark, dark, &btn.default_shadow),
                    with_shadow(map.color_bg_container, hover_color, hover_color, &btn.default_shadow),
                    with_shadow(map.color_bg_container, active_color, active_color, &btn.default_shadow),
                ),
                ButtonVariant::Filled => (
                    no_shadow(light, dark, transparent()),
                    no_shadow(light_hover, dark, transparent()),
                    no_shadow(light_border, dark, transparent()),
                ),
                ButtonVariant::Text => (
                    no_shadow(transparent(), dark, transparent()),
                    no_shadow(light, hover_color, transparent()),
                    no_shadow(light_border, active_color, transparent()),
                ),
                ButtonVariant::Link => (
                    no_shadow(transparent(), dark, transparent()),
                    no_shadow(btn.link_hover_bg, hover_color, transparent()),
                    no_shadow(btn.link_hover_bg, active_color, transparent()),
                ),
            }
        }
    };

    // —— 幽灵按钮：对齐 antd genGhostButtonStyle ——
    if ghost {
        let ghost_bg = btn.ghost_bg;
        base.bg = ghost_bg;
        hover.bg = ghost_bg;
        active.bg = ghost_bg;
        base.shadow = none_shadow.clone();
        hover.shadow = none_shadow.clone();
        active.shadow = none_shadow;

        match color {
            ButtonColor::Default => {
                let fg = btn.default_ghost_color;
                let border = btn.default_ghost_border_color;
                base.text = fg;
                base.border = border;
                hover.text = fg;
                hover.border = border;
                active.text = fg;
                active.border = border;
            }
            other => {
                let (fg, fg_hover, fg_active) = if other == ButtonColor::Danger {
                    (map.color_error, map.color_error_hover, map.color_error_active)
                } else if let Some(p) = preset_palette(map, other) {
                    (p.colors[5], p.hover, p.active)
                } else {
                    (
                        map.color_primary,
                        map.color_primary_hover,
                        map.color_primary_active,
                    )
                };
                base.text = fg;
                base.border = fg;
                hover.text = fg_hover;
                hover.border = fg_hover;
                active.text = fg_active;
                active.border = fg_active;
            }
        }
    }

    (base, hover, active)
}

fn is_two_chinese_chars(label: &str) -> bool {
    let mut chars = label.chars();
    let (Some(a), Some(b), None) = (chars.next(), chars.next(), chars.next()) else {
        return false;
    };
    let is_cjk = |c: char| ('\u{4e00}'..='\u{9fff}').contains(&c);
    is_cjk(a) && is_cjk(b)
}

impl gpui::RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let element_id = self.element_id();
        let gradient = if self.disabled || self.loading {
            None
        } else {
            self.gradient_bg
        };
        let token = self
            .theme
            .clone()
            .unwrap_or_else(|| theme::current(cx));
        let config = cx
            .try_global::<theme::AntTheme>()
            .map(|t| t.config.clone())
            .unwrap_or_default();
        let btn: ButtonToken = token.button_token(&config);
        let (map, alias) = (&token.map, &token.alias);

        let (height, font_size, padding_inline, radius) = match self.size {
            ButtonSize::Large => (
                map.control_height_lg,
                btn.content_font_size_lg,
                btn.padding_inline_lg,
                token.seed.border_radius,
            ),
            ButtonSize::Middle => (
                map.control_height,
                btn.content_font_size,
                btn.padding_inline,
                token.seed.border_radius,
            ),
            ButtonSize::Small => (
                map.control_height_sm,
                btn.content_font_size_sm,
                btn.padding_inline_sm,
                map.border_radius_sm,
            ),
        };

        let (mut base, mut hover, mut active) = resolve_styles(
            self.color,
            self.variant,
            self.ghost,
            map,
            alias,
            &btn,
        );

        // —— 禁用态覆盖 ——
        if self.disabled {
            let (bg, border) = if self.ghost {
                (transparent(), map.color_border)
            } else if matches!(self.variant, ButtonVariant::Text | ButtonVariant::Link) {
                (transparent(), transparent())
            } else {
                (
                    alias.color_bg_container_disabled,
                    btn.border_color_disabled,
                )
            };
            base = Style {
                bg,
                text: alias.color_text_disabled,
                border,
                dashed: base.dashed,
                shadow: theme::ShadowList::default(),
            };
            hover = base.clone();
            active = base.clone();
        }

        let opacity = if self.loading {
            alias.opacity_loading
        } else {
            1.0
        };

        // —— 内容：图标 + 文案 ——
        let label: SharedString = if self.auto_insert_space && is_two_chinese_chars(&self.label) {
            let mut chars = self.label.chars();
            let a = chars.next().unwrap();
            let b = chars.next().unwrap();
            format!("{a} {b}").into()
        } else {
            self.label.clone()
        };

        let icon_only = label.is_empty() && (self.icon.is_some() || self.loading);
        let is_circle = self.shape == ButtonShape::Circle;

        let icon_element: Option<AnyElement> = if self.loading {
            Some(match self.loading_icon {
                Some(el) => el,
                None => LoadingOutlined::new()
                    .size(px(font_size as f32))
                    .spin(true)
                    .into_any_element(),
            })
        } else {
            self.icon
        };

        let round_radius = match self.shape {
            ButtonShape::Circle => height / 2.,
            ButtonShape::Round => height / 2.,
            ButtonShape::Default => radius,
        };

        let mut content = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(btn.icon_gap as f32));

        let mut children: Vec<AnyElement> = Vec::new();
        let label_el = (!label.is_empty()).then(|| {
            div()
                .text_size(px(font_size as f32))
                .font_weight(gpui::FontWeight(btn.font_weight as f32))
                .whitespace_nowrap()
                .child(label.clone())
                .into_any_element()
        });
        let icon_pos_end = self.icon_position == ButtonIconPosition::End;
        match (icon_element, label_el) {
            (Some(icon), Some(text)) => {
                if icon_pos_end {
                    children.push(text);
                    children.push(icon);
                } else {
                    children.push(icon);
                    children.push(text);
                }
            }
            (Some(icon), None) => children.push(icon),
            (None, Some(text)) => children.push(text),
            (None, None) => {}
        }
        content = content.children(children);

        let fixed_square = is_circle || icon_only;

        let el = div()
            .id(element_id)
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(font_size as f32))
            .when(self.block && !fixed_square, |el| el.w_full())
            .when(fixed_square, |el| {
                el.w(px(height as f32)).px(px(0.))
            })
            .when(!self.block && !fixed_square, |el| el.px(px(padding_inline as f32)))
            .h(px(height as f32))
            .rounded(px(round_radius as f32))
            .map(|el| match gradient {
                Some((from, to)) => el.bg(linear_gradient(
                    135.0,
                    linear_color_stop(from, 0.0),
                    linear_color_stop(to, 1.0),
                )),
                None => el.bg(base.bg.to_hsla()),
            })
            .text_color(base.text.to_hsla())
            .border_1()
            .border_color(if gradient.is_some() {
                transparent().to_hsla()
            } else {
                base.border.to_hsla()
            })
            .map(|el| {
                if base.dashed {
                    el.border_dashed()
                } else {
                    el
                }
            })
            .map(|el| {
                if base.shadow.0.is_empty() {
                    el
                } else {
                    el.shadow(base.shadow.to_gpui_shadows())
                }
            })
            .opacity(opacity as f32)
            .when(!self.disabled && !self.loading, |el| {
                el.cursor_pointer()
                    .hover(move |s| {
                        s.bg(hover.bg.to_hsla())
                            .text_color(hover.text.to_hsla())
                            .border_color(hover.border.to_hsla())
                    })
                    .active(move |s| {
                        s.bg(active.bg.to_hsla())
                            .text_color(active.text.to_hsla())
                            .border_color(active.border.to_hsla())
                    })
            })
            .when(self.disabled, |el| el.cursor_not_allowed())
            .when(self.loading && !self.disabled, |el| el.cursor_default())
            .child(content);

        let href = self.href;
        let callback = self.on_click;
        let el = if !self.disabled && !self.loading && (href.is_some() || callback.is_some()) {
            el.on_click(move |event, window, cx| {
                if let Some(href) = href.as_ref() {
                    cx.open_url(href);
                }
                if let Some(callback) = callback.as_ref() {
                    callback(event, window, cx);
                }
                // 回调后强制刷新：普通闭包不会像 entity listener 一样自动 notify。
                window.refresh();
            })
        } else {
            el
        };
        let el = match self.tooltip {
            Some(text) => el.tooltip(move |_window, cx| -> gpui::AnyView {
                cx.new(|_| ButtonTooltip { text: text.clone() }).into()
            }),
            None => el,
        };
        el
    }
}

trait ShadowExt {
    fn to_gpui_shadows(&self) -> Vec<gpui::BoxShadow>;
}

impl ShadowExt for theme::ShadowList {
    fn to_gpui_shadows(&self) -> Vec<gpui::BoxShadow> {
        self.0
            .iter()
            .map(|s| gpui::BoxShadow {
                color: s.color.to_hsla(),
                offset: gpui::point(px(s.x as f32), px(s.y as f32)),
                blur_radius: px(s.blur as f32),
                spread_radius: px(s.spread as f32),
                inset: s.inset,
            })
            .collect()
    }
}
