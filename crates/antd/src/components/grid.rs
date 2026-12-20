//! antd 风格 24 栅格布局组件（Grid）。
//!
//! 对齐 antd `Row` / `Col`：24 等分栅格、响应式断点、水平 / 垂直间距、
//! 偏移、推拉、排序以及 `flex` 弹性填充。

use std::sync::Arc;

use gpui::base::StyledExt as _;
use gpui::{
    div, px, relative, App, AnyElement, Div, IntoElement, Length, ParentElement, RenderOnce,
    StyleRefinement, Styled, Window,
};

use crate::theme::{self, GlobalToken};

/// 栅格总列数（对齐 antd 24 Grids System）。
pub const GRID_COLUMNS: u16 = 24;

/// 响应式断点（对齐 antd Grid 的 7 个断点）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Breakpoint {
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
    Xxl,
    Xxxl,
}

impl Breakpoint {
    pub const ALL: [Breakpoint; 7] = [
        Breakpoint::Xs,
        Breakpoint::Sm,
        Breakpoint::Md,
        Breakpoint::Lg,
        Breakpoint::Xl,
        Breakpoint::Xxl,
        Breakpoint::Xxxl,
    ];

    /// 断点名称（`xs` / `sm` / ...）。
    pub fn as_str(self) -> &'static str {
        match self {
            Breakpoint::Xs => "xs",
            Breakpoint::Sm => "sm",
            Breakpoint::Md => "md",
            Breakpoint::Lg => "lg",
            Breakpoint::Xl => "xl",
            Breakpoint::Xxl => "xxl",
            Breakpoint::Xxxl => "xxxl",
        }
    }

    /// 断点最小宽度（默认 token 值，用于无窗口上下文的辅助判断）。
    pub fn min_width(self) -> f32 {
        match self {
            Breakpoint::Xs => 0.,
            Breakpoint::Sm => 576.,
            Breakpoint::Md => 768.,
            Breakpoint::Lg => 992.,
            Breakpoint::Xl => 1200.,
            Breakpoint::Xxl => 1600.,
            Breakpoint::Xxxl => 1920.,
        }
    }

    /// 按当前视口宽度与主题 token 解析命中的最大断点。
    pub fn from_width(width: f32, token: &GlobalToken) -> Self {
        let mut result = Breakpoint::Xs;
        for bp in Breakpoint::ALL {
            if bp == Breakpoint::Xs || width >= bp.min_width_token(token) {
                if bp != Breakpoint::Xs {
                    result = bp;
                }
            }
        }
        result
    }

    fn min_width_token(self, token: &GlobalToken) -> f32 {
        match self {
            Breakpoint::Xs => 0.,
            Breakpoint::Sm => token.alias.screen_sm_min as f32,
            Breakpoint::Md => token.alias.screen_md_min as f32,
            Breakpoint::Lg => token.alias.screen_lg_min as f32,
            Breakpoint::Xl => token.alias.screen_xl_min as f32,
            Breakpoint::Xxl => token.alias.screen_xxl_min as f32,
            Breakpoint::Xxxl => token.alias.screen_xxxl_min as f32,
        }
    }
}

/// 当前视口的断点命中表（对齐 antd `useBreakpoint` / `screens`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Screens {
    pub xs: bool,
    pub sm: bool,
    pub md: bool,
    pub lg: bool,
    pub xl: bool,
    pub xxl: bool,
    pub xxxl: bool,
}

impl Screens {
    pub fn from_width(width: f32, token: &GlobalToken) -> Self {
        Self {
            xs: width <= token.alias.screen_xs_max as f32,
            sm: width >= token.alias.screen_sm_min as f32,
            md: width >= token.alias.screen_md_min as f32,
            lg: width >= token.alias.screen_lg_min as f32,
            xl: width >= token.alias.screen_xl_min as f32,
            xxl: width >= token.alias.screen_xxl_min as f32,
            xxxl: width >= token.alias.screen_xxxl_min as f32,
        }
    }

    pub fn matches(self, breakpoint: Breakpoint) -> bool {
        match breakpoint {
            Breakpoint::Xs => self.xs,
            Breakpoint::Sm => self.sm,
            Breakpoint::Md => self.md,
            Breakpoint::Lg => self.lg,
            Breakpoint::Xl => self.xl,
            Breakpoint::Xxl => self.xxl,
            Breakpoint::Xxxl => self.xxxl,
        }
    }

