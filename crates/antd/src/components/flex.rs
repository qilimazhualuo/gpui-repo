//! antd 风格 Flex 弹性布局组件。
//!
//! 对齐 antd `Flex`：基于 GPUI 的 flex 布局，不引入额外包裹元素，
//! 支持方向、主轴 / 交叉轴对齐、换行、预设 / 自定义 gap 以及 flex 项属性。

use std::sync::Arc;

use gpui::{
    div, px, relative, App, Div, IntoElement, Length, ParentElement, RenderOnce, StyleRefinement,
    Styled, Window,
};

use crate::theme::{self, GlobalToken};
use gpui::base::StyledExt as _;

/// 主轴方向（对齐 antd `orientation`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// 主轴对齐方式（对齐 CSS `justify-content`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexJustify {
    #[default]
    Normal,
    Start,
    End,
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// 交叉轴对齐方式（对齐 CSS `align-items`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexAlign {
    /// CSS `normal`（水平布局下等价于 stretch）。
    #[default]
    Normal,
    Start,
    End,
    FlexStart,
    FlexEnd,
    Center,
    Baseline,
    Stretch,
}

/// 换行方式（对齐 CSS `flex-wrap`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlexWrap {
    #[default]
    NoWrap,
    Wrap,
    WrapReverse,
}

/// 子元素间距（对齐 antd `gap`）。
///
/// 预设尺寸来自全局 Token：`small = paddingXS`、`medium / middle = padding`、
/// `large = paddingLG`；也支持自定义像素值。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum FlexGap {
    Small,
    #[default]
    Medium,
    /// antd 5.x 的 `middle` 写法，与 `Medium` 等价。
    Middle,
    Large,
    Custom(f64),
}

impl FlexGap {
    pub fn custom(value: f64) -> Self {
        Self::Custom(value)
    }

    fn resolve(self, token: &GlobalToken) -> f32 {
        match self {
            FlexGap::Small => token.alias.padding_xs as f32,
            FlexGap::Medium | FlexGap::Middle => token.alias.padding as f32,
            FlexGap::Large => token.alias.padding_lg as f32,
            FlexGap::Custom(value) => value as f32,
        }
    }
}

impl From<f64> for FlexGap {
    fn from(value: f64) -> Self {
        Self::Custom(value)
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct FlexItemStyle {
    grow: Option<f32>,
    shrink: Option<f32>,
    basis: Option<Length>,
}

/// antd Flex。用法：
/// ```ignore
/// Flex::new()
///     .gap(FlexGap::Small)
///     .justify(FlexJustify::Center)
///     .align(FlexAlign::Center)
///     .child(Button::new("Primary").primary())
///     .child(Button::new("Default"))
///
/// Flex::new().vertical().gap(FlexGap::Medium).children(items)
/// ```
#[derive(IntoElement)]
pub struct Flex {
    orientation: FlexOrientation,
    wrap: FlexWrap,
    justify: FlexJustify,
    align: FlexAlign,
    gap: Option<FlexGap>,
    item: FlexItemStyle,
    children: Vec<gpui::AnyElement>,
    theme: Option<Arc<GlobalToken>>,
    style: StyleRefinement,
}

impl Default for Flex {
    fn default() -> Self {
        Self::new()
    }
}

impl Flex {
    pub fn new() -> Self {
        Self {
            orientation: FlexOrientation::Horizontal,
            wrap: FlexWrap::NoWrap,
            justify: FlexJustify::Normal,
            align: FlexAlign::Normal,
            gap: None,
            item: FlexItemStyle::default(),
            children: Vec::new(),
            theme: None,
            style: StyleRefinement::default(),
        }
    }

    /// 添加子元素。
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// 批量添加子元素。
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(|c| c.into_any_element()));
        self
    }

