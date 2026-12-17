//! antd 风格 Divider 分割线：水平 / 垂直、文字对齐、plain、dashed。

use std::sync::Arc;

use gpui::{
    div, px, relative, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window,
};

use crate::theme::{self, GlobalToken};

/// 分割线方向（对齐 antd `type`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DividerType {
    #[default]
    Horizontal,
    Vertical,
}

/// 文字对齐方向（对齐 antd `orientation`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DividerOrientation {
    Left,
    #[default]
    Center,
    Right,
}

/// antd Divider。用法：
/// ```ignore
/// Divider::new()
/// Divider::new().text("Left Text").left()
/// Divider::new().vertical()
/// Divider::new().dashed().plain().text("Plain Text")
/// ```
#[derive(IntoElement)]
pub struct Divider {
    ty: DividerType,
    orientation: DividerOrientation,
    orientation_margin: Option<f64>,
    dashed: bool,
    plain: bool,
    text: Option<SharedString>,
    theme: Option<Arc<GlobalToken>>,
}

impl Default for Divider {
    fn default() -> Self {
        Self::new()
    }
}

impl Divider {
    pub fn new() -> Self {
        Self {
            ty: DividerType::Horizontal,
            orientation: DividerOrientation::Center,
            orientation_margin: None,
            dashed: false,
            plain: false,
            text: None,
            theme: None,
        }
    }

    /// 快速创建带文字的水平分割线。
    pub fn with_text(text: impl Into<SharedString>) -> Self {
        Self::new().text(text)
    }

    pub fn type_(mut self, ty: DividerType) -> Self {
        self.ty = ty;
        self
    }

    pub fn horizontal(mut self) -> Self {
        self.ty = DividerType::Horizontal;
        self
    }

    pub fn vertical(mut self) -> Self {
        self.ty = DividerType::Vertical;
        self
    }

    pub fn orientation(mut self, orientation: DividerOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn left(mut self) -> Self {
        self.orientation = DividerOrientation::Left;
        self
    }

    pub fn center(mut self) -> Self {
        self.orientation = DividerOrientation::Center;
        self
    }

    pub fn right(mut self) -> Self {
        self.orientation = DividerOrientation::Right;
        self
    }

    /// 文字与分割线左/右边缘的间距（单位：px，对齐 antd `orientationMargin`）。
    pub fn orientation_margin(mut self, margin: f64) -> Self {
        self.orientation_margin = Some(margin);
        self
    }

    pub fn dashed(mut self) -> Self {
        self.dashed = true;
        self
    }

    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }
}

impl RenderOnce for Divider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let token = self.theme.unwrap_or_else(|| theme::current(cx));
        let map = &token.map;
        let alias = &token.alias;
        let line_color = alias.color_split.to_hsla();
        let line_width = token.seed.line_width as f32;

        if self.ty == DividerType::Vertical {
            let height = (map.font_size * 0.9) as f32;
            let line = if self.dashed {
                div()
                    .w(px(line_width))
                    .h(px(height))
                    .border_l(px(line_width))
                    .border_dashed()
                    .border_color(line_color)
            } else {
                div()
                    .w(px(line_width))
                    .h(px(height))
                    .bg(line_color)
            };
            return div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .mx(px(alias.margin_xs as f32))
                .child(line);
        }

        let make_line = |basis: f32| {
            let mut line = div()
                .flex_basis(relative(basis))
                .flex_grow(0.)
                .flex_shrink(1.)
                .min_w(px(0.));
            if self.dashed {
                line = line
                    .h(px(line_width))
                    .border_t(px(line_width))
                    .border_dashed()
                    .border_color(line_color);
            } else {
                line = line.h(px(line_width)).bg(line_color);
            }
            line
        };

        let Some(text) = self.text else {
            let mut line = div().w_full().min_w(px(0.));
            if self.dashed {
                line = line
                    .h(px(line_width))
                    .border_t(px(line_width))
                    .border_dashed()
                    .border_color(line_color);
            } else {
                line = line.h(px(line_width)).bg(line_color);
            }
            return div()
                .flex()
                .w_full()
                .items_center()
                .my(px(alias.margin_lg as f32))
                .child(line);
        };

        let (before_basis, after_basis) = match self.orientation {
            DividerOrientation::Left => (0.05, 0.95),
            DividerOrientation::Center => (0.5, 0.5),
            DividerOrientation::Right => (0.95, 0.05),
        };

        let (font_size, weight, color) = if self.plain {
            (
                map.font_size,
                FontWeight::NORMAL,
                map.color_text.to_hsla(),
            )
        } else {
            (
                map.font_size_lg,
                FontWeight(500.),
                alias.color_text_heading.to_hsla(),
            )
        };

        let text_padding = font_size as f32;
        let mut inner = div()
            .flex_shrink_0()
            .whitespace_nowrap()
            .text_size(px(font_size as f32))
            .font_weight(weight)
            .text_color(color)
            .child(text);

        inner = match self.orientation_margin {
            Some(margin) => match self.orientation {
                DividerOrientation::Left => inner
                    .pl(px(0.))
                    .pr(px(text_padding))
                    .ml(px(margin as f32)),
                DividerOrientation::Right => inner
                    .pl(px(text_padding))
                    .pr(px(0.))
                    .mr(px(margin as f32)),
                DividerOrientation::Center => inner.px(px(text_padding)),
            },
            None => inner.px(px(text_padding)),
        };

        div()
            .flex()
            .w_full()
            .items_center()
            .my(px(alias.margin as f32))
            .line_height(relative(map.line_height as f32))
            .child(make_line(before_basis))
            .child(inner)
            .child(make_line(after_basis))
    }
}