    /// 当前命中的最大断点。
    pub fn current(self) -> Breakpoint {
        if self.xxxl {
            Breakpoint::Xxxl
        } else if self.xxl {
            Breakpoint::Xxl
        } else if self.xl {
            Breakpoint::Xl
        } else if self.lg {
            Breakpoint::Lg
        } else if self.md {
            Breakpoint::Md
        } else if self.sm {
            Breakpoint::Sm
        } else {
            Breakpoint::Xs
        }
    }
}

/// 响应式值：按 `xs` → `sm` → ... 逐级覆盖。
///
/// `xs` 作为默认值始终生效，更大的断点在视口宽度满足最小宽度时覆盖它，
/// 与 antd Grid 的响应式 class 层叠规则一致。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Responsive<T> {
    pub xs: Option<T>,
    pub sm: Option<T>,
    pub md: Option<T>,
    pub lg: Option<T>,
    pub xl: Option<T>,
    pub xxl: Option<T>,
    pub xxxl: Option<T>,
}

impl<T> Default for Responsive<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Responsive<T> {
    pub const fn new() -> Self {
        Self {
            xs: None,
            sm: None,
            md: None,
            lg: None,
            xl: None,
            xxl: None,
            xxxl: None,
        }
    }

    pub fn xs(mut self, value: T) -> Self {
        self.xs = Some(value);
        self
    }

    pub fn sm(mut self, value: T) -> Self {
        self.sm = Some(value);
        self
    }

    pub fn md(mut self, value: T) -> Self {
        self.md = Some(value);
        self
    }

    pub fn lg(mut self, value: T) -> Self {
        self.lg = Some(value);
        self
    }

    pub fn xl(mut self, value: T) -> Self {
        self.xl = Some(value);
        self
    }

    pub fn xxl(mut self, value: T) -> Self {
        self.xxl = Some(value);
        self
    }

    pub fn xxxl(mut self, value: T) -> Self {
        self.xxxl = Some(value);
        self
    }
}

impl<T: Copy> Responsive<T> {
    /// 按视口宽度解析响应式值。
    pub fn resolve(&self, width: f32, token: &GlobalToken) -> Option<T> {
        let mut value = self.xs;
        if width >= token.alias.screen_sm_min as f32 {
            if let Some(v) = self.sm {
                value = Some(v);
            }
        }
        if width >= token.alias.screen_md_min as f32 {
            if let Some(v) = self.md {
                value = Some(v);
            }
        }
        if width >= token.alias.screen_lg_min as f32 {
            if let Some(v) = self.lg {
                value = Some(v);
            }
        }
        if width >= token.alias.screen_xl_min as f32 {
            if let Some(v) = self.xl {
                value = Some(v);
            }
        }
        if width >= token.alias.screen_xxl_min as f32 {
            if let Some(v) = self.xxl {
                value = Some(v);
            }
        }
        if width >= token.alias.screen_xxxl_min as f32 {
            if let Some(v) = self.xxxl {
                value = Some(v);
            }
        }
        value
    }

    pub fn resolve_or(&self, width: f32, token: &GlobalToken, fallback: T) -> T {
        self.resolve(width, token).unwrap_or(fallback)
    }
}

/// 栅格间距（对齐 antd `gutter`）。
///
/// `horizontal` 控制水平间距（通过 Row 负外边距 + Col 内边距实现，
/// 与 antd 完全一致），`vertical` 控制换行后的行间距。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GutterValue {
    Px(f64),
    Responsive(Responsive<f64>),
}

impl Default for GutterValue {
    fn default() -> Self {
        Self::Px(0.)
    }
}

impl GutterValue {
    fn resolve(self, width: f32, token: &GlobalToken) -> f32 {
        match self {
            GutterValue::Px(value) => value as f32,
            GutterValue::Responsive(responsive) => {
                responsive.resolve_or(width, token, 0.) as f32
            }
        }
    }
}

impl From<f64> for GutterValue {
    fn from(value: f64) -> Self {
        Self::Px(value)
    }
}

impl From<u16> for GutterValue {
    fn from(value: u16) -> Self {
        Self::Px(value as f64)
    }
}

