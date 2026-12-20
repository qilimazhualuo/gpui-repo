//! antd 风格 Divider 分割线：水平 / 垂直、标题位置、尺寸、plain、solid / dashed / dotted。

use std::sync::Arc;

use gpui::prelude::*;
use gpui::{
    canvas, div, fill, point, px, relative, size, App, Bounds, Canvas, FontWeight, Hsla,
    IntoElement, RenderOnce, SharedString, Styled, Window,
};

use crate::theme::{self, DividerToken, GlobalToken};

/// 分割线方向（对齐 antd `orientation`，兼容旧版 `type`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DividerOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// 旧版 antd `type` 别名，保留向后兼容。
pub type DividerType = DividerOrientation;

/// 文字位置（对齐 antd `titlePlacement`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DividerTitlePlacement {
    Start,
    #[default]
    Center,
    End,
}

/// 分割线变体（对齐 antd `variant`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DividerVariant {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

/// 水平分割线的间距尺寸（对齐 antd `size`，仅水平方向生效）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DividerSize {
    Small,
    #[default]
    Medium,
    /// antd 5.x 的 `middle` 写法，与 `Medium` 等价。
    Middle,
    Large,
}

impl DividerSize {
    fn horizontal_margin(self, token: &GlobalToken, with_text: bool) -> f32 {
        match self {
            DividerSize::Small => token.alias.margin_xs as f32,
            DividerSize::Medium | DividerSize::Middle => token.alias.margin as f32,
            DividerSize::Large => {
                if with_text {
                    token.alias.margin as f32
                } else {
                    token.alias.margin_lg as f32
                }
            }
        }
    }
}

/// antd Divider。用法：
/// ```ignore
/// Divider::new()
/// Divider::new().text("Text")
/// Divider::new().text("Left Text").start()
/// Divider::new().text("Right Text").end()
/// Divider::new().vertical()
/// Divider::new().text("Dashed").variant(DividerVariant::Dashed)
/// Divider::new().size(DividerSize::Small)
/// ```
#[derive(IntoElement)]
pub struct Divider {
    orientation: DividerOrientation,
    title_placement: DividerTitlePlacement,
    orientation_margin: Option<f64>,
    variant: DividerVariant,
    size: Option<DividerSize>,
    plain: bool,
    text: Option<SharedString>,
    theme: Option<Arc<GlobalToken>>,
    component_token: Option<DividerToken>,
}

impl Default for Divider {
    fn default() -> Self {
        Self::new()
    }
}

impl Divider {
    pub fn new() -> Self {
        Self {
            orientation: DividerOrientation::Horizontal,
            title_placement: DividerTitlePlacement::Center,
            orientation_margin: None,
            variant: DividerVariant::Solid,
            size: None,
            plain: false,
            text: None,
            theme: None,
            component_token: None,
        }
    }

    /// 快速创建带文字的水平分割线。
    pub fn with_text(text: impl Into<SharedString>) -> Self {
        Self::new().text(text)
    }

