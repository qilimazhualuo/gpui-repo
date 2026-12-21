//! antd 风格 Space 间距组件。
//!
//! 对齐 antd `Space`：水平 / 垂直排列、预设与自定义间距（支持双轴独立间距）、
//! 对齐方式、自动换行以及分隔符（`separator` / 旧版 `split`）。

use std::rc::Rc;
use std::sync::Arc;

use gpui::base::StyledExt as _;
use gpui::{
    div, px, AnyElement, App, Div, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    StyleRefinement, Window,
};

use crate::theme::{self, GlobalToken};

/// 排列方向（对齐 antd `orientation`，兼容旧版 `direction` / `vertical`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpaceOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// 交叉轴对齐方式（对齐 antd `align`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceAlign {
    Start,
    End,
    Center,
    Baseline,
    Stretch,
}

/// 间距大小（对齐 antd `SpaceSize`）。
///
/// 预设尺寸来自全局 Token：`small = paddingXS`、`middle / medium = padding`、
/// `large = paddingLG`；也支持自定义像素值。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SpaceSize {
    #[default]
    Small,
    Middle,
    /// antd 6.x 的 `medium` 写法，与 `Middle` 等价。
    Medium,
    Large,
    Custom(f64),
}

impl SpaceSize {
    pub fn custom(value: f64) -> Self {
        Self::Custom(value)
    }

    fn resolve(self, token: &GlobalToken) -> f32 {
        match self {
            SpaceSize::Small => token.alias.padding_xs as f32,
            SpaceSize::Middle | SpaceSize::Medium => token.alias.padding as f32,
            SpaceSize::Large => token.alias.padding_lg as f32,
            SpaceSize::Custom(value) => value as f32,
        }
    }
}

impl From<f64> for SpaceSize {
    fn from(value: f64) -> Self {
        Self::Custom(value)
    }
}

impl From<f32> for SpaceSize {
    fn from(value: f32) -> Self {
        Self::Custom(value as f64)
    }
}

impl From<i32> for SpaceSize {
    fn from(value: i32) -> Self {
        Self::Custom(value as f64)
    }
}

impl From<u16> for SpaceSize {
    fn from(value: u16) -> Self {
        Self::Custom(value as f64)
    }
}

/// 水平 + 垂直双轴间距（对齐 antd `size: [horizontalSize, verticalSize]`）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SpaceGap {
    pub horizontal: SpaceSize,
    pub vertical: SpaceSize,
}

impl SpaceGap {
    pub const fn same(size: SpaceSize) -> Self {
        Self {
            horizontal: size,
            vertical: size,
        }
    }

    pub const fn xy(horizontal: SpaceSize, vertical: SpaceSize) -> Self {
        Self {
            horizontal,
            vertical,
        }
    }

    fn resolve(self, token: &GlobalToken) -> (f32, f32) {
        (
            self.horizontal.resolve(token),
            self.vertical.resolve(token),
        )
    }
}

impl From<SpaceSize> for SpaceGap {
    fn from(size: SpaceSize) -> Self {
        Self::same(size)
    }
}

impl From<f64> for SpaceGap {
    fn from(value: f64) -> Self {
        Self::same(SpaceSize::Custom(value))
    }
}

impl From<f32> for SpaceGap {
    fn from(value: f32) -> Self {
        Self::same(SpaceSize::Custom(value as f64))
    }
}

impl From<i32> for SpaceGap {
    fn from(value: i32) -> Self {
        Self::same(SpaceSize::Custom(value as f64))
    }
}

impl From<u16> for SpaceGap {
    fn from(value: u16) -> Self {
        Self::same(SpaceSize::Custom(value as f64))
    }
}

impl From<(SpaceSize, SpaceSize)> for SpaceGap {
    fn from((horizontal, vertical): (SpaceSize, SpaceSize)) -> Self {
        Self::xy(horizontal, vertical)
    }
}

impl From<(f64, f64)> for SpaceGap {
    fn from((horizontal, vertical): (f64, f64)) -> Self {
        Self::xy(SpaceSize::Custom(horizontal), SpaceSize::Custom(vertical))
    }
}

impl From<(i32, i32)> for SpaceGap {
    fn from((horizontal, vertical): (i32, i32)) -> Self {
        Self::xy(
            SpaceSize::Custom(horizontal as f64),
            SpaceSize::Custom(vertical as f64),
        )
    }
}

impl From<(u16, u16)> for SpaceGap {
    fn from((horizontal, vertical): (u16, u16)) -> Self {
        Self::xy(
            SpaceSize::Custom(horizontal as f64),
            SpaceSize::Custom(vertical as f64),
        )
    }
}

/// 子元素之间的分隔符（对齐 antd `separator` / 旧版 `split`）。
#[derive(Clone)]
enum SpaceSeparator {
    Text(SharedString),
    /// 分隔符需要在每两个子元素之间重复渲染，因此保存为可重复调用的工厂。
    Element(Rc<dyn Fn() -> AnyElement>),
}