impl From<i32> for GutterValue {
    fn from(value: i32) -> Self {
        Self::Px(value as f64)
    }
}

impl From<Responsive<f64>> for GutterValue {
    fn from(value: Responsive<f64>) -> Self {
        Self::Responsive(value)
    }
}

/// 水平 + 垂直栅格间距。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Gutter {
    pub horizontal: GutterValue,
    pub vertical: GutterValue,
}

impl Gutter {
    pub const fn new() -> Self {
        Self {
            horizontal: GutterValue::Px(0.),
            vertical: GutterValue::Px(0.),
        }
    }

    pub fn xy(horizontal: impl Into<GutterValue>, vertical: impl Into<GutterValue>) -> Self {
        Self {
            horizontal: horizontal.into(),
            vertical: vertical.into(),
        }
    }

    fn resolve(&self, width: f32, token: &GlobalToken) -> (f32, f32) {
        (
            self.horizontal.resolve(width, token),
            self.vertical.resolve(width, token),
        )
    }
}

impl From<f64> for Gutter {
    fn from(value: f64) -> Self {
        Self {
            horizontal: GutterValue::Px(value),
            vertical: GutterValue::Px(0.),
        }
    }
}

impl From<u16> for Gutter {
    fn from(value: u16) -> Self {
        Self {
            horizontal: GutterValue::Px(value as f64),
            vertical: GutterValue::Px(0.),
        }
    }
}

impl From<i32> for Gutter {
    fn from(value: i32) -> Self {
        Self {
            horizontal: GutterValue::Px(value as f64),
            vertical: GutterValue::Px(0.),
        }
    }
}

impl From<Responsive<f64>> for Gutter {
    fn from(value: Responsive<f64>) -> Self {
        Self {
            horizontal: GutterValue::Responsive(value),
            vertical: GutterValue::Px(0.),
        }
    }
}

impl From<(f64, f64)> for Gutter {
    fn from((horizontal, vertical): (f64, f64)) -> Self {
        Self::xy(horizontal, vertical)
    }
}

impl From<(u16, u16)> for Gutter {
    fn from((horizontal, vertical): (u16, u16)) -> Self {
        Self::xy(horizontal, vertical)
    }
}

impl From<(i32, i32)> for Gutter {
    fn from((horizontal, vertical): (i32, i32)) -> Self {
        Self::xy(horizontal, vertical)
    }
}

/// Row 主轴排列方式（对齐 antd `justify`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RowJustify {
    #[default]
    Start,
    End,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// Row 交叉轴对齐方式（对齐 antd `align`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RowAlign {
    #[default]
    Top,
    Middle,
    Bottom,
    Stretch,
}

/// Col 的 `flex` 属性（对齐 antd `flex: number | 'auto' | 'none'` 等写法）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColFlex {
    /// `flex: auto` → `1 1 auto`
    Auto,
    /// `flex: none` → `0 0 auto`
    None,
    /// 数字 n → `flex: n n auto`
    Number(f32),
    /// 像素值 p → `flex: 0 0 p px`
    Px(f64),
    /// 原始 flex 声明：grow / shrink / basis。
    Custom { grow: f32, shrink: f32, basis: Length },
}

impl ColFlex {
    pub fn number(value: f32) -> Self {
        Self::Number(value)
    }

    pub fn px(value: f64) -> Self {
        Self::Px(value)
    }

    pub fn custom(grow: f32, shrink: f32, basis: impl Into<Length>) -> Self {
        Self::Custom {
            grow,
            shrink,
            basis: basis.into(),
        }
    }

    fn parts(self) -> (f32, f32, Length) {
        match self {
            ColFlex::Auto => (1., 1., Length::Auto),
            ColFlex::None => (0., 0., Length::Auto),
            ColFlex::Number(n) => (n, n, Length::Auto),
            ColFlex::Px(value) => (0., 0., px(value as f32).into()),
            ColFlex::Custom {
                grow,
                shrink,
                basis,
            } => (grow, shrink, basis),
        }
    }
}

impl From<u16> for ColFlex {
    fn from(value: u16) -> Self {
        Self::Number(value as f32)
    }
}

impl From<i32> for ColFlex {
    fn from(value: i32) -> Self {
        Self::Number(value as f32)
    }
}

