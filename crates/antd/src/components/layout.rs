//! antd 风格 Layout 布局组件。
//!
//! 对齐 antd `Layout` / `Layout.Header` / `Layout.Sider` / `Layout.Content` /
//! `Layout.Footer`：基于 flex 的页面级布局容器，支持 `hasSider`、可折叠侧边栏、
//! 响应式断点、自定义触发器、深浅主题以及组件级 Token 覆盖。

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::panic::Location;
use std::rc::Rc;
use std::sync::Arc;

use antd_icons::{BarsOutlined, LeftOutlined, RightOutlined};
use gpui::base::StyledExt as _;
use gpui::prelude::*;
use gpui::{
    div, px, relative, App, AnyElement, ClickEvent, Global, IntoElement, Length, ParentElement,
    Pixels, RenderOnce, SharedString, StyleRefinement, Styled, Window,
};

use crate::components::grid::Breakpoint;
use crate::theme::{self, GlobalToken, LayoutToken};

/// 侧边栏主题（对齐 antd `Sider` 的 `theme`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SiderTheme {
    #[default]
    Dark,
    Light,
}

/// 折叠触发类型（对齐 antd `CollapseType`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CollapseType {
    #[default]
    ClickTrigger,
    Responsive,
}

impl CollapseType {
    pub fn as_str(self) -> &'static str {
        match self {
            CollapseType::ClickTrigger => "clickTrigger",
            CollapseType::Responsive => "responsive",
        }
    }
}

/// 侧边栏折叠事件（对应 antd `onCollapse(collapsed, type)`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiderCollapseEvent {
    pub collapsed: bool,
    pub collapse_type: CollapseType,
}

/// 侧边栏宽度（对齐 antd `width` / `collapsedWidth` 支持数字或百分比字符串）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SiderWidth {
    /// 像素宽度（数字写法，如 `200.` / `"200px"`）。
    Px(f64),
    /// 父容器宽度比例（`"25%"` → `0.25`）。
    Ratio(f64),
}

impl SiderWidth {
    pub const fn px(value: f64) -> Self {
        Self::Px(value)
    }

    pub const fn ratio(value: f64) -> Self {
        Self::Ratio(value)
    }

    pub fn is_zero(self) -> bool {
        match self {
            SiderWidth::Px(value) => value == 0.,
            SiderWidth::Ratio(value) => value == 0.,
        }
    }

    fn to_length(self) -> Length {
        match self {
            SiderWidth::Px(value) => px(value as f32).into(),
            SiderWidth::Ratio(value) => relative(value as f32).into(),
        }
    }

    /// 按父容器宽度解析为像素值（用于状态展示或辅助计算）。
    pub fn to_px(self, parent_width: f32) -> f32 {
        match self {
            SiderWidth::Px(value) => value as f32,
            SiderWidth::Ratio(value) => parent_width * value as f32,
        }
    }
}

impl Default for SiderWidth {
    fn default() -> Self {
        Self::Px(200.)
    }
}

impl From<f64> for SiderWidth {
    fn from(value: f64) -> Self {
        Self::Px(value)
    }
}

impl From<u16> for SiderWidth {
    fn from(value: u16) -> Self {
        Self::Px(value as f64)
    }
}

impl From<i32> for SiderWidth {
    fn from(value: i32) -> Self {
        Self::Px(value as f64)
    }
}

impl From<Pixels> for SiderWidth {
    fn from(value: Pixels) -> Self {
        Self::Px(f32::from(value) as f64)
    }
}

impl From<&str> for SiderWidth {
    fn from(value: &str) -> Self {
        let trimmed = value.trim();
        if let Some(percent) = trimmed.strip_suffix('%') {
            Self::Ratio(percent.trim().parse::<f64>().unwrap_or(0.) / 100.)
        } else if let Some(pixels) = trimmed.strip_suffix("px") {
            Self::Px(pixels.trim().parse::<f64>().unwrap_or(0.))
        } else {
            Self::Px(trimmed.parse::<f64>().unwrap_or(0.))
        }
    }
}

impl From<String> for SiderWidth {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}


type SiderCollapseCallback =
    Rc<dyn Fn(&SiderCollapseEvent, &mut Window, &mut App) + 'static>;