    /// 设置方向（对齐 antd `orientation`）。
    pub fn orientation(mut self, orientation: FlexOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// 切换为垂直方向。
    pub fn vertical(mut self) -> Self {
        self.orientation = FlexOrientation::Vertical;
        self
    }

    /// 切换为水平方向。
    pub fn horizontal(mut self) -> Self {
        self.orientation = FlexOrientation::Horizontal;
        self
    }

    /// 对齐 antd `vertical` 布尔属性。
    pub fn set_vertical(mut self, vertical: bool) -> Self {
        self.orientation = if vertical {
            FlexOrientation::Vertical
        } else {
            FlexOrientation::Horizontal
        };
        self
    }

    /// 设置主轴对齐方式（对齐 antd `justify`）。
    pub fn justify(mut self, justify: FlexJustify) -> Self {
        self.justify = justify;
        self
    }

    pub fn justify_start(mut self) -> Self {
        self.justify = FlexJustify::Start;
        self
    }

    pub fn justify_end(mut self) -> Self {
        self.justify = FlexJustify::End;
        self
    }

    pub fn justify_center(mut self) -> Self {
        self.justify = FlexJustify::Center;
        self
    }

    pub fn justify_between(mut self) -> Self {
        self.justify = FlexJustify::SpaceBetween;
        self
    }

    pub fn justify_around(mut self) -> Self {
        self.justify = FlexJustify::SpaceAround;
        self
    }

    pub fn justify_evenly(mut self) -> Self {
        self.justify = FlexJustify::SpaceEvenly;
        self
    }

    /// 设置交叉轴对齐方式（对齐 antd `align`）。
    pub fn align(mut self, align: FlexAlign) -> Self {
        self.align = align;
        self
    }

    pub fn align_start(mut self) -> Self {
        self.align = FlexAlign::Start;
        self
    }

    pub fn align_end(mut self) -> Self {
        self.align = FlexAlign::End;
        self
    }

    pub fn align_center(mut self) -> Self {
        self.align = FlexAlign::Center;
        self
    }

    pub fn align_baseline(mut self) -> Self {
        self.align = FlexAlign::Baseline;
        self
    }

    pub fn align_stretch(mut self) -> Self {
        self.align = FlexAlign::Stretch;
        self
    }

    /// 设置间距（对齐 antd `gap`）。
    pub fn gap(mut self, gap: impl Into<FlexGap>) -> Self {
        self.gap = Some(gap.into());
        self
    }

    pub fn gap_small(mut self) -> Self {
        self.gap = Some(FlexGap::Small);
        self
    }

    pub fn gap_medium(mut self) -> Self {
        self.gap = Some(FlexGap::Medium);
        self
    }

    pub fn gap_large(mut self) -> Self {
        self.gap = Some(FlexGap::Large);
        self
    }

    pub fn gap_px(mut self, value: f64) -> Self {
        self.gap = Some(FlexGap::Custom(value));
        self
    }

    /// 开启自动换行（对应 antd `<Flex wrap>`）。
    pub fn wrap(mut self) -> Self {
        self.wrap = FlexWrap::Wrap;
        self
    }

    pub fn wrap_reverse(mut self) -> Self {
        self.wrap = FlexWrap::WrapReverse;
        self
    }

    pub fn nowrap(mut self) -> Self {
        self.wrap = FlexWrap::NoWrap;
        self
    }

    /// 直接设置换行模式。
    pub fn wrap_mode(mut self, wrap: FlexWrap) -> Self {
        self.wrap = wrap;
        self
    }

    /// 对齐 antd `flex` 属性：`flex: 1`。
    pub fn flex_1(mut self) -> Self {
        self.item.grow = Some(1.);
        self.item.shrink = Some(1.);
        self.item.basis = Some(relative(0.).into());
        self
    }

    /// 对齐 antd `flex` 属性：`flex: auto`。
    pub fn flex_auto(mut self) -> Self {
        self.item.grow = Some(1.);
        self.item.shrink = Some(1.);
        self.item.basis = Some(Length::Auto);
        self
    }

    /// 对齐 antd `flex` 属性：`flex: initial`。
    pub fn flex_initial(mut self) -> Self {
        self.item.grow = Some(0.);
        self.item.shrink = Some(1.);
        self.item.basis = Some(Length::Auto);
        self
    }

    /// 对齐 antd `flex` 属性：`flex: none`。
    pub fn flex_none(mut self) -> Self {
        self.item.grow = Some(0.);
        self.item.shrink = Some(0.);
        self.item.basis = Some(Length::Auto);
        self
    }

    pub fn flex_grow(mut self, grow: f32) -> Self {
        self.item.grow = Some(grow);
        self
    }

    pub fn flex_shrink(mut self, shrink: f32) -> Self {
        self.item.shrink = Some(shrink);
        self
    }

    pub fn flex_basis(mut self, basis: impl Into<Length>) -> Self {
        self.item.basis = Some(basis.into());
        self
    }

    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }
}

impl Styled for Flex {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn apply_justify(el: Div, justify: FlexJustify) -> Div {
    match justify {
        FlexJustify::Normal => el,
        FlexJustify::Start | FlexJustify::FlexStart => el.justify_start(),
        FlexJustify::End | FlexJustify::FlexEnd => el.justify_end(),
        FlexJustify::Center => el.justify_center(),
        FlexJustify::SpaceBetween => el.justify_between(),
        FlexJustify::SpaceAround => el.justify_around(),
        FlexJustify::SpaceEvenly => el.justify_evenly(),
    }
}

fn apply_align(el: Div, align: FlexAlign) -> Div {
    match align {
        FlexAlign::Normal => el,
        FlexAlign::Start | FlexAlign::FlexStart => el.items_start(),
        FlexAlign::End | FlexAlign::FlexEnd => el.items_end(),
        FlexAlign::Center => el.items_center(),
        FlexAlign::Baseline => el.items_baseline(),
        FlexAlign::Stretch => el.items_stretch(),
    }
}

fn apply_wrap(el: Div, wrap: FlexWrap) -> Div {
    match wrap {
        FlexWrap::NoWrap => el.flex_nowrap(),
        FlexWrap::Wrap => el.flex_wrap(),
        FlexWrap::WrapReverse => el.flex_wrap_reverse(),
    }
}

impl RenderOnce for Flex {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let token = self.theme.unwrap_or_else(|| theme::current(cx));

        let mut el = div().flex();
        el = match self.orientation {
            FlexOrientation::Horizontal => el.flex_row(),
            FlexOrientation::Vertical => el.flex_col(),
        };
        el = apply_wrap(el, self.wrap);
        el = apply_justify(el, self.justify);
        el = apply_align(el, self.align);

        if let Some(gap) = self.gap {
            el = el.gap(px(gap.resolve(&token)));
        }
        if let Some(grow) = self.item.grow {
            el = el.flex_grow(grow);
        }
        if let Some(shrink) = self.item.shrink {
            el = el.flex_shrink(shrink);
        }
        if let Some(basis) = self.item.basis {
            el = el.flex_basis(basis);
        }
        el = el.refine_style(&self.style);

        el.children(self.children)
    }
}