/// 单个断点下的 Col 配置（对齐 antd `ColSize`）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ColSize {
    pub span: Option<u16>,
    pub offset: Option<u16>,
    pub push: Option<u16>,
    pub pull: Option<u16>,
    pub order: Option<i32>,
    pub flex: Option<ColFlex>,
}

impl ColSize {
    pub const fn new() -> Self {
        Self {
            span: None,
            offset: None,
            push: None,
            pull: None,
            order: None,
            flex: None,
        }
    }

    pub fn span(mut self, span: u16) -> Self {
        self.span = Some(span);
        self
    }

    pub fn offset(mut self, offset: u16) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn push(mut self, push: u16) -> Self {
        self.push = Some(push);
        self
    }

    pub fn pull(mut self, pull: u16) -> Self {
        self.pull = Some(pull);
        self
    }

    pub fn order(mut self, order: i32) -> Self {
        self.order = Some(order);
        self
    }

    pub fn flex(mut self, flex: impl Into<ColFlex>) -> Self {
        self.flex = Some(flex.into());
        self
    }

    pub fn flex_auto(mut self) -> Self {
        self.flex = Some(ColFlex::Auto);
        self
    }

    pub fn flex_none(mut self) -> Self {
        self.flex = Some(ColFlex::None);
        self
    }
}

impl From<u16> for ColSize {
    fn from(span: u16) -> Self {
        Self::new().span(span)
    }
}

impl From<i32> for ColSize {
    fn from(span: i32) -> Self {
        Self::new().span(span.max(0) as u16)
    }
}

#[derive(Debug, Clone, Copy)]
struct ResolvedCol {
    span: Option<u16>,
    offset: u16,
    push: u16,
    pull: u16,
    order: i32,
    flex: Option<ColFlex>,
}

impl ResolvedCol {
    fn apply(&mut self, size: ColSize) {
        // flex 与 span 互斥时以更靠近当前断点的声明为准：
        // 显式 span 会清除之前断点上的 flex，显式 flex 则覆盖 span。
        if let Some(span) = size.span {
            self.span = Some(span);
            if size.flex.is_none() {
                self.flex = None;
            }
        }
        if let Some(offset) = size.offset {
            self.offset = offset;
        }
        if let Some(push) = size.push {
            self.push = push;
        }
        if let Some(pull) = size.pull {
            self.pull = pull;
        }
        if let Some(order) = size.order {
            self.order = order;
        }
        if let Some(flex) = size.flex {
            self.flex = Some(flex);
        }
    }
}

fn apply_row_justify(el: Div, justify: RowJustify) -> Div {
    match justify {
        RowJustify::Start => el.justify_start(),
        RowJustify::End => el.justify_end(),
        RowJustify::Center => el.justify_center(),
        RowJustify::SpaceBetween => el.justify_between(),
        RowJustify::SpaceAround => el.justify_around(),
        RowJustify::SpaceEvenly => el.justify_evenly(),
    }
}

fn apply_row_align(el: Div, align: RowAlign) -> Div {
    match align {
        RowAlign::Top => el.items_start(),
        RowAlign::Middle => el.items_center(),
        RowAlign::Bottom => el.items_end(),
        RowAlign::Stretch => el.items_stretch(),
    }
}

/// antd `Row`：24 栅格行容器。
///
/// ```ignore
/// Row::new()
///     .gutter(16.)
///     .justify(RowJustify::Center)
///     .align(RowAlign::Middle)
///     .child(Col::new().span(12).child("left"))
///     .child(Col::new().span(12).child("right"))
/// ```
#[derive(IntoElement)]
pub struct Row {
    gutter: Gutter,
    justify: RowJustify,
    justify_responsive: Responsive<RowJustify>,
    align: RowAlign,
    align_responsive: Responsive<RowAlign>,
    wrap: bool,
    children: Vec<Col>,
    theme: Option<Arc<GlobalToken>>,
    style: StyleRefinement,
}

impl Default for Row {
    fn default() -> Self {
        Self::new()
    }
}

impl Row {
    pub fn new() -> Self {
        Self {
            gutter: Gutter::default(),
            justify: RowJustify::Start,
            justify_responsive: Responsive::new(),
            align: RowAlign::Top,
            align_responsive: Responsive::new(),
            wrap: true,
            children: Vec::new(),
            theme: None,
            style: StyleRefinement::default(),
        }
    }