type SiderBreakpointCallback = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// 记录每个 Sider 实例上一次的断点命中状态（对应 antd 中 Sider 内部的 `below` state），
/// 用于在视口跨过断点时触发 `onBreakpoint` 与响应式 `onCollapse`。
#[derive(Default)]
struct SiderBreakpointStates {
    states: HashMap<usize, bool>,
}

impl Global for SiderBreakpointStates {}

fn sider_instance_id(caller: &'static Location<'static>, key: Option<&SharedString>) -> usize {
    let mut hasher = std::hash::DefaultHasher::new();
    caller.file().hash(&mut hasher);
    caller.line().hash(&mut hasher);
    caller.column().hash(&mut hasher);
    key.hash(&mut hasher);
    hasher.finish() as usize
}

/// 侧边栏触发器配置（对齐 antd `trigger`：默认箭头 / 自定义节点 / `null` 隐藏）。
pub enum SiderTrigger {
    Default,
    Hidden,
    Custom(AnyElement),
}

impl Default for SiderTrigger {
    fn default() -> Self {
        Self::Default
    }
}

impl SiderTrigger {
    fn is_hidden(&self) -> bool {
        matches!(self, SiderTrigger::Hidden)
    }
}

fn resolve_layout_tokens(
    cx: &mut App,
    theme: Option<Arc<GlobalToken>>,
    component_token: Option<LayoutToken>,
) -> (Arc<GlobalToken>, LayoutToken) {
    let token = theme.unwrap_or_else(|| theme::current(cx));
    let component_token = component_token.unwrap_or_else(|| {
        let config = cx
            .try_global::<theme::AntTheme>()
            .map(|t| t.config.clone())
            .unwrap_or_default();
        token.layout_token(&config)
    });
    (token, component_token)
}

// ======================================================================
// Layout
// ======================================================================

/// antd `Layout`：布局容器。
///
/// ```ignore
/// Layout::new()
///     .has_sider(true)
///     .child(Layout::sider().width(200.).child("sider"))
///     .child(
///         Layout::new()
///             .child(Layout::header().child("header"))
///             .child(Layout::content().child("content"))
///             .child(Layout::footer().child("footer")),
///     )
/// ```
#[derive(IntoElement)]
pub struct Layout {
    has_sider: bool,
    children: Vec<AnyElement>,
    theme: Option<Arc<GlobalToken>>,
    component_token: Option<LayoutToken>,
    style: StyleRefinement,
}

impl Default for Layout {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout {
    pub fn new() -> Self {
        Self {
            has_sider: false,
            children: Vec::new(),
            theme: None,
            component_token: None,
            style: StyleRefinement::default(),
        }
    }

    /// 快捷构造 Header。
    pub fn header() -> LayoutHeader {
        LayoutHeader::new()
    }

    /// 快捷构造 Sider。
    pub fn sider() -> LayoutSider {
        LayoutSider::new()
    }

    /// 快捷构造 Content。
    pub fn content() -> LayoutContent {
        LayoutContent::new()
    }

    /// 快捷构造 Footer。
    pub fn footer() -> LayoutFooter {
        LayoutFooter::new()
    }

    /// 声明子元素中包含 Sider（对齐 antd `hasSider`）。
    pub fn has_sider(mut self, has_sider: bool) -> Self {
        self.has_sider = has_sider;
        self
    }

    /// 声明子元素中包含 Sider（`hasSider={true}` 的简写）。
    pub fn with_sider(mut self) -> Self {
        self.has_sider = true;
        self
    }

    /// 添加子元素。
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// 批量添加子元素。
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(|child| child.into_any_element()));
        self
    }

    /// 显式主题句柄（优先级高于环境栈/全局）。
    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }

    /// 显式覆盖 Layout 组件 Token。
    pub fn component_token(mut self, token: LayoutToken) -> Self {
        self.component_token = Some(token);
        self
    }
}

impl Styled for Layout {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Layout {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (_, token) = resolve_layout_tokens(cx, self.theme, self.component_token);
        let mut layout = div()
            .flex()
            .min_h(px(0.))
            .min_w(px(0.))
            .flex_auto()
            .bg(token.body_bg.to_hsla());
        layout = if self.has_sider {
            layout.flex_row()
        } else {
            layout.flex_col()
        };
        layout.refine_style(&self.style).children(self.children)
    }
}

