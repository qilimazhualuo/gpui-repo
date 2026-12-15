//! antd 风格 FloatButton（浮动按钮）+ FloatButtonGroup（菜单模式）。
//!
//! 视觉规范复刻 antd `components/float-button`：40px 尺寸、图标居中、可带文字描述、
//! 默认固定在视口右下角（inset = marginLG/marginXXL）、individual 带 boxShadowSecondary。

use std::hash::{Hash, Hasher};
use std::panic::Location;
use std::sync::Arc;

use gpui::prelude::*;
use gpui::{div, px, App, ClickEvent, SharedString, Window};

use crate::theme::{self, FloatButtonToken, GlobalToken, Rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FloatButtonVariant {
    #[default]
    Default,
    Primary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FloatButtonShape {
    #[default]
    Circle,
    Square,
}

/// antd FloatButton。用法：
/// ```ignore
/// FloatButton::new("↑").primary().on_click(...)   // 固定在右下角
/// FloatButton::new("?").pure()                    // 不做定位，嵌入布局
/// ```
#[derive(IntoElement)]
pub struct FloatButton {
    icon: SharedString,
    description: Option<SharedString>,
    variant: FloatButtonVariant,
    shape: FloatButtonShape,
    pure: bool,
    in_group: bool,
    inset_block_end: Option<f64>,
    inset_inline_end: Option<f64>,
    theme: Option<Arc<GlobalToken>>,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    /// 构造调用点，用于生成跨帧稳定的元素 ID（点击配对依赖它）。
    caller: &'static Location<'static>,
}

impl FloatButton {
    #[track_caller]
    pub fn new(icon: impl Into<SharedString>) -> Self {
        Self {
            icon: icon.into(),
            description: None,
            variant: FloatButtonVariant::Default,
            shape: FloatButtonShape::Circle,
            pure: false,
            in_group: false,
            inset_block_end: None,
            inset_inline_end: None,
            theme: None,
            on_click: None,
            caller: Location::caller(),
        }
    }

    /// 由调用点 + 图标推导的稳定元素 ID。
    fn element_id(&self) -> (&'static str, usize) {
        let mut hasher = std::hash::DefaultHasher::new();
        self.caller.file().hash(&mut hasher);
        self.caller.line().hash(&mut hasher);
        self.caller.column().hash(&mut hasher);
        self.icon.hash(&mut hasher);
        ("antd-float-button", hasher.finish() as usize)
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    pub fn primary(mut self) -> Self {
        self.variant = FloatButtonVariant::Primary;
        self
    }
    pub fn circle(mut self) -> Self {
        self.shape = FloatButtonShape::Circle;
        self
    }
    pub fn square(mut self) -> Self {
        self.shape = FloatButtonShape::Square;
        self
    }
    pub fn shape(mut self, shape: FloatButtonShape) -> Self {
        self.shape = shape;
        self
    }
    /// 不做 fixed 定位（嵌入普通布局）。
    pub fn pure(mut self) -> Self {
        self.pure = true;
        self
    }
    /// 组内模式（无阴影，由 Group 统一承载）。
    pub fn in_group(mut self) -> Self {
        self.in_group = true;
        self.pure = true;
        self
    }
    /// 覆盖默认定位（fixed 模式下）。
    pub fn inset_block_end(mut self, value: f64) -> Self {
        self.inset_block_end = Some(value);
        self
    }
    pub fn inset_inline_end(mut self, value: f64) -> Self {
        self.inset_inline_end = Some(value);
        self
    }
    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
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

impl RenderOnce for FloatButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let token = self.theme.clone().unwrap_or_else(|| theme::current(cx));
        let config = cx
            .try_global::<theme::AntTheme>()
            .map(|t| t.config.clone())
            .unwrap_or_default();
        let fb: FloatButtonToken = token.float_button_token(&config);
        let (map, alias) = (&token.map, &token.alias);

        let size = fb.float_button_size;
        let icon_size = fb.float_button_icon_size;

        // —— 状态样式（近似 antd：默认白底/主色实底）——
        let (bg, text, hover_bg, hover_text, active_bg, active_text) = match self.variant {
            FloatButtonVariant::Primary => (
                map.color_primary,
                alias.color_text_light_solid,
                map.color_primary_hover,
                alias.color_text_light_solid,
                map.color_primary_active,
                alias.color_text_light_solid,
            ),
            FloatButtonVariant::Default => (
                map.color_bg_container,
                map.color_text,
                map.color_fill_secondary,
                map.color_primary_text_hover,
                map.color_fill,
                map.color_primary_text_active,
            ),
        };

        let radius = match self.shape {
            FloatButtonShape::Circle => size / 2.,
            FloatButtonShape::Square => token.seed.border_radius,
        };

        let content = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px((alias.padding_xxs / 2.) as f32))
            .child(div().child(self.icon.clone()))
            .when_some(self.description.clone(), |el, desc| {
                el.child(div().whitespace_nowrap().child(desc))
            });

        let mut el = div()
            .id(self.element_id())
            .flex()
            .items_center()
            .justify_center()
            .px(px((alias.padding_xxs) as f32))
            .py(px((alias.padding_xxs) as f32))
            .w(px(size as f32))
            .min_h(px(size as f32))
            .rounded(px(radius as f32))
            .bg(bg.to_hsla())
            .text_color(text.to_hsla())
            .text_size(px(icon_size as f32))
            .child(content);

        if !self.in_group {
            el = el.map(|el| {
                if token.map.color_shadow.a > 0. || !alias.box_shadow_secondary.0.is_empty() {
                    el.shadow(alias.box_shadow_secondary.to_gpui_shadows())
                } else {
                    el
                }
            });
        }

        if !self.pure {
            // antd individual：固定在右下角（GPUI 中为父容器内的绝对定位）
            let block_end = self
                .inset_block_end
                .unwrap_or(fb.float_button_inset_block_end);
            let inline_end = self
                .inset_inline_end
                .unwrap_or(fb.float_button_inset_inline_end);
            el = el
                .absolute()
                .bottom(px(block_end as f32))
                .right(px(inline_end as f32));
        }

        el.hover(move |s| {
            s.bg(hover_bg.to_hsla()).text_color(hover_text.to_hsla())
        })
        .active(move |s| {
            s.bg(active_bg.to_hsla()).text_color(active_text.to_hsla())
        })
        .map(|el| match self.on_click {
            // 回调后强制刷新：普通闭包不会像 entity listener 一样自动 notify，
            // 不刷新的话回调里的状态变更（如 set_offset）不会立刻生效。
            Some(callback) => el.on_click(move |event, window, cx| {
                callback(event, window, cx);
                window.refresh();
            }),
            None => el,
        })
    }
}

/// antd FloatButton 菜单模式：一列浮动按钮组。
#[derive(IntoElement)]
pub struct FloatButtonGroup {
    buttons: Vec<FloatButton>,
    shape: FloatButtonShape,
    pure: bool,
    inset_block_end: Option<f64>,
    inset_inline_end: Option<f64>,
    caller: &'static Location<'static>,
}

impl FloatButtonGroup {
    #[track_caller]
    pub fn new(buttons: impl IntoIterator<Item = FloatButton>) -> Self {
        Self {
            buttons: buttons.into_iter().collect(),
            shape: FloatButtonShape::Circle,
            pure: false,
            inset_block_end: None,
            inset_inline_end: None,
            caller: Location::caller(),
        }
    }

    fn element_id(&self) -> (&'static str, usize) {
        let mut hasher = std::hash::DefaultHasher::new();
        self.caller.file().hash(&mut hasher);
        self.caller.line().hash(&mut hasher);
        self.caller.column().hash(&mut hasher);
        self.buttons.len().hash(&mut hasher);
        ("antd-float-button-group", hasher.finish() as usize)
    }

    pub fn shape(mut self, shape: FloatButtonShape) -> Self {
        self.shape = shape;
        self
    }
    pub fn pure(mut self) -> Self {
        self.pure = true;
        self
    }
    pub fn inset_block_end(mut self, value: f64) -> Self {
        self.inset_block_end = Some(value);
        self
    }
    pub fn inset_inline_end(mut self, value: f64) -> Self {
        self.inset_inline_end = Some(value);
        self
    }
}

impl RenderOnce for FloatButtonGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let token = theme::current(cx);
        let config = cx
            .try_global::<theme::AntTheme>()
            .map(|t| t.config.clone())
            .unwrap_or_default();
        let fb: FloatButtonToken = token.float_button_token(&config);
        let alias = &token.alias;

        let size = fb.float_button_size;
        let radius = match self.shape {
            FloatButtonShape::Circle => token.map.border_radius_lg,
            FloatButtonShape::Square => token.seed.border_radius,
        };

        let mut el = div()
            .id(self.element_id())
            .flex()
            .flex_col()
            .items_center()
            .gap(px((alias.padding_xxs / 2.) as f32))
            .py(px(alias.padding_xxs as f32))
            .w(px(size as f32))
            .rounded(px(radius as f32))
            .bg(token.map.color_bg_container.to_hsla())
            .text_color(token.map.color_text.to_hsla())
            .shadow(alias.box_shadow_secondary.to_gpui_shadows())
            .children(
                self.buttons
                    .into_iter()
                    .map(|b| b.shape(self.shape).in_group()),
            );

        if !self.pure {
            let block_end = self
                .inset_block_end
                .unwrap_or(fb.float_button_inset_block_end);
            let inline_end = self
                .inset_inline_end
                .unwrap_or(fb.float_button_inset_inline_end);
            el = el
                .absolute()
                .bottom(px(block_end as f32))
                .right(px(inline_end as f32));
        }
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
                offset: gpui::point(gpui::px(s.x as f32), gpui::px(s.y as f32)),
                blur_radius: gpui::px(s.blur as f32),
                spread_radius: gpui::px(s.spread as f32),
                inset: s.inset,
            })
            .collect()
    }
}

/// 便捷：判断颜色是否接近透明（用于阴影判断）。
#[allow(dead_code)]
fn is_transparent(color: Rgba) -> bool {
    color.a <= 0.
}