    /// 添加 Col 子项。
    pub fn child(mut self, col: Col) -> Self {
        self.children.push(col);
        self
    }

    /// 批量添加 Col 子项。
    pub fn children(mut self, cols: impl IntoIterator<Item = Col>) -> Self {
        self.children.extend(cols);
        self
    }

    /// 设置栅格间距，对齐 antd `gutter`（数字默认仅水平间距）。
    pub fn gutter(mut self, gutter: impl Into<Gutter>) -> Self {
        self.gutter = gutter.into();
        self
    }

    /// 设置水平间距（antd `gutter[0]`）。
    pub fn gutter_x(mut self, horizontal: impl Into<GutterValue>) -> Self {
        self.gutter.horizontal = horizontal.into();
        self
    }

    /// 设置垂直间距（antd `gutter[1]`）。
    pub fn gutter_y(mut self, vertical: impl Into<GutterValue>) -> Self {
        self.gutter.vertical = vertical.into();
        self
    }

    /// 同时设置水平与垂直间距（antd `gutter={[h, v]}`）。
    pub fn gutter_xy(
        mut self,
        horizontal: impl Into<GutterValue>,
        vertical: impl Into<GutterValue>,
    ) -> Self {
        self.gutter = Gutter::xy(horizontal, vertical);
        self
    }

    /// 设置主轴排列方式（对齐 antd `justify`）。
    pub fn justify(mut self, justify: RowJustify) -> Self {
        self.justify = justify;
        self
    }

    /// 响应式 `justify`。
    pub fn justify_responsive(mut self, justify: Responsive<RowJustify>) -> Self {
        self.justify_responsive = justify;
        self
    }

    pub fn justify_start(mut self) -> Self {
        self.justify = RowJustify::Start;
        self
    }

    pub fn justify_end(mut self) -> Self {
        self.justify = RowJustify::End;
        self
    }

    pub fn justify_center(mut self) -> Self {
        self.justify = RowJustify::Center;
        self
    }

    pub fn justify_between(mut self) -> Self {
        self.justify = RowJustify::SpaceBetween;
        self
    }

    pub fn justify_around(mut self) -> Self {
        self.justify = RowJustify::SpaceAround;
        self
    }

    pub fn justify_evenly(mut self) -> Self {
        self.justify = RowJustify::SpaceEvenly;
        self
    }

    /// 设置交叉轴对齐方式（对齐 antd `align`）。
    pub fn align(mut self, align: RowAlign) -> Self {
        self.align = align;
        self
    }

    /// 响应式 `align`。
    pub fn align_responsive(mut self, align: Responsive<RowAlign>) -> Self {
        self.align_responsive = align;
        self
    }

    pub fn align_top(mut self) -> Self {
        self.align = RowAlign::Top;
        self
    }

    pub fn align_middle(mut self) -> Self {
        self.align = RowAlign::Middle;
        self
    }

    pub fn align_bottom(mut self) -> Self {
        self.align = RowAlign::Bottom;
        self
    }

    pub fn align_stretch(mut self) -> Self {
        self.align = RowAlign::Stretch;
        self
    }

    /// 是否自动换行（antd `wrap`，默认 `true`）。
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// 关闭自动换行（antd `wrap={false}`）。
    pub fn no_wrap(mut self) -> Self {
        self.wrap = false;
        self
    }

    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }
}

impl Styled for Row {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Row {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Row {
            gutter,
            justify,
            justify_responsive,
            align,
            align_responsive,
            wrap,
            children,
            theme,
            style,
        } = self;

        let token = theme.unwrap_or_else(|| theme::current(cx));
        let width = f32::from(window.viewport_size().width);
        let (gutter_h, gutter_v) = gutter.resolve(width, &token);
        let justify = justify_responsive.resolve_or(width, &token, justify);
        let align = align_responsive.resolve_or(width, &token, align);

        // GPUI 暂无 CSS `order` 属性，这里按解析后的 order 稳定排序后再交给 flex 布局，
        // 效果等价于 CSS flex order（包含换行前的排序）。
        let mut columns: Vec<(i32, Col, Arc<GlobalToken>)> = children
            .into_iter()
            .map(|col| {
                let col_token = col.theme.clone().unwrap_or_else(|| token.clone());
                let order = col.resolve(width, &col_token).order;
                (order, col, col_token)
            })
            .collect();
        columns.sort_by_key(|(order, _, _)| *order);