    /// 设置方向（对齐 antd `orientation`）。
    pub fn orientation(mut self, orientation: DividerOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// 旧版 antd `type` 构造器，等价于 [`Self::orientation`]。
    pub fn type_(self, ty: DividerType) -> Self {
        self.orientation(ty)
    }

    pub fn horizontal(mut self) -> Self {
        self.orientation = DividerOrientation::Horizontal;
        self
    }

    pub fn vertical(mut self) -> Self {
        self.orientation = DividerOrientation::Vertical;
        self
    }

    /// 设置文字位置（对齐 antd `titlePlacement`）。
    pub fn title_placement(mut self, placement: DividerTitlePlacement) -> Self {
        self.title_placement = placement;
        self
    }

    pub fn start(mut self) -> Self {
        self.title_placement = DividerTitlePlacement::Start;
        self
    }

    /// 旧版 antd `titlePlacement="left"` 别名。
    pub fn left(self) -> Self {
        self.start()
    }

    pub fn center(mut self) -> Self {
        self.title_placement = DividerTitlePlacement::Center;
        self
    }

    pub fn end(mut self) -> Self {
        self.title_placement = DividerTitlePlacement::End;
        self
    }

    /// 旧版 antd `titlePlacement="right"` 别名。
    pub fn right(self) -> Self {
        self.end()
    }

    /// 设置变体（对齐 antd `variant`）。
    pub fn variant(mut self, variant: DividerVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn solid(mut self) -> Self {
        self.variant = DividerVariant::Solid;
        self
    }

    pub fn dashed(mut self) -> Self {
        self.variant = DividerVariant::Dashed;
        self
    }

    pub fn dotted(mut self) -> Self {
        self.variant = DividerVariant::Dotted;
        self
    }

    /// 设置水平分割线间距尺寸（对齐 antd `size`）。
    pub fn size(mut self, size: DividerSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn small(mut self) -> Self {
        self.size = Some(DividerSize::Small);
        self
    }

    pub fn medium(mut self) -> Self {
        self.size = Some(DividerSize::Medium);
        self
    }

    pub fn large(mut self) -> Self {
        self.size = Some(DividerSize::Large);
        self
    }

    /// 正文样式文字（对齐 antd `plain`）。
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    /// 文字与最近边缘的间距（单位：px，对齐旧版 antd `orientationMargin`）。
    ///
    /// 仅在 `start` / `end` 位置生效；设置后短边轨道宽度为 0。
    pub fn orientation_margin(mut self, margin: f64) -> Self {
        self.orientation_margin = Some(margin);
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

    /// 直接覆盖组件级 Token（不经过全局 ThemeConfig，便于局部预览）。
    pub fn component_token(mut self, token: DividerToken) -> Self {
        self.component_token = Some(token);
        self
    }
}

/// 水平轨道（实线 / 虚线 / 点线）。
fn horizontal_rail(color: Hsla, line_width: f32, variant: DividerVariant) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let total = f32::from(bounds.size.width);
            if total <= 0. {
                return;
            }
            let y = bounds.origin.y + px((f32::from(bounds.size.height) - line_width) / 2.);
            let origin_x = bounds.origin.x;

            let mut paint_segment = |x: f32, w: f32, radius: f32| {
                let rect = Bounds::new(
                    point(origin_x + px(x), y),
                    size(px(w), px(line_width)),
                );
                let quad = fill(rect, color);
                window.paint_quad(if radius > 0. {
                    quad.corner_radii(px(radius))
                } else {
                    quad
                });
            };

            match variant {
                DividerVariant::Solid => paint_segment(0., total, 0.),
                DividerVariant::Dashed => {
                    let dash = (line_width * 4.).max(4.);
                    let gap = (line_width * 3.).max(3.);
                    let mut x = 0.;
                    while x < total {
                        paint_segment(x, dash.min(total - x), 0.);
                        x += dash + gap;
                    }
                }
                DividerVariant::Dotted => {
                    let dot = line_width.max(1.);
                    let gap = (line_width * 2.).max(2.);
                    let mut x = 0.;
                    while x < total {
                        paint_segment(x, dot.min(total - x), dot / 2.);
                        x += dot + gap;
                    }
                }
            }
        },
    )
}

/// 垂直轨道（实线 / 虚线 / 点线）。
fn vertical_rail(color: Hsla, line_width: f32, variant: DividerVariant) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let total = f32::from(bounds.size.height);
            if total <= 0. {
                return;
            }
            let x = bounds.origin.x + px((f32::from(bounds.size.width) - line_width) / 2.);
            let origin_y = bounds.origin.y;

            let mut paint_segment = |y: f32, h: f32, radius: f32| {
                let rect = Bounds::new(
                    point(x, origin_y + px(y)),
                    size(px(line_width), px(h)),
                );
                let quad = fill(rect, color);
                window.paint_quad(if radius > 0. {
                    quad.corner_radii(px(radius))
                } else {
                    quad
                });
            };

            match variant {
                DividerVariant::Solid => paint_segment(0., total, 0.),
                DividerVariant::Dashed => {
                    let dash = (line_width * 4.).max(4.);
                    let gap = (line_width * 3.).max(3.);
                    let mut y = 0.;
                    while y < total {
                        paint_segment(y, dash.min(total - y), 0.);
                        y += dash + gap;
                    }
                }
                DividerVariant::Dotted => {
                    let dot = line_width.max(1.);
                    let gap = (line_width * 2.).max(2.);
                    let mut y = 0.;
                    while y < total {
                        paint_segment(y, dot.min(total - y), dot / 2.);
                        y += dot + gap;
                    }
                }
            }
        },
    )
}