impl SpaceSeparator {
    fn render(&self) -> AnyElement {
        match self {
            SpaceSeparator::Text(text) => div()
                .flex_shrink_0()
                .child(text.clone())
                .into_any_element(),
            SpaceSeparator::Element(factory) => div()
                .flex_shrink_0()
                .child(factory())
                .into_any_element(),
        }
    }
}

/// antd Space。用法：
/// ```ignore
/// Space::new()
///     .child(Button::new("Primary").primary())
///     .child(Button::new("Default"))
///
/// Space::new().vertical().size(SpaceSize::Middle).children(items)
///
/// Space::new()
///     .wrap()
///     .size((SpaceSize::Custom(8.), SpaceSize::Custom(16.)))
///     .children(buttons)
///
/// Space::new()
///     .separator_with(|| Divider::new().vertical())
///     .children(links)
/// ```
#[derive(IntoElement)]
pub struct Space {
    orientation: SpaceOrientation,
    align: Option<SpaceAlign>,
    size: SpaceGap,
    wrap: bool,
    separator: Option<SpaceSeparator>,
    children: Vec<AnyElement>,
    theme: Option<Arc<GlobalToken>>,
    style: StyleRefinement,
}

impl Default for Space {
    fn default() -> Self {
        Self::new()
    }
}