        let rendered_children = columns.into_iter().map(|(_, col, col_token)| {
            col.render_col(gutter_h, width, &col_token)
        });

        let mut row = div().flex().flex_row().min_w(px(0.));
        row = if wrap {
            row.flex_wrap()
        } else {
            row.flex_nowrap()
        };
        row = apply_row_align(row, align);
        row = apply_row_justify(row, justify);

        // antd：Row 左右负外边距 -gutterH/2 抵消 Col 左右 padding gutterH/2，
        // 让首尾内容与容器边缘对齐。
        if gutter_h > 0. {
            let half = gutter_h / 2.;
            row = row.ml(px(-half)).mr(px(-half));
        }
        if gutter_v > 0. {
            row = row.gap_y(px(gutter_v));
        }

        row = row.refine_style(&style);
        row.children(rendered_children)
    }
}

/// antd `Col`：24 栅格列。
///
/// 支持 base 属性与 `xs` / `sm` / `md` / `lg` / `xl` / `xxl` / `xxxl` 响应式覆盖。
///
/// ```ignore
/// Col::new()
///     .xs(24)
///     .md(8)
///     .lg(6)
///     .child("content")
/// ```
#[derive(IntoElement)]
pub struct Col {
    span: Option<u16>,
    offset: u16,
    push: u16,
    pull: u16,
    order: i32,
    flex: Option<ColFlex>,
    xs: Option<ColSize>,
    sm: Option<ColSize>,
    md: Option<ColSize>,
    lg: Option<ColSize>,
    xl: Option<ColSize>,
    xxl: Option<ColSize>,
    xxxl: Option<ColSize>,
    children: Vec<AnyElement>,
    theme: Option<Arc<GlobalToken>>,
    style: StyleRefinement,
}

impl Default for Col {
    fn default() -> Self {
        Self::new()
    }
}

impl Col {
    pub fn new() -> Self {
        Self {
            span: None,
            offset: 0,
            push: 0,
            pull: 0,
            order: 0,
            flex: None,
            xs: None,
            sm: None,
            md: None,
            lg: None,
            xl: None,
            xxl: None,
            xxxl: None,
            children: Vec::new(),
            theme: None,
            style: StyleRefinement::default(),
        }
    }