// ======================================================================
// Header
// ======================================================================

/// antd `Layout.Header`：顶部布局。
#[derive(IntoElement)]
pub struct LayoutHeader {
    children: Vec<AnyElement>,
    theme: Option<Arc<GlobalToken>>,
    component_token: Option<LayoutToken>,
    style: StyleRefinement,
}

impl Default for LayoutHeader {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutHeader {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            theme: None,
            component_token: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(|child| child.into_any_element()));
        self
    }

    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }

    pub fn component_token(mut self, token: LayoutToken) -> Self {
        self.component_token = Some(token);
        self
    }
}

impl Styled for LayoutHeader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for LayoutHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (_, token) = resolve_layout_tokens(cx, self.theme, self.component_token);
        let height = token.header_height as f32;
        div()
            .flex_shrink_0()
            .h(px(height))
            .pl(px(token.header_padding.left as f32))
            .pr(px(token.header_padding.right as f32))
            .pt(px(token.header_padding.top as f32))
            .pb(px(token.header_padding.bottom as f32))
            .line_height(px(height))
            .bg(token.header_bg.to_hsla())
            .text_color(token.header_color.to_hsla())
            .refine_style(&self.style)
            .children(self.children)
    }
}

// ======================================================================
// Content
// ======================================================================

/// antd `Layout.Content`：内容区域。
#[derive(IntoElement)]
pub struct LayoutContent {
    children: Vec<AnyElement>,
    theme: Option<Arc<GlobalToken>>,
    component_token: Option<LayoutToken>,
    style: StyleRefinement,
}

impl Default for LayoutContent {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutContent {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            theme: None,
            component_token: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(|child| child.into_any_element()));
        self
    }

    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }

    pub fn component_token(mut self, token: LayoutToken) -> Self {
        self.component_token = Some(token);
        self
    }
}

impl Styled for LayoutContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for LayoutContent {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (global, _) = resolve_layout_tokens(cx, self.theme, self.component_token);
        div()
            .flex_grow(1.)
            .flex_shrink(1.)
            .flex_basis(Length::Auto)
            .min_h(px(0.))
            .min_w(px(0.))
            .text_color(global.map.color_text.to_hsla())
            .refine_style(&self.style)
            .children(self.children)
    }
}

// ======================================================================
// Footer
// ======================================================================

/// antd `Layout.Footer`：页脚布局。
#[derive(IntoElement)]
pub struct LayoutFooter {
    children: Vec<AnyElement>,
    theme: Option<Arc<GlobalToken>>,
    component_token: Option<LayoutToken>,
    style: StyleRefinement,
}

impl Default for LayoutFooter {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutFooter {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            theme: None,
            component_token: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(|child| child.into_any_element()));
        self
    }

    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }

    pub fn component_token(mut self, token: LayoutToken) -> Self {
        self.component_token = Some(token);
        self
    }
}

impl Styled for LayoutFooter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for LayoutFooter {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (global, token) = resolve_layout_tokens(cx, self.theme, self.component_token);
        div()
            .flex_shrink_0()
            .pl(px(token.footer_padding.left as f32))
            .pr(px(token.footer_padding.right as f32))
            .pt(px(token.footer_padding.top as f32))
            .pb(px(token.footer_padding.bottom as f32))
            .bg(token.footer_bg.to_hsla())
            .text_color(global.map.color_text.to_hsla())
            .text_size(px(global.map.font_size as f32))
            .refine_style(&self.style)
            .children(self.children)
    }
}

// ======================================================================
// Sider
// ======================================================================