impl Space {
    pub fn new() -> Self {
        Self {
            orientation: SpaceOrientation::Horizontal,
            align: None,
            size: SpaceGap::same(SpaceSize::Small),
            wrap: false,
            separator: None,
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

    /// 设置排列方向（对齐 antd `orientation`）。
    pub fn orientation(mut self, orientation: SpaceOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// 旧版 antd `direction` 构造器，等价于 [`Self::orientation`]。
    pub fn direction(self, orientation: SpaceOrientation) -> Self {
        self.orientation(orientation)
    }

    /// 切换为垂直排列。
    pub fn vertical(mut self) -> Self {
        self.orientation = SpaceOrientation::Vertical;
        self
    }

    /// 切换为水平排列。
    pub fn horizontal(mut self) -> Self {
        self.orientation = SpaceOrientation::Horizontal;
        self
    }

    /// 对齐旧版 antd `vertical` 布尔属性。
    pub fn set_vertical(mut self, vertical: bool) -> Self {
        self.orientation = if vertical {
            SpaceOrientation::Vertical
        } else {
            SpaceOrientation::Horizontal
        };
        self
    }

    /// 设置交叉轴对齐方式（对齐 antd `align`）。
    ///
    /// 水平方向未设置时默认居中对齐；垂直方向未设置时保持默认伸展（stretch）。
    pub fn align(mut self, align: SpaceAlign) -> Self {
        self.align = Some(align);
        self
    }

    pub fn align_start(mut self) -> Self {
        self.align = Some(SpaceAlign::Start);
        self
    }

    pub fn align_end(mut self) -> Self {
        self.align = Some(SpaceAlign::End);
        self
    }

    pub fn align_center(mut self) -> Self {
        self.align = Some(SpaceAlign::Center);
        self
    }

    pub fn align_baseline(mut self) -> Self {
        self.align = Some(SpaceAlign::Baseline);
        self
    }

    pub fn align_stretch(mut self) -> Self {
        self.align = Some(SpaceAlign::Stretch);
        self
    }

    /// 设置间距（对齐 antd `size`），支持预设、像素值及 `[水平, 垂直]` 元组。
    pub fn size(mut self, size: impl Into<SpaceGap>) -> Self {
        self.size = size.into();
        self
    }

    /// 设置水平与垂直独立的间距。
    pub fn size_xy(
        mut self,
        horizontal: impl Into<SpaceSize>,
        vertical: impl Into<SpaceSize>,
    ) -> Self {
        self.size = SpaceGap::xy(horizontal.into(), vertical.into());
        self
    }

    pub fn small(mut self) -> Self {
        self.size = SpaceGap::same(SpaceSize::Small);
        self
    }

    pub fn middle(mut self) -> Self {
        self.size = SpaceGap::same(SpaceSize::Middle);
        self
    }

    /// antd 6.x 的 `medium` 写法，与 [`Self::middle`] 等价。
    pub fn medium(self) -> Self {
        self.middle()
    }

    pub fn large(mut self) -> Self {
        self.size = SpaceGap::same(SpaceSize::Large);
        self
    }

    /// 同时设置水平与垂直方向的自定义像素间距。
    pub fn size_px(mut self, value: f64) -> Self {
        self.size = SpaceGap::same(SpaceSize::Custom(value));
        self
    }

    /// 开启自动换行（对应 antd `<Space wrap>`）。
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    pub fn nowrap(mut self) -> Self {
        self.wrap = false;
        self
    }

    pub fn set_wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// 设置子元素之间的文本分隔符（对齐 antd `separator`）。
    pub fn separator(mut self, separator: impl Into<SharedString>) -> Self {
        self.separator = Some(SpaceSeparator::Text(separator.into()));
        self
    }

    /// 设置子元素之间的自定义分隔元素工厂（对齐 antd `separator` 传入 ReactNode）。
    ///
    /// 工厂会在每两个相邻子元素之间各调用一次。
    pub fn separator_with<E, F>(mut self, separator: F) -> Self
    where
        E: IntoElement,
        F: Fn() -> E + 'static,
    {
        self.separator = Some(SpaceSeparator::Element(Rc::new(move || {
            separator().into_any_element()
        })));
        self
    }

    /// 旧版 antd `split` 构造器，等价于 [`Self::separator`]。
    pub fn split(self, separator: impl Into<SharedString>) -> Self {
        self.separator(separator)
    }

    /// 旧版 antd `split` 构造器（自定义元素工厂），等价于 [`Self::separator_with`]。
    pub fn split_with<E, F>(self, split: F) -> Self
    where
        E: IntoElement,
        F: Fn() -> E + 'static,
    {
        self.separator_with(split)
    }

    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }

    fn resolved_align(&self) -> Option<SpaceAlign> {
        match (self.align, self.orientation) {
            (Some(align), _) => Some(align),
            (None, SpaceOrientation::Horizontal) => Some(SpaceAlign::Center),
            (None, SpaceOrientation::Vertical) => None,
        }
    }
}

impl Styled for Space {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn apply_align(el: Div, align: Option<SpaceAlign>) -> Div {
    match align {
        None => el,
        Some(SpaceAlign::Start) => el.items_start(),
        Some(SpaceAlign::End) => el.items_end(),
        Some(SpaceAlign::Center) => el.items_center(),
        Some(SpaceAlign::Baseline) => el.items_baseline(),
        Some(SpaceAlign::Stretch) => el.items_stretch(),
    }
}

impl RenderOnce for Space {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let align = self.resolved_align();
        let Self {
            orientation,
            size,
            wrap,
            separator,
            children,
            theme,
            style,
            ..
        } = self;
        let token = theme.unwrap_or_else(|| theme::current(cx));
        let (horizontal_gap, vertical_gap) = size.resolve(&token);

        let mut el = div().flex();
        el = match orientation {
            SpaceOrientation::Horizontal => el.flex_row(),
            SpaceOrientation::Vertical => el.flex_col(),
        };
        el = if wrap { el.flex_wrap() } else { el.flex_nowrap() };
        el = apply_align(el, align);
        el = el
            .gap_x(px(horizontal_gap))
            .gap_y(px(vertical_gap))
            .refine_style(&style);

        let total = children.len();
        let mut rendered = Vec::with_capacity(total.saturating_mul(2));
        let vertical_stretch =
            orientation == SpaceOrientation::Vertical && align == Some(SpaceAlign::Stretch);
        for (index, child) in children.into_iter().enumerate() {
            let mut item = div().flex();
            if vertical_stretch {
                item = item.flex_col();
            }
            rendered.push(item.child(child).into_any_element());
            if index + 1 < total {
                if let Some(separator) = &separator {
                    rendered.push(separator.render());
                }
            }
        }

        el.children(rendered)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Algorithm, ThemeConfig};

    #[test]
    fn size_presets_resolve_from_alias_tokens() {
        let token = GlobalToken::resolve(&ThemeConfig::default());
        assert_eq!(SpaceSize::Small.resolve(&token), 8.);
        assert_eq!(SpaceSize::Middle.resolve(&token), 16.);
        assert_eq!(SpaceSize::Medium.resolve(&token), 16.);
        assert_eq!(SpaceSize::Large.resolve(&token), 24.);
        assert_eq!(SpaceSize::Custom(12.).resolve(&token), 12.);
    }

    #[test]
    fn gap_accepts_presets_numbers_and_pairs() {
        let token = GlobalToken::resolve(&ThemeConfig::default());
        assert_eq!(SpaceGap::from(SpaceSize::Middle).resolve(&token), (16., 16.));
        assert_eq!(SpaceGap::from(20.).resolve(&token), (20., 20.));
        assert_eq!(SpaceGap::from(20_i32).resolve(&token), (20., 20.));
        assert_eq!(SpaceGap::from((8_u16, 16_u16)).resolve(&token), (8., 16.));
        assert_eq!(SpaceGap::from((8., 16.)).resolve(&token), (8., 16.));
        assert_eq!(
            SpaceGap::from((SpaceSize::Small, SpaceSize::Large)).resolve(&token),
            (8., 24.)
        );
    }

    #[test]
    fn defaults_match_antd_space() {
        let space = Space::new();
        assert_eq!(space.orientation, SpaceOrientation::Horizontal);
        assert_eq!(space.size, SpaceGap::same(SpaceSize::Small));
        assert!(!space.wrap);
        assert_eq!(space.resolved_align(), Some(SpaceAlign::Center));

        let vertical = Space::new().vertical();
        assert_eq!(vertical.resolved_align(), None);
        assert_eq!(vertical.middle().size, SpaceGap::same(SpaceSize::Middle));
    }

    #[test]
    fn compact_algorithm_shrinks_space_presets() {
        let config = ThemeConfig {
            algorithm: vec![Algorithm::Compact],
            ..Default::default()
        };
        let token = GlobalToken::resolve(&config);
        let (small, _) = SpaceGap::same(SpaceSize::Small).resolve(&token);
        assert!(small < 8.);
    }
}
