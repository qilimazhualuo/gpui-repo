use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    App, Hsla, IntoElement, RenderOnce, StyleRefinement, Styled, TimedTransformation,
    Transformation, Window, radians, svg,
};

/// 图标主题，对应 antd 图标组件后缀 `Outlined` / `Filled` / `TwoTone`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconTheme {
    Outlined,
    Filled,
    TwoTone,
}

impl IconTheme {
    /// 主题名（与 antd SVG 目录名一致）。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Outlined => "outlined",
            Self::Filled => "filled",
            Self::TwoTone => "twotone",
        }
    }
}

/// 可配置的图标元素。
///
/// 通过具体图标组件的 `::new()`（如 `SearchOutlined::new()`）或 [`crate::find`] 创建。
#[derive(Clone, gpui::IntoElement)]
pub struct Icon {
    svg: &'static str,
    style: StyleRefinement,
    text_color: Option<Hsla>,
    rotate_degrees: f32,
    spin: bool,
}

impl Icon {
    /// 由原始 SVG 字符串创建图标。
    #[track_caller]
    pub fn from_svg(svg: &'static str) -> Self {
        Self {
            svg,
            style: StyleRefinement::default(),
            text_color: None,
            rotate_degrees: 0.0,
            spin: false,
        }
    }

    /// 由原始 SVG 字符串创建图标（[`Self::from_svg`] 的别名）。
    #[track_caller]
    pub fn new(svg: &'static str) -> Self {
        Self::from_svg(svg)
    }

    /// 设置图标颜色（等价于 antd 的 `style={{ color }}`）。
    pub fn text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.text_color = Some(color.into());
        self
    }

    /// 顺时针旋转指定角度，对应 antd 的 `rotate` 属性。
    pub fn rotate(mut self, degrees: f32) -> Self {
        self.rotate_degrees = degrees;
        self
    }

    /// 是否持续旋转，对应 antd 的 `spin` 属性（loading 常用）。
    pub fn spin(mut self, spin: bool) -> Self {
        self.spin = spin;
        self
    }

    /// 开关旋转动画。
    pub fn spinning(self) -> Self {
        self.spin(true)
    }

    /// 按图标名（kebab-case，如 `search`）和主题查找图标。
    pub fn find(name: &str, theme: IconTheme) -> Option<Self> {
        crate::find(name, theme)
    }
}

impl Styled for Icon {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            svg: svg_source,
            style,
            text_color,
            rotate_degrees,
            spin,
        } = self;

        let text_size = window.text_style().font_size.to_pixels(window.rem_size());
        let fallback_color = window.text_style().color;
        let has_size = style.size.width.is_some() || style.size.height.is_some();

        let rotation = Transformation::default()
            .with_rotation(radians(rotate_degrees.to_radians()));

        let el = svg()
            .data(svg_source.as_bytes())
            .flex_shrink_0()
            .map(|mut this| {
                *this.style() = style;
                this
            })
            .text_color(text_color.unwrap_or(fallback_color))
            .when(!has_size, |this| this.size(text_size));

        if spin {
            el.with_timed_transformation(TimedTransformation::rotation(
                Duration::from_secs(1),
                rotation,
            ))
        } else if rotate_degrees != 0.0 {
            el.with_transformation(rotation)
        } else {
            el
        }
    }
}