    /// 添加内容子元素。
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// 批量添加内容子元素。
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(|child| child.into_any_element()));
        self
    }

    /// 占据的栅格数（0-24，0 表示隐藏）。
    pub fn span(mut self, span: u16) -> Self {
        self.span = Some(span);
        self
    }

    /// 向右偏移的栅格数。
    pub fn offset(mut self, offset: u16) -> Self {
        self.offset = offset;
        self
    }

    /// 相对定位向右移动的栅格数。
    pub fn push(mut self, push: u16) -> Self {
        self.push = push;
        self
    }

    /// 相对定位向左移动的栅格数。
    pub fn pull(mut self, pull: u16) -> Self {
        self.pull = pull;
        self
    }

    /// 栅格排序权重（对齐 CSS `order`）。
    pub fn order(mut self, order: i32) -> Self {
        self.order = order;
        self
    }

    /// 设置 flex 布局（对齐 antd `flex`）。
    pub fn flex(mut self, flex: impl Into<ColFlex>) -> Self {
        self.flex = Some(flex.into());
        self
    }

    pub fn flex_auto(mut self) -> Self {
        self.flex = Some(ColFlex::Auto);
        self
    }

    pub fn flex_none(mut self) -> Self {
        self.flex = Some(ColFlex::None);
        self
    }

    pub fn flex_number(mut self, value: f32) -> Self {
        self.flex = Some(ColFlex::Number(value));
        self
    }

    pub fn flex_px(mut self, value: f64) -> Self {
        self.flex = Some(ColFlex::Px(value));
        self
    }

    pub fn flex_custom(mut self, grow: f32, shrink: f32, basis: impl Into<Length>) -> Self {
        self.flex = Some(ColFlex::custom(grow, shrink, basis));
        self
    }

    /// `xs`：`screen < 576px`，同时作为默认配置。
    pub fn xs(mut self, size: impl Into<ColSize>) -> Self {
        self.xs = Some(size.into());
        self
    }

    /// `sm`：`screen ≥ 576px`。
    pub fn sm(mut self, size: impl Into<ColSize>) -> Self {
        self.sm = Some(size.into());
        self
    }

    /// `md`：`screen ≥ 768px`。
    pub fn md(mut self, size: impl Into<ColSize>) -> Self {
        self.md = Some(size.into());
        self
    }

    /// `lg`：`screen ≥ 992px`。
    pub fn lg(mut self, size: impl Into<ColSize>) -> Self {
        self.lg = Some(size.into());
        self
    }

    /// `xl`：`screen ≥ 1200px`。
    pub fn xl(mut self, size: impl Into<ColSize>) -> Self {
        self.xl = Some(size.into());
        self
    }

    /// `xxl`：`screen ≥ 1600px`。
    pub fn xxl(mut self, size: impl Into<ColSize>) -> Self {
        self.xxl = Some(size.into());
        self
    }

    /// `xxxl`：`screen ≥ 1920px`。
    pub fn xxxl(mut self, size: impl Into<ColSize>) -> Self {
        self.xxxl = Some(size.into());
        self
    }

    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }

    fn resolve(&self, width: f32, token: &GlobalToken) -> ResolvedCol {
        let mut resolved = ResolvedCol {
            span: self.span,
            offset: self.offset,
            push: self.push,
            pull: self.pull,
            order: self.order,
            flex: self.flex,
        };

        // xs 无媒体查询，作为默认值始终生效；更大断点按 min-width 依次覆盖。
        if let Some(size) = self.xs {
            resolved.apply(size);
        }
        if width >= token.alias.screen_sm_min as f32 {
            if let Some(size) = self.sm {
                resolved.apply(size);
            }
        }
        if width >= token.alias.screen_md_min as f32 {
            if let Some(size) = self.md {
                resolved.apply(size);
            }
        }
        if width >= token.alias.screen_lg_min as f32 {
            if let Some(size) = self.lg {
                resolved.apply(size);
            }
        }
        if width >= token.alias.screen_xl_min as f32 {
            if let Some(size) = self.xl {
                resolved.apply(size);
            }
        }
        if width >= token.alias.screen_xxl_min as f32 {
            if let Some(size) = self.xxl {
                resolved.apply(size);
            }
        }
        if width >= token.alias.screen_xxxl_min as f32 {
            if let Some(size) = self.xxxl {
                resolved.apply(size);
            }
        }

        resolved
    }

    fn render_col(self, gutter_h: f32, width: f32, token: &GlobalToken) -> Div {
        let resolved = self.resolve(width, token);
        let mut col = div().relative().min_h(px(1.));

        if resolved.flex.is_none() && resolved.span == Some(0) {
            col = col.hidden();
        } else {
            if let Some(flex) = resolved.flex {
                let (grow, shrink, basis) = flex.parts();
                col = col
                    .flex_grow(grow)
                    .flex_shrink(shrink)
                    .flex_basis(basis);
            } else if let Some(span) = resolved.span {
                let fraction = span.min(GRID_COLUMNS) as f32 / GRID_COLUMNS as f32;
                col = col
                    .w(relative(fraction))
                    .max_w(relative(fraction))
                    .flex_grow(0.)
                    .flex_shrink(0.)
                    .flex_basis(relative(fraction));
            }

            if resolved.offset > 0 {
                col = col.ml(relative(resolved.offset as f32 / GRID_COLUMNS as f32));
            }
            if resolved.push > 0 {
                col = col.left(relative(resolved.push as f32 / GRID_COLUMNS as f32));
            }
            if resolved.pull > 0 {
                col = col.right(relative(resolved.pull as f32 / GRID_COLUMNS as f32));
            }

            if gutter_h > 0. {
                col = col.px(px(gutter_h / 2.));
            }
        }

        col = col.refine_style(&self.style);
        col.children(self.children)
    }
}

impl Styled for Col {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Col {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let token = self
            .theme
            .clone()
            .unwrap_or_else(|| theme::current(_cx));
        let width = f32::from(window.viewport_size().width);
        self.render_col(0., width, &token)
    }
}