/// antd `Layout.Sider`：侧边栏。
///
/// 受控用法与 antd 一致：通过 `.collapsed(bool)` 传入当前状态，
/// `.on_collapse(...)` 监听点击触发器产生的折叠事件；响应式断点可通过
/// [`LayoutSider::is_below_breakpoint`] 结合 `.collapsed(...)` 驱动。
#[derive(IntoElement)]
pub struct LayoutSider {
    width: SiderWidth,
    collapsed_width: SiderWidth,
    collapsible: bool,
    collapsed: Option<bool>,
    default_collapsed: bool,
    sider_theme: SiderTheme,
    breakpoint: Option<Breakpoint>,
    reverse_arrow: bool,
    trigger: SiderTrigger,
    children: Vec<AnyElement>,
    on_collapse: Option<SiderCollapseCallback>,
    on_breakpoint: Option<SiderBreakpointCallback>,
    global_theme: Option<Arc<GlobalToken>>,
    component_token: Option<LayoutToken>,
    style: StyleRefinement,
    caller: &'static Location<'static>,
    key: Option<SharedString>,
}

impl Default for LayoutSider {
    fn default() -> Self {
        Self::new()
    }
}

impl LayoutSider {
    pub fn new() -> Self {
        Self {
            width: SiderWidth::Px(200.),
            collapsed_width: SiderWidth::Px(80.),
            collapsible: false,
            collapsed: None,
            default_collapsed: false,
            sider_theme: SiderTheme::Dark,
            breakpoint: None,
            reverse_arrow: false,
            trigger: SiderTrigger::Default,
            children: Vec::new(),
            on_collapse: None,
            on_breakpoint: None,
            global_theme: None,
            component_token: None,
            style: StyleRefinement::default(),
            caller: Location::caller(),
            key: None,
        }
    }

    /// 宽度，默认 `200px`（对齐 antd `width`）。
    pub fn width(mut self, width: impl Into<SiderWidth>) -> Self {
        self.width = width.into();
        self
    }

    /// 收起后的宽度，默认 `80px`；设置为 `0` 时出现零宽特殊触发器。
    pub fn collapsed_width(mut self, width: impl Into<SiderWidth>) -> Self {
        self.collapsed_width = width.into();
        self
    }

    /// 是否可收起（对齐 antd `collapsible`）。
    pub fn collapsible(mut self) -> Self {
        self.collapsible = true;
        self
    }

    pub fn set_collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// 当前收起状态（受控，对齐 antd `collapsed`）。
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = Some(collapsed);
        self
    }

    /// 默认收起状态（对齐 antd `defaultCollapsed`）。
    pub fn default_collapsed(mut self, collapsed: bool) -> Self {
        self.default_collapsed = collapsed;
        self
    }

    /// 设置侧边栏主题（对齐 antd `theme`）。
    pub fn theme(mut self, theme: SiderTheme) -> Self {
        self.sider_theme = theme;
        self
    }

    /// 深色侧边栏（默认）。
    pub fn dark(mut self) -> Self {
        self.sider_theme = SiderTheme::Dark;
        self
    }

    /// 亮色侧边栏。
    pub fn light(mut self) -> Self {
        self.sider_theme = SiderTheme::Light;
        self
    }

    /// 响应式断点（对齐 antd `breakpoint`）。
    pub fn breakpoint(mut self, breakpoint: Breakpoint) -> Self {
        self.breakpoint = Some(breakpoint);
        self
    }

    /// 翻转默认折叠箭头的方向（对齐 antd `reverseArrow`）。
    pub fn reverse_arrow(mut self, reverse_arrow: bool) -> Self {
        self.reverse_arrow = reverse_arrow;
        self
    }

    /// 自定义触发器内容（对齐 antd `trigger`）。
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = SiderTrigger::Custom(trigger.into_any_element());
        self
    }

    /// 隐藏触发器（对齐 antd `trigger={null}`）。
    pub fn hide_trigger(mut self) -> Self {
        self.trigger = SiderTrigger::Hidden;
        self
    }

    /// 隐藏触发器的别名。
    pub fn trigger_none(self) -> Self {
        self.hide_trigger()
    }

    /// 折叠事件回调（对齐 antd `onCollapse`）。
    ///
    /// 点击触发器时 `collapse_type` 为 [`CollapseType::ClickTrigger`]；跨过响应式断点时，
    /// 若当前 `collapsed` 与断点状态不一致，会自动以 [`CollapseType::Responsive`] 触发。
    pub fn on_collapse(
        mut self,
        f: impl Fn(&SiderCollapseEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_collapse = Some(Rc::new(f));
        self
    }

    /// 响应式断点变化回调（对齐 antd `onBreakpoint`）。
    ///
    /// 首次渲染以及视口宽度跨过 `breakpoint` 时触发，参数 `broken` 表示当前是否处于断点下方。
    pub fn on_breakpoint(
        mut self,
        f: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_breakpoint = Some(Rc::new(f));
        self
    }

    /// 添加子元素。
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// 批量添加子元素。
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(|child| child.into_any_element()));
        self
    }

    /// 显式全局主题句柄（对齐其他组件的 `.theme(...)`，Sider 的 `.theme` 保留给深浅主题）。
    pub fn global_theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.global_theme = Some(theme);
        self
    }

    /// 显式覆盖 Layout 组件 Token。
    pub fn component_token(mut self, token: LayoutToken) -> Self {
        self.component_token = Some(token);
        self
    }

    /// 显式元素 key，用于区分同一调用点的多个 Sider 触发器。
    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sider 响应式断点对应的最大视口宽度（对齐 antd `dimensionMaxMap`）。
    pub fn breakpoint_max_width(breakpoint: Breakpoint) -> f32 {
        match breakpoint {
            Breakpoint::Xs => 479.98,
            Breakpoint::Sm => 575.98,
            Breakpoint::Md => 767.98,
            Breakpoint::Lg => 991.98,
            Breakpoint::Xl => 1199.98,
            Breakpoint::Xxl => 1599.98,
            Breakpoint::Xxxl => 1919.98,
        }
    }

    /// 当前视口宽度是否处于指定断点之下（触发响应式折叠）。
    pub fn is_below_breakpoint(breakpoint: Breakpoint, viewport_width: f32) -> bool {
        viewport_width <= Self::breakpoint_max_width(breakpoint)
    }
}