/// 水平轨道在 flex 容器中的尺寸样式。
fn rail_style(rail: Canvas<()>, basis: Option<f32>, height: f32) -> impl IntoElement {
    match basis {
        Some(basis) => rail
            .flex_basis(relative(basis))
            .flex_grow(0.)
            .flex_shrink(1.)
            .min_w(px(0.))
            .h(px(height)),
        None => rail.w_full().h(px(height)),
    }
}

impl RenderOnce for Divider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let token = self.theme.unwrap_or_else(|| theme::current(cx));
        let config = cx
            .try_global::<theme::AntTheme>()
            .map(|t| t.config.clone())
            .unwrap_or_default();
        let component_token = self
            .component_token
            .unwrap_or_else(|| token.divider_token(&config));

        let line_color = token.alias.color_split.to_hsla();
        let line_width = token.seed.line_width as f32;

        // —— 垂直分割线（文字在垂直模式下不渲染，对齐 antd） ——
        if self.orientation == DividerOrientation::Vertical {
            let height = (token.map.font_size * 0.9) as f32;
            return div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .mx(px(component_token.vertical_margin_inline as f32))
                .child(
                    vertical_rail(line_color, line_width, self.variant)
                        .w(px(line_width))
                        .h(px(height)),
                );
        }

        let has_text = self.text.is_some();
        let margin_block = match self.size {
            Some(size) => size.horizontal_margin(&token, has_text),
            None => {
                if has_text {
                    token.alias.margin as f32
                } else {
                    token.alias.margin_lg as f32
                }
            }
        };

        // —— 无文字的水平分割线 ——
        let Some(text) = self.text else {
            return div().flex().w_full().items_center().my(px(margin_block)).child(
                rail_style(
                    horizontal_rail(line_color, line_width, self.variant),
                    None,
                    line_width,
                ),
            );
        };

        // —— 带文字的水平分割线 ——
        let (font_size, weight, text_color) = if self.plain {
            (
                token.map.font_size,
                FontWeight::NORMAL,
                token.map.color_text.to_hsla(),
            )
        } else {
            (
                token.map.font_size_lg,
                FontWeight(500.),
                token.alias.color_text_heading.to_hsla(),
            )
        };

        let orientation_margin = self.orientation_margin.map(|m| m as f32);
        let edge_margin = match self.title_placement {
            DividerTitlePlacement::Start => orientation_margin,
            DividerTitlePlacement::End => orientation_margin,
            DividerTitlePlacement::Center => None,
        };

        // antd: orientationMargin 只作用于 start / end，并移除短边默认轨道宽度。
        let token_margin_ratio = component_token.orientation_margin.clamp(0., 1.) as f32;
        let (before_basis, after_basis) = match self.title_placement {
            DividerTitlePlacement::Center => (0.5, 0.5),
            DividerTitlePlacement::Start => {
                if edge_margin.is_some() {
                    (0.0, 1.0)
                } else {
                    (token_margin_ratio, 1.0 - token_margin_ratio)
                }
            }
            DividerTitlePlacement::End => {
                if edge_margin.is_some() {
                    (1.0, 0.0)
                } else {
                    (1.0 - token_margin_ratio, token_margin_ratio)
                }
            }
        };

        let text_padding = (font_size as f32 * component_token.text_padding_inline as f32)
            .max(0.);

        let mut inner = div()
            .flex_shrink_0()
            .whitespace_nowrap()
            .text_size(px(font_size as f32))
            .font_weight(weight)
            .text_color(text_color)
            .child(text);

        inner = match (self.title_placement, edge_margin) {
            (DividerTitlePlacement::Start, Some(margin)) => inner
                .pl(px(0.))
                .pr(px(text_padding))
                .ml(px(margin)),
            (DividerTitlePlacement::End, Some(margin)) => inner
                .pl(px(text_padding))
                .pr(px(0.))
                .mr(px(margin)),
            _ => inner.px(px(text_padding)),
        };

        div()
            .flex()
            .w_full()
            .items_center()
            .my(px(margin_block))
            .line_height(relative(token.map.line_height as f32))
            .child(rail_style(
                horizontal_rail(line_color, line_width, self.variant),
                Some(before_basis),
                line_width,
            ))
            .child(inner)
            .child(rail_style(
                horizontal_rail(line_color, line_width, self.variant),
                Some(after_basis),
                line_width,
            ))
    }
}