impl Styled for LayoutSider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for LayoutSider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let LayoutSider {
            width,
            collapsed_width,
            collapsible,
            collapsed,
            default_collapsed,
            sider_theme,
            breakpoint,
            reverse_arrow,
            trigger,
            children,
            on_collapse,
            on_breakpoint,
            global_theme,
            component_token,
            style,
            caller,
            key,
        } = self;

        let (global, token) = resolve_layout_tokens(cx, global_theme, component_token);
        let viewport_width = f32::from(window.viewport_size().width);
        let broken = breakpoint
            .map(|bp| Self::is_below_breakpoint(bp, viewport_width))
            .unwrap_or(false);
        let collapsed = collapsed.unwrap_or(default_collapsed || broken);

        // 响应式断点：只在首次渲染或跨越断点时触发（对齐 antd matchMedia 监听）。
        let sider_id = sider_instance_id(caller, key.as_ref());
        let breakpoint_triggered = if breakpoint.is_some() {
            let previous = cx
                .default_global::<SiderBreakpointStates>()
                .states
                .insert(sider_id, broken);
            previous != Some(broken)
        } else {
            false
        };
        if breakpoint_triggered {
            let breakpoint_callback = on_breakpoint.clone();
            let collapse_callback = if collapsed != broken {
                on_collapse.clone()
            } else {
                None
            };
            if breakpoint_callback.is_some() || collapse_callback.is_some() {
                window.defer(cx, move |window, cx| {
                    if let Some(callback) = breakpoint_callback {
                        callback(broken, window, cx);
                    }
                    if let Some(callback) = collapse_callback {
                        callback(
                            &SiderCollapseEvent {
                                collapsed: broken,
                                collapse_type: CollapseType::Responsive,
                            },
                            window,
                            cx,
                        );
                    }
                });
            }
        }
        let current_width = if collapsed {
            collapsed_width
        } else {
            width
        };
        let collapsed_width_is_zero = collapsed_width.is_zero();

        let (sider_bg, trigger_bg, trigger_color) = match sider_theme {
            SiderTheme::Dark => (token.sider_bg, token.trigger_bg, token.trigger_color),
            SiderTheme::Light => (
                token.light_sider_bg,
                token.light_trigger_bg,
                token.light_trigger_color,
            ),
        };

        let trigger_enabled = collapsible || (broken && collapsed_width_is_zero);
        let show_trigger = trigger_enabled && !trigger.is_hidden();
        let show_zero_trigger = show_trigger && collapsed_width_is_zero;
        let show_bottom_trigger = show_trigger && !collapsed_width_is_zero;

        let trigger_id = ("antd-layout-sider-trigger", sider_id);
        let next_collapsed = !collapsed;
        let click_on_collapse = on_collapse.clone();
        let click_handler = move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            if let Some(callback) = click_on_collapse.as_ref() {
                callback(
                    &SiderCollapseEvent {
                        collapsed: next_collapsed,
                        collapse_type: CollapseType::ClickTrigger,
                    },
                    window,
                    cx,
                );
            }
        };

        let mut children_el = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .min_w(px(0.))
            .w_full()
            .overflow_hidden();
        children_el = children_el.children(children);

        let mut sider = div()
            .relative()
            .flex()
            .flex_col()
            .flex_grow(0.)
            .flex_shrink(0.)
            .flex_basis(current_width.to_length())
            .w(current_width.to_length())
            .min_w(current_width.to_length())
            .max_w(current_width.to_length())
            .bg(sider_bg.to_hsla())
            .child(children_el);

        if show_bottom_trigger {
            let icon = match trigger {
                SiderTrigger::Custom(el) => el,
                SiderTrigger::Default => default_arrow(collapsed, reverse_arrow).into_any_element(),
                SiderTrigger::Hidden => unreachable!(),
            };
            let trigger_el = div()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .w_full()
                .h(px(token.trigger_height as f32))
                .bg(trigger_bg.to_hsla())
                .text_color(trigger_color.to_hsla())
                .text_size(px(global.map.font_size as f32))
                .cursor_pointer()
                .id(trigger_id)
                .on_click(click_handler)
                .child(icon);
            sider = sider.child(trigger_el);
        } else if show_zero_trigger {
            let icon = match trigger {
                SiderTrigger::Custom(el) => el,
                SiderTrigger::Default => BarsOutlined.into_any_element(),
                SiderTrigger::Hidden => unreachable!(),
            };
            let zero_bg = match sider_theme {
                SiderTheme::Dark => token.sider_bg,
                SiderTheme::Light => token.light_trigger_bg,
            };
            let zero_color = match sider_theme {
                SiderTheme::Dark => token.trigger_color,
                SiderTheme::Light => token.light_trigger_color,
            };
            let mut zero_trigger = div()
                .absolute()
                .top(px(token.header_height as f32))
                .right(px(-(token.zero_trigger_width as f32)))
                .flex()
                .items_center()
                .justify_center()
                .w(px(token.zero_trigger_width as f32))
                .h(px(token.zero_trigger_height as f32))
                .bg(zero_bg.to_hsla())
                .text_color(zero_color.to_hsla())
                .text_size(px(global.map.font_size_xl as f32))
                .rounded_r(px(global.map.border_radius_lg as f32))
                .cursor_pointer()
                .id(trigger_id)
                .on_click(click_handler)
                .child(icon);
            if matches!(sider_theme, SiderTheme::Light) {
                zero_trigger = zero_trigger
                    .border_1()
                    .border_color(token.body_bg.to_hsla());
            }
            sider = sider.child(zero_trigger);
        }

        sider.refine_style(&style)
    }
}

fn default_arrow(collapsed: bool, reverse_arrow: bool) -> AnyElement {
    match (collapsed, reverse_arrow) {
        (true, false) => RightOutlined.into_any_element(),
        (true, true) => LeftOutlined.into_any_element(),
        (false, false) => LeftOutlined.into_any_element(),
        (false, true) => RightOutlined.into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Algorithm, ComponentTheme, LayoutTokenPatch, Padding, Rgba, ThemeConfig};

    fn hex(color: crate::theme::Rgba) -> String {
        color.to_hex()
    }

    #[test]
    fn sider_width_parses_numbers_and_percentages() {
        assert_eq!(SiderWidth::from(200.), SiderWidth::Px(200.));
        assert_eq!(SiderWidth::from("25%"), SiderWidth::Ratio(0.25));
        assert_eq!(SiderWidth::from("120px"), SiderWidth::Px(120.));
        assert_eq!(SiderWidth::from("80"), SiderWidth::Px(80.));
        assert_eq!(SiderWidth::from("0"), SiderWidth::Px(0.));
        assert!(SiderWidth::from("0").is_zero());
        assert_eq!(SiderWidth::Ratio(0.25).to_px(400.), 100.);
    }

    #[test]
    fn breakpoint_dimension_max_matches_antd() {
        assert_eq!(LayoutSider::breakpoint_max_width(Breakpoint::Xs), 479.98);
        assert_eq!(LayoutSider::breakpoint_max_width(Breakpoint::Sm), 575.98);
        assert_eq!(LayoutSider::breakpoint_max_width(Breakpoint::Md), 767.98);
        assert_eq!(LayoutSider::breakpoint_max_width(Breakpoint::Lg), 991.98);
        assert_eq!(LayoutSider::breakpoint_max_width(Breakpoint::Xl), 1199.98);
        assert_eq!(LayoutSider::breakpoint_max_width(Breakpoint::Xxl), 1599.98);
        assert_eq!(LayoutSider::breakpoint_max_width(Breakpoint::Xxxl), 1919.98);
        assert!(LayoutSider::is_below_breakpoint(Breakpoint::Lg, 991.98));
        assert!(!LayoutSider::is_below_breakpoint(Breakpoint::Lg, 992.));
    }

    #[test]
    fn layout_token_derives_antd_defaults() {
        let token = GlobalToken::resolve(&ThemeConfig::default());
        let layout = token.layout_token(&ThemeConfig::default());
        assert_eq!(hex(layout.body_bg), "#f5f5f5");
        assert_eq!(hex(layout.header_bg), "#001529");
        assert_eq!(layout.header_height, 64.);
        assert_eq!(layout.header_padding, crate::theme::Padding::xy(0., 50.));
        assert_eq!(layout.header_padding.to_string(), "0 50px");
        assert_eq!(layout.footer_padding, crate::theme::Padding::xy(24., 50.));
        assert_eq!(layout.footer_padding.to_string(), "24px 50px");
        assert_eq!(hex(layout.sider_bg), "#001529");
        assert_eq!(hex(layout.trigger_bg), "#002140");
        assert_eq!(layout.trigger_height, 48.);
        assert_eq!(layout.zero_trigger_width, 40.);
        assert_eq!(layout.zero_trigger_height, 40.);
        assert_eq!(hex(layout.light_sider_bg), "#ffffff");
    }

    #[test]
    fn layout_token_patch_and_padding_serde() {
        let token = GlobalToken::resolve(&ThemeConfig::default());
        let json = serde_json::to_value(token.layout_token(&ThemeConfig::default())).unwrap();
        assert_eq!(json["headerPadding"], "0 50px");
        assert_eq!(json["footerPadding"], "24px 50px");

        let mut config = ThemeConfig::default();
        config.components.insert(
            "Layout".to_string(),
            ComponentTheme {
                layout: Some(LayoutTokenPatch {
                    body_bg: Some(Rgba::from_bytes(0xff, 0xff, 0xff, 0xff)),
                    header_bg: Some(Rgba::parse("#1677ff").unwrap()),
                    header_padding: Some(Padding::from("0 24px")),
                    sider_bg: Some(Rgba::parse("#800080").unwrap()),
                    ..Default::default()
                }),
                ..Default::default()
            },
        );
        let global = GlobalToken::resolve(&config);
        let layout = global.layout_token(&config);
        assert_eq!(hex(layout.body_bg), "#ffffff");
        assert_eq!(hex(layout.header_bg), "#1677ff");
        assert_eq!(layout.header_padding, Padding::xy(0., 24.));
        assert_eq!(hex(layout.sider_bg), "#800080");
    }

    #[test]
    fn layout_token_compact_adjusts_sizes() {
        let config = ThemeConfig {
            algorithm: vec![Algorithm::Compact],
            ..Default::default()
        };
        let token = GlobalToken::resolve(&config);
        let layout = token.layout_token(&config);
        assert_eq!(layout.header_height, 56.);
        assert_eq!(layout.header_padding, crate::theme::Padding::xy(0., 43.75));
        assert_eq!(layout.footer_padding, crate::theme::Padding::xy(21., 43.75));
        assert_eq!(layout.trigger_height, 43.);
        assert_eq!(layout.zero_trigger_width, 35.);
    }
}
