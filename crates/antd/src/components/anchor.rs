//! antd 风格 Anchor 锚点组件。
//!
//! 对齐 antd `Anchor`：垂直 / 水平导航、嵌套链接、点击滚动到目标区域、
//! 根据滚动位置自动高亮当前锚点、自定义当前高亮、`onChange` / `onClick` 回调、
//! `offsetTop` / `bounds` / `targetOffset`（含单链接 `targetOffset`）、
//! `affix` / `showInkInFixed` 与组件级 Token 覆盖。
//!
//! GPUI 没有 DOM 的 `document.getElementById`。使用 [`AnchorTarget`] 包裹页面中的
//! 目标区域并指定 id，`href="#id"` 会自动关联到该目标；同时需要给 `Anchor` 传入
//! 滚动容器的 [`ScrollHandle`]（`scroll_handle` / `get_container`），用于读取滚动位置
//! 与执行滚动。

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::panic::Location;
use std::rc::Rc;
use std::sync::Arc;

use gpui::base::StyledExt as _;
use gpui::{
    canvas, div, point, px, relative, size, App, AnyElement, Bounds, ClickEvent, DispatchPhase,
    Div, Global, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, ScrollEvent,
    ScrollHandle, SharedString, StatefulInteractiveElement, Styled, StyleRefinement, Window,
};

use crate::theme::{self, AnchorToken, GlobalToken};

// ======================================================================
// ==                          类型定义                                ==
// ======================================================================

/// 锚点方向（对齐 antd `direction`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AnchorDirection {
    #[default]
    Vertical,
    Horizontal,
}

/// 单个锚点链接配置（对齐 antd `AnchorItem` / 旧版 `Anchor.Link`）。
///
/// 使用 [`AnchorItem::new`] / [`AnchorItem::link`] 创建，通过 `children` 添加嵌套链接。
#[derive(Clone)]
pub struct AnchorItem {
    key: SharedString,
    href: SharedString,
    title: SharedString,
    target: Option<SharedString>,
    replace: bool,
    target_offset: Option<f64>,
    children: Vec<AnchorItem>,
}

impl AnchorItem {
    /// 创建锚点链接（`key` 用于标识条目，`href` 支持 `#target-id` 形式）。
    pub fn new(
        key: impl Into<SharedString>,
        href: impl Into<SharedString>,
        title: impl Into<SharedString>,
    ) -> Self {
        Self {
            key: key.into(),
            href: href.into(),
            title: title.into(),
            target: None,
            replace: false,
            target_offset: None,
            children: Vec::new(),
        }
    }

    /// 便捷创建：`key` 默认与 `href` 相同。
    pub fn link(href: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        let href = href.into();
        Self::new(href.clone(), href, title)
    }

    /// 设置唯一 key。
    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = key.into();
        self
    }

    /// 设置链接地址（内部锚点使用 `#id`）。
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = href.into();
        self
    }

    /// 设置链接标题。
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// 设置链接 `target`（保留字段，用于回调读取）。
    pub fn target(mut self, target: impl Into<SharedString>) -> Self {
        self.target = Some(target.into());
        self
    }

    /// 设置 `replace` 标记（保留字段，用于回调读取）。
    pub fn replace(mut self, replace: bool) -> Self {
        self.replace = replace;
        self
    }

    /// 设置该链接的滚动目标偏移（优先级高于 Anchor 级 `targetOffset`）。
    pub fn target_offset(mut self, offset: f64) -> Self {
        self.target_offset = Some(offset);
        self
    }

    /// 添加嵌套子链接（仅垂直方向渲染，对齐 antd）。
    pub fn child(mut self, child: AnchorItem) -> Self {
        self.children.push(child);
        self
    }

    /// 批量添加嵌套子链接。
    pub fn children(mut self, children: impl IntoIterator<Item = AnchorItem>) -> Self {
        self.children.extend(children);
        self
    }

    fn link_info(&self) -> AnchorLinkInfo {
        AnchorLinkInfo {
            key: self.key.clone(),
            href: self.href.clone(),
            title: self.title.clone(),
            target: self.target.clone(),
            replace: self.replace,
            target_offset: self.target_offset,
        }
    }
}

/// 旧版 `Anchor.Link` 别名。
pub type AnchorLink = AnchorItem;

/// 链接运行时信息（传给 `onClick` 等回调）。
#[derive(Debug, Clone, PartialEq)]
pub struct AnchorLinkInfo {
    pub key: SharedString,
    pub href: SharedString,
    pub title: SharedString,
    pub target: Option<SharedString>,
    pub replace: bool,
    pub target_offset: Option<f64>,
}

/// 点击锚点事件（对应 antd `onClick(event, link)`）。
#[derive(Debug, Clone)]
pub struct AnchorClickEvent {
    pub link: AnchorLinkInfo,
    pub click: ClickEvent,
}

// ======================================================================
// ==                      目标区域与全局状态                          ==
// ======================================================================

/// 每个 `AnchorTarget` 在最近一帧测量到的窗口坐标边界。
#[derive(Default)]
struct AnchorTargetBounds {
    bounds: HashMap<SharedString, Bounds<Pixels>>,
}

impl Global for AnchorTargetBounds {}

/// 单个 Anchor 实例的当前高亮状态。
#[derive(Default, Clone)]
struct AnchorInstanceState {
    /// 经过 `getCurrentAnchor` 转换后展示的高亮链接。
    active: Option<SharedString>,
    /// 滚动 / 点击产生的原始高亮链接（未经 `getCurrentAnchor` 转换）。
    raw_active: Option<SharedString>,
}

/// 所有 Anchor 实例状态（按调用点 + `instance_key` 区分）。
#[derive(Default)]
struct AnchorGlobalState {
    instances: HashMap<usize, AnchorInstanceState>,
}

impl Global for AnchorGlobalState {}

fn anchor_instance_id(caller: &'static Location<'static>, instance_key: Option<usize>) -> usize {
    let mut hasher = std::hash::DefaultHasher::new();
    caller.file().hash(&mut hasher);
    caller.line().hash(&mut hasher);
    caller.column().hash(&mut hasher);
    instance_key.hash(&mut hasher);
    hasher.finish() as usize
}

fn anchor_state(cx: &App, instance_id: usize) -> AnchorInstanceState {
    cx.try_global::<AnchorGlobalState>()
        .and_then(|state| state.instances.get(&instance_id))
        .cloned()
        .unwrap_or_default()
}

/// 从 `href` 末尾解析 `#target-id`（对齐 antd `/#([^\t\r\n\f\v]+)$/`）。
fn anchor_target_id(href: &str) -> Option<&str> {
    let index = href.rfind('#')?;
    let fragment = &href[index + 1..];
    if fragment.is_empty()
        || fragment
            .chars()
            .any(|ch| matches!(ch, '\t' | '\r' | '\n' | '\u{000c}' | '\u{000b}'))
    {
        None
    } else {
        Some(fragment)
    }
}

fn flatten_items(items: &[AnchorItem], recursive: bool, out: &mut Vec<AnchorLinkInfo>) {
    for item in items {
        out.push(item.link_info());
        if recursive {
            flatten_items(&item.children, true, out);
        }
    }
}

/// 根据目标相对视口顶部的位置计算当前命中的原始链接（对齐 antd
/// `getInternalCurrentAnchor`）。
///
/// 仅保留 `top <= link_offset + bounds` 的目标，取其中 `top` 最大者；
/// 并列时保留先出现的链接。
fn resolve_active_link(
    links: &[AnchorLinkInfo],
    target_tops: &HashMap<SharedString, f32>,
    offset_top: f32,
    bounds: f32,
) -> Option<SharedString> {
    let mut current: Option<(SharedString, f32)> = None;

    for link in links {
        let Some(target_id) = anchor_target_id(link.href.as_ref()) else {
            continue;
        };
        let Some(&top) = target_tops.get(target_id) else {
            continue;
        };
        let link_offset = link
            .target_offset
            .map(|value| value as f32)
            .unwrap_or(offset_top);
        if top <= link_offset + bounds {
            let replace = match &current {
                Some((_, current_top)) => top > *current_top,
                None => true,
            };
            if replace {
                current = Some((link.href.clone(), top));
            }
        }
    }

    current.map(|(link, _)| link)
}

/// 计算点击链接后的滚动偏移（GPUI 的滚动偏移为 `[-max_scroll, 0]` 的负值）。
fn scroll_axis_offset(
    current_offset: f32,
    viewport_start: f32,
    target_start: f32,
    target_offset: f32,
    max_scroll: f32,
) -> f32 {
    let delta = (target_start - viewport_start) - target_offset;
    (current_offset - delta).clamp(-max_scroll.max(0.), 0.)
}

// ======================================================================
// ==                      AnchorTarget 目标标记                       ==
// ======================================================================

/// 锚点目标区域包装器。
///
/// GPUI 没有 DOM id 查询能力，通过 [`AnchorTarget`] 包裹需要被锚定的内容并指定 id，
/// 组件会在绘制时记录该区域的窗口坐标，供 `Anchor` 的滚动定位与高亮计算使用。
///
/// 用法：
/// ```ignore
/// AnchorTarget::new("part-1").child(
///     div().h(px(300.)).child("Part 1 content"),
/// )
/// ```
#[derive(IntoElement)]
pub struct AnchorTarget {
    id: SharedString,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl AnchorTarget {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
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
}

impl Styled for AnchorTarget {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AnchorTarget {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let id = self.id;
        div()
            .relative()
            .w_full()
            .refine_style(&self.style)
            .on_children_prepainted(move |bounds, _window, cx| {
                let mut iter = bounds.into_iter();
                let Some(first) = iter.next() else {
                    return;
                };
                let mut left = f32::from(first.origin.x);
                let mut top = f32::from(first.origin.y);
                let mut right = left + f32::from(first.size.width);
                let mut bottom = top + f32::from(first.size.height);
                for child in iter {
                    let child_left = f32::from(child.origin.x);
                    let child_top = f32::from(child.origin.y);
                    left = left.min(child_left);
                    top = top.min(child_top);
                    right = right.max(child_left + f32::from(child.size.width));
                    bottom = bottom.max(child_top + f32::from(child.size.height));
                }
                let measured = Bounds::new(
                    point(px(left), px(top)),
                    size(px((right - left).max(0.)), px((bottom - top).max(0.))),
                );
                let previous = cx
                    .try_global::<AnchorTargetBounds>()
                    .and_then(|targets| targets.bounds.get(&id).copied());
                let changed = match previous {
                    Some(old) => {
                        (f32::from(old.origin.x) - left).abs() > 0.01
                            || (f32::from(old.origin.y) - top).abs() > 0.01
                            || (f32::from(old.size.width) - f32::from(measured.size.width)).abs()
                                > 0.01
                            || (f32::from(old.size.height) - f32::from(measured.size.height)).abs()
                                > 0.01
                    }
                    None => true,
                };
                if changed {
                    cx.default_global::<AnchorTargetBounds>()
                        .bounds
                        .insert(id.clone(), measured);
                    cx.refresh_windows();
                }
            })
            .children(self.children)
    }
}

// ======================================================================
// ==                         Anchor 组件                              ==
// ======================================================================

type AnchorChangeCallback = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;
type AnchorClickCallback = Rc<dyn Fn(&AnchorClickEvent, &mut Window, &mut App) + 'static>;
type AnchorCurrentCallback = Rc<dyn Fn(&str) -> SharedString + 'static>;

#[derive(Clone)]
struct AnchorPaintRuntime {
    instance_id: usize,
    links: Rc<Vec<AnchorLinkInfo>>,
    scroll_handle: Option<ScrollHandle>,
    offset_top: f32,
    bounds: f32,
    get_current_anchor: Option<AnchorCurrentCallback>,
    on_change: Option<AnchorChangeCallback>,
}

#[derive(Clone)]
struct AnchorClickRuntime {
    instance_id: usize,
    scroll_handle: Option<ScrollHandle>,
    target_offset: Option<f64>,
    offset_top: f64,
    get_current_anchor: Option<AnchorCurrentCallback>,
    on_change: Option<AnchorChangeCallback>,
    on_click: Option<AnchorClickCallback>,
}

struct AnchorRenderContext {
    token: Arc<GlobalToken>,
    component_token: AnchorToken,
    active: Option<SharedString>,
    ink_visible: bool,
    click_runtime: Rc<AnchorClickRuntime>,
    instance_id: usize,
}

/// antd Anchor 锚点导航。用法：
/// ```ignore
/// let handle = ScrollHandle::new();
///
/// Anchor::new()
///     .scroll_handle(&handle)
///     .items([
///         AnchorItem::new("part-1", "#part-1", "Part 1"),
///         AnchorItem::new("part-2", "#part-2", "Part 2"),
///     ])
///
/// // 页面内容
/// div().id("scroll").overflow_y_scroll().track_scroll(&handle).child(
///     AnchorTarget::new("part-1").child(div().h(px(400.)).child("Part 1"))
/// )
/// ```
#[derive(IntoElement)]
pub struct Anchor {
    items: Vec<AnchorItem>,
    direction: AnchorDirection,
    offset_top: f64,
    bounds: f64,
    affix: bool,
    show_ink_in_fixed: bool,
    replace: bool,
    target_offset: Option<f64>,
    scroll_handle: Option<ScrollHandle>,
    get_current_anchor: Option<AnchorCurrentCallback>,
    on_change: Option<AnchorChangeCallback>,
    on_click: Option<AnchorClickCallback>,
    theme: Option<Arc<GlobalToken>>,
    component_token: Option<AnchorToken>,
    style: StyleRefinement,
    instance_key: Option<usize>,
    caller: &'static Location<'static>,
}

impl Default for Anchor {
    fn default() -> Self {
        Self::new()
    }
}

impl Anchor {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            direction: AnchorDirection::Vertical,
            offset_top: 0.,
            bounds: 5.,
            affix: true,
            show_ink_in_fixed: false,
            replace: false,
            target_offset: None,
            scroll_handle: None,
            get_current_anchor: None,
            on_change: None,
            on_click: None,
            theme: None,
            component_token: None,
            style: StyleRefinement::default(),
            instance_key: None,
            caller: Location::caller(),
        }
    }

    /// 设置方向（`Vertical` / `Horizontal`）。
    pub fn direction(mut self, direction: AnchorDirection) -> Self {
        self.direction = direction;
        self
    }

    /// 垂直方向（默认）。
    pub fn vertical(mut self) -> Self {
        self.direction = AnchorDirection::Vertical;
        self
    }

    /// 水平方向。
    pub fn horizontal(mut self) -> Self {
        self.direction = AnchorDirection::Horizontal;
        self
    }

    /// 添加单个链接。
    pub fn item(mut self, item: AnchorItem) -> Self {
        self.items.push(item);
        self
    }

    /// 旧版 `Anchor.Link` 风格的添加方式，等价于 [`Self::item`]。
    pub fn link(self, link: AnchorItem) -> Self {
        self.item(link)
    }

    /// 批量设置链接。
    pub fn items(mut self, items: impl IntoIterator<Item = AnchorItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// 使用链接列表创建 Anchor。
    #[track_caller]
    pub fn with_items(items: impl IntoIterator<Item = AnchorItem>) -> Self {
        Self::new().items(items)
    }

    /// 滚动监听 / 滚动定位使用的容器句柄（对应 antd `getContainer`）。
    pub fn scroll_handle(mut self, handle: &ScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    /// antd `getContainer` 别名。
    pub fn get_container(self, handle: &ScrollHandle) -> Self {
        self.scroll_handle(handle)
    }

    /// 锚点顶部偏移（目标高亮阈值 / 点击滚动偏移的默认值）。
    pub fn offset_top(mut self, offset_top: f64) -> Self {
        self.offset_top = offset_top;
        self
    }

    /// 高亮判定容差（px，默认 5，对齐 antd `bounds`）。
    pub fn bounds(mut self, bounds: f64) -> Self {
        self.bounds = bounds;
        self
    }

    /// 是否固定在容器中（对齐 antd `affix`，默认 true）。
    ///
    /// GPUI 无 CSS fixed 定位，此开关保留用于语义对齐，并控制固定态 ink 的显示。
    pub fn affix(mut self, affix: bool) -> Self {
        self.affix = affix;
        self
    }

    pub fn set_affix(self, affix: bool) -> Self {
        self.affix(affix)
    }

    /// `affix = false` 时是否仍显示 ink 指示条（对齐 antd `showInkInFixed`）。
    pub fn show_ink_in_fixed(mut self, show: bool) -> Self {
        self.show_ink_in_fixed = show;
        self
    }

    /// 点击链接是否使用 replace 语义（保留字段，由 `onClick` 读取）。
    pub fn replace(mut self, replace: bool) -> Self {
        self.replace = replace;
        self
    }

    pub fn set_replace(self, replace: bool) -> Self {
        self.replace(replace)
    }

    /// 点击滚动时的全局目标偏移。
    pub fn target_offset(mut self, offset: f64) -> Self {
        self.target_offset = Some(offset);
        self
    }

    /// 自定义当前高亮链接（对齐 antd `getCurrentAnchor`）。
    pub fn get_current_anchor<S, F>(mut self, callback: F) -> Self
    where
        S: Into<SharedString>,
        F: Fn(&str) -> S + 'static,
    {
        self.get_current_anchor = Some(Rc::new(move |link| callback(link).into()));
        self
    }

    /// 当前高亮变化回调（对应 antd `onChange(currentActiveLink)`）。
    pub fn on_change(
        mut self,
        callback: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    /// 点击链接回调（对应 antd `onClick(event, link)`）。
    pub fn on_click(
        mut self,
        callback: impl Fn(&AnchorClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(callback));
        self
    }

    /// 指定全局主题 token。
    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }

    /// 直接覆盖组件级 Token。
    pub fn component_token(mut self, token: AnchorToken) -> Self {
        self.component_token = Some(token);
        self
    }

    /// 同一调用点创建多个 Anchor 时用于区分内部状态。
    pub fn instance_key(mut self, key: impl Hash) -> Self {
        let mut hasher = std::hash::DefaultHasher::new();
        key.hash(&mut hasher);
        self.instance_key = Some(hasher.finish() as usize);
        self
    }
}

impl Styled for Anchor {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn update_anchor_from_scroll(
    runtime: &AnchorPaintRuntime,
    window: &mut Window,
    cx: &mut App,
) {
    let previous = anchor_state(cx, runtime.instance_id);

    let raw = {
        let handle = runtime.scroll_handle.as_ref();
        let targets = cx.try_global::<AnchorTargetBounds>();
        match (handle, targets) {
            (Some(handle), Some(targets)) => {
                let viewport = handle.bounds();
                if viewport.size.height > px(0.) || viewport.size.width > px(0.) {
                    let mut tops = HashMap::with_capacity(targets.bounds.len());
                    for (id, bounds) in &targets.bounds {
                        tops.insert(
                            id.clone(),
                            f32::from(bounds.origin.y - viewport.origin.y),
                        );
                    }
                    resolve_active_link(
                        &runtime.links,
                        &tops,
                        runtime.offset_top,
                        runtime.bounds,
                    )
                } else {
                    previous.raw_active.clone()
                }
            }
            _ => previous.raw_active.clone(),
        }
    };

    let mapped = match &runtime.get_current_anchor {
        Some(callback) => {
            let mapped = callback(raw.as_deref().unwrap_or(""));
            if mapped.is_empty() {
                None
            } else {
                Some(mapped)
            }
        }
        None => raw.clone(),
    };

    let changed = previous.active != mapped;
    {
        let state = cx
            .default_global::<AnchorGlobalState>()
            .instances
            .entry(runtime.instance_id)
            .or_default();
        state.raw_active = raw.clone();
        if changed {
            state.active = mapped;
        }
    }

    if changed {
        if let Some(callback) = &runtime.on_change {
            let raw_link = raw.clone().unwrap_or_default();
            let callback = callback.clone();
            window.defer(cx, move |window, cx| {
                callback(raw_link.as_ref(), window, cx);
            });
        }
        cx.refresh_windows();
    }
}

fn scroll_to_anchor_link(
    runtime: &AnchorClickRuntime,
    link: &AnchorLinkInfo,
    cx: &mut App,
) {
    let Some(handle) = &runtime.scroll_handle else {
        return;
    };
    let Some(target_id) = anchor_target_id(link.href.as_ref()) else {
        return;
    };
    let Some(target) = cx
        .try_global::<AnchorTargetBounds>()
        .and_then(|targets| targets.bounds.get(target_id).copied())
    else {
        return;
    };
    let viewport = handle.bounds();
    if viewport.size.height <= px(0.) && viewport.size.width <= px(0.) {
        return;
    }
    let offset = handle.offset();
    let max_offset = handle.max_offset();
    let target_offset = link
        .target_offset
        .or(runtime.target_offset)
        .unwrap_or(runtime.offset_top) as f32;
    let next_y = scroll_axis_offset(
        f32::from(offset.y),
        f32::from(viewport.origin.y),
        f32::from(target.origin.y),
        target_offset,
        f32::from(max_offset.y),
    );
    handle.set_offset(point(offset.x, px(next_y)));
}

fn handle_anchor_click(
    runtime: &AnchorClickRuntime,
    link: &AnchorLinkInfo,
    event: &ClickEvent,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(callback) = &runtime.on_click {
        callback(
            &AnchorClickEvent {
                link: link.clone(),
                click: event.clone(),
            },
            window,
            cx,
        );
    }

    let previous = anchor_state(cx, runtime.instance_id);
    let mapped = match &runtime.get_current_anchor {
        Some(callback) => {
            let mapped = callback(link.href.as_ref());
            if mapped.is_empty() {
                None
            } else {
                Some(mapped)
            }
        }
        None => Some(link.href.clone()),
    };
    let force = previous.raw_active.as_ref() != Some(&link.href);
    let changed = previous.active != mapped;
    {
        let state = cx
            .default_global::<AnchorGlobalState>()
            .instances
            .entry(runtime.instance_id)
            .or_default();
        state.raw_active = Some(link.href.clone());
        if changed {
            state.active = mapped;
        }
    }

    if changed || force {
        if let Some(callback) = &runtime.on_change {
            callback(link.href.as_ref(), window, cx);
        }
    }

    scroll_to_anchor_link(runtime, link, cx);
    cx.refresh_windows();
}

fn render_vertical_items(
    items: Vec<AnchorItem>,
    depth: usize,
    ctx: &AnchorRenderContext,
) -> Vec<AnyElement> {
    items
        .into_iter()
        .enumerate()
        .map(|(index, item)| render_vertical_item(item, depth, index, ctx).into_any_element())
        .collect()
}

fn render_vertical_item(
    item: AnchorItem,
    depth: usize,
    index: usize,
    ctx: &AnchorRenderContext,
) -> Div {
    let token = &ctx.token;
    let component_token = &ctx.component_token;
    let info = item.link_info();
    let is_active = ctx.active.as_deref() == Some(info.href.as_ref());
    let has_children = !item.children.is_empty();

    let line_width_bold = token.map.line_width_bold as f32;
    let padding_inline = component_token.link_padding_inline_start as f32;
    let padding_block = if depth == 0 {
        component_token.link_padding_block as f32
    } else {
        (token.alias.padding_xxs / 2.) as f32
    };
    let title_margin_bottom = if has_children {
        (token.map.font_size / 14. * 3.) as f32
    } else {
        0.
    };

    let title_color = if is_active {
        token.map.color_primary
    } else {
        token.map.color_text
    };
    let hover_color = token.map.color_primary.to_hsla();
    let primary = token.map.color_primary.to_hsla();

    let click_runtime = ctx.click_runtime.clone();
    let click_info = info.clone();
    let mut title_row = div()
        .id(SharedString::from(format!(
            "anchor-link-{}-{}-{}-{}",
            ctx.instance_id, depth, index, info.key
        )))
        .relative()
        .flex()
        .items_center()
        .text_size(px(token.map.font_size as f32))
        .line_height(relative(token.map.line_height as f32))
        .text_color(title_color.to_hsla())
        .cursor_pointer()
        .hover(move |style| style.text_color(hover_color))
        .on_click(move |event: &ClickEvent, window, cx| {
            handle_anchor_click(&click_runtime, &click_info, event, window, cx);
        });

    if is_active && ctx.ink_visible {
        let ink_offset = line_width_bold + (depth as f32 + 1.) * padding_inline;
        title_row = title_row.child(
            div()
                .absolute()
                .left(px(-ink_offset))
                .top(px(0.))
                .bottom(px(0.))
                .w(px(line_width_bold))
                .bg(primary),
        );
    }

    title_row = title_row.child(info.title.clone());
    if title_margin_bottom > 0. {
        title_row = title_row.mb(px(title_margin_bottom));
    }

    let mut item_el = div()
        .flex()
        .flex_col()
        .pl(px(padding_inline))
        .pt(px(padding_block))
        .pb(px(padding_block))
        .child(title_row);

    if has_children {
        let children = render_vertical_items(item.children, depth + 1, ctx);
        item_el = item_el.child(div().flex().flex_col().children(children));
    }

    item_el
}

fn render_horizontal_items(
    items: Vec<AnchorItem>,
    ctx: &AnchorRenderContext,
) -> Vec<AnyElement> {
    items
        .into_iter()
        .enumerate()
        .map(|(index, item)| render_horizontal_item(item, index, ctx).into_any_element())
        .collect()
}

fn render_horizontal_item(item: AnchorItem, index: usize, ctx: &AnchorRenderContext) -> Div {
    let token = &ctx.token;
    let component_token = &ctx.component_token;
    let info = item.link_info();
    let is_active = ctx.active.as_deref() == Some(info.href.as_ref());

    let line_width_bold = token.map.line_width_bold as f32;
    let padding_inline = if index == 0 {
        0.
    } else {
        component_token.link_padding_inline_start as f32
    };
    let padding_block = component_token.link_padding_block as f32;
    let title_color = if is_active {
        token.map.color_primary
    } else {
        token.map.color_text
    };
    let hover_color = token.map.color_primary.to_hsla();
    let primary = token.map.color_primary.to_hsla();

    let click_runtime = ctx.click_runtime.clone();
    let click_info = info.clone();
    let title_row = div()
        .id(SharedString::from(format!(
            "anchor-horizontal-link-{}-{}-{}",
            ctx.instance_id, index, info.key
        )))
        .flex()
        .items_center()
        .text_size(px(token.map.font_size as f32))
        .line_height(relative(token.map.line_height as f32))
        .text_color(title_color.to_hsla())
        .cursor_pointer()
        .hover(move |style| style.text_color(hover_color))
        .on_click(move |event: &ClickEvent, window, cx| {
            handle_anchor_click(&click_runtime, &click_info, event, window, cx);
        })
        .child(info.title.clone());

    let mut item_el = div()
        .relative()
        .flex()
        .flex_shrink_0()
        .items_center()
        .pl(px(padding_inline))
        .pt(px(padding_block))
        .pb(px(padding_block))
        .child(title_row);

    if is_active && ctx.ink_visible {
        item_el = item_el.child(
            div()
                .absolute()
                .left(px(padding_inline))
                .right(px(0.))
                .bottom(px(0.))
                .h(px(line_width_bold))
                .bg(primary),
        );
    }

    item_el
}

impl RenderOnce for Anchor {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Anchor {
            items,
            direction,
            offset_top,
            bounds,
            affix,
            show_ink_in_fixed,
            replace: _,
            target_offset,
            scroll_handle,
            get_current_anchor,
            on_change,
            on_click,
            theme,
            component_token,
            style,
            instance_key,
            caller,
        } = self;

        let token = theme.unwrap_or_else(|| theme::current(cx));
        let config = cx
            .try_global::<theme::AntTheme>()
            .map(|theme| theme.config.clone())
            .unwrap_or_default();
        let component_token = component_token.unwrap_or_else(|| token.anchor_token(&config));
        let instance_id = anchor_instance_id(caller, instance_key);

        let mut links = Vec::new();
        flatten_items(&items, direction == AnchorDirection::Vertical, &mut links);
        let links = Rc::new(links);

        let active = cx
            .try_global::<AnchorGlobalState>()
            .and_then(|state| state.instances.get(&instance_id))
            .and_then(|state| state.active.clone());

        let ink_visible = affix || show_ink_in_fixed;
        let effective_offset_top = target_offset.unwrap_or(offset_top);

        let click_runtime = Rc::new(AnchorClickRuntime {
            instance_id,
            scroll_handle: scroll_handle.clone(),
            target_offset,
            offset_top,
            get_current_anchor: get_current_anchor.clone(),
            on_change: on_change.clone(),
            on_click,
        });

        let paint_runtime = AnchorPaintRuntime {
            instance_id,
            links,
            scroll_handle,
            offset_top: effective_offset_top as f32,
            bounds: bounds as f32,
            get_current_anchor,
            on_change,
        };

        let render_ctx = AnchorRenderContext {
            token: token.clone(),
            component_token,
            active: active.clone(),
            ink_visible,
            click_runtime,
            instance_id,
        };

        let tracker_runtime = paint_runtime.clone();
        let tracker = canvas(
            |_, _, _| (),
            move |_bounds, _state, window, cx| {
                if let Some(handle) = &tracker_runtime.scroll_handle {
                    let handle_for_event = handle.clone();
                    window.on_mouse_event(move |event: &ScrollEvent, phase, _window, cx| {
                        if phase == DispatchPhase::Bubble {
                            let bounds = handle_for_event.bounds();
                            if bounds.size.width > px(0.)
                                && bounds.size.height > px(0.)
                                && bounds.contains(&event.position)
                            {
                                cx.refresh_windows();
                            }
                        }
                    });
                }
                update_anchor_from_scroll(&tracker_runtime, window, cx);
            },
        )
        .absolute()
        .left(px(0.))
        .top(px(0.))
        .w(px(1.))
        .h(px(1.));

        let line_width_bold = token.map.line_width_bold as f32;
        let split_color = token.alias.color_split.to_hsla();

        let root = match direction {
            AnchorDirection::Vertical => {
                let children = render_vertical_items(items, 0, &render_ctx);
                let rail = div()
                    .absolute()
                    .left(px(0.))
                    .top(px(0.))
                    .bottom(px(0.))
                    .w(px(line_width_bold))
                    .bg(split_color);
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .pl(px(line_width_bold))
                            .child(rail)
                            .children(children),
                    )
                    .child(tracker)
            }
            AnchorDirection::Horizontal => {
                let children = render_horizontal_items(items, &render_ctx);
                let line_width = token.seed.line_width as f32;
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .w_full()
                    .child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .right(px(0.))
                            .bottom(px(0.))
                            .h(px(line_width))
                            .bg(split_color),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!(
                                "anchor-horizontal-scroll-{}",
                                instance_id
                            )))
                            .flex()
                            .flex_row()
                            .items_center()
                            .overflow_x_scroll()
                            .children(children),
                    )
                    .child(tracker)
            }
        };

        root.refine_style(&style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Algorithm, ComponentTheme, ThemeConfig};

    fn link(key: &str, href: &str) -> AnchorLinkInfo {
        AnchorLinkInfo {
            key: SharedString::from(key.to_string()),
            href: SharedString::from(href.to_string()),
            title: SharedString::from(key.to_string()),
            target: None,
            replace: false,
            target_offset: None,
        }
    }

    #[test]
    fn target_id_parses_trailing_fragment() {
        assert_eq!(anchor_target_id("#part-1"), Some("part-1"));
        assert_eq!(anchor_target_id("https://example.com/page#api"), Some("api"));
        assert_eq!(anchor_target_id("part-1"), None);
        assert_eq!(anchor_target_id("#"), None);
        assert_eq!(anchor_target_id("#bad\nid"), None);
        assert_eq!(anchor_target_id("https://example.com"), None);
    }

    #[test]
    fn resolve_active_link_matches_antd_selection() {
        let links = [
            link("1", "#part-1"),
            link("2", "#part-2"),
            link("3", "#part-3"),
        ];
        let mut tops = HashMap::new();
        tops.insert(SharedString::from("part-1"), -400.);
        tops.insert(SharedString::from("part-2"), -10.);
        tops.insert(SharedString::from("part-3"), 300.);

        // part-2 已进入视口顶部（top <= offsetTop + bounds），part-3 尚未进入。
        assert_eq!(
            resolve_active_link(&links, &tops, 0., 5.),
            Some(SharedString::from("#part-2"))
        );

        // part-3 接近顶部，bounds 容差内命中。
        tops.insert(SharedString::from("part-3"), 4.);
        assert_eq!(
            resolve_active_link(&links, &tops, 0., 5.),
            Some(SharedString::from("#part-3"))
        );

        // 所有目标都在阈值之下时返回 None。
        tops.clear();
        tops.insert(SharedString::from("part-1"), 100.);
        assert_eq!(resolve_active_link(&links, &tops, 0., 5.), None);
    }

    #[test]
    fn resolve_active_link_uses_offset_and_per_link_offset() {
        let mut second = link("2", "#part-2");
        second.target_offset = Some(80.);
        let links = [link("1", "#part-1"), second];
        let mut tops = HashMap::new();
        tops.insert(SharedString::from("part-1"), 50.);
        tops.insert(SharedString::from("part-2"), 70.);

        // 全局 offsetTop = 40：part-1 50 > 45 不命中，part-2 使用单链接 offset 80：
        // 70 <= 85 命中。
        assert_eq!(
            resolve_active_link(&links, &tops, 40., 5.),
            Some(SharedString::from("#part-2"))
        );

        // 单链接 offset 未设置时使用全局 offsetTop。
        let links = [link("1", "#part-1")];
        tops.insert(SharedString::from("part-1"), 50.);
        assert_eq!(resolve_active_link(&links, &tops, 40., 5.), None);
        assert_eq!(
            resolve_active_link(&links, &tops, 46., 5.),
            Some(SharedString::from("#part-1"))
        );
    }

    #[test]
    fn scroll_offset_aligns_target_and_clamps() {
        // viewport 从 100 开始，目标当前在 500，滚动偏移 0，目标偏移 40：
        // 需要向下滚动 (500 - 100 - 40) = 360。
        assert_eq!(scroll_axis_offset(0., 100., 500., 40., 1000.), -360.);
        // 已滚动 -200 时目标相对视口顶部为 40，继续对齐到顶部需要再滚动 40。
        assert_eq!(scroll_axis_offset(-200., 100., 140., 0., 1000.), -240.);
        // 超过最大可滚动距离时钳制到 -maxScroll。
        assert_eq!(scroll_axis_offset(0., 0., 2000., 0., 500.), -500.);
        // 目标在视口上方时不向下钳制超过 0。
        assert_eq!(scroll_axis_offset(0., 100., 20., 0., 1000.), 0.);
    }

    #[test]
    fn flatten_items_collects_nested_links_only_when_recursive() {
        let items = vec![
            AnchorItem::new("1", "#a", "A").children(vec![
                AnchorItem::new("2", "#b", "B"),
                AnchorItem::new("3", "#c", "C"),
            ]),
            AnchorItem::new("4", "#d", "D"),
        ];
        let mut flat = Vec::new();
        flatten_items(&items, true, &mut flat);
        let hrefs: Vec<&str> = flat.iter().map(|info| info.href.as_ref()).collect();
        assert_eq!(hrefs, vec!["#a", "#b", "#c", "#d"]);

        let mut horizontal = Vec::new();
        flatten_items(&items, false, &mut horizontal);
        let hrefs: Vec<&str> = horizontal.iter().map(|info| info.href.as_ref()).collect();
        assert_eq!(hrefs, vec!["#a", "#d"]);
    }

    #[test]
    fn defaults_match_antd_anchor() {
        let anchor = Anchor::new();
        assert_eq!(anchor.direction, AnchorDirection::Vertical);
        assert_eq!(anchor.bounds, 5.);
        assert_eq!(anchor.offset_top, 0.);
        assert!(anchor.affix);
        assert!(!anchor.show_ink_in_fixed);
        assert!(anchor.target_offset.is_none());
        assert!(anchor.scroll_handle.is_none());

        let horizontal = Anchor::new().horizontal();
        assert_eq!(horizontal.direction, AnchorDirection::Horizontal);
    }

    #[test]
    fn anchor_token_derives_and_patch_applies() {
        let config = ThemeConfig::default();
        let token = GlobalToken::resolve(&config);
        let anchor = token.anchor_token(&config);
        assert_eq!(anchor.link_padding_block, 4.);
        assert_eq!(anchor.link_padding_inline_start, 16.);

        let mut config = ThemeConfig::default();
        config.components.insert(
            "Anchor".to_string(),
            ComponentTheme {
                anchor: Some(crate::theme::AnchorTokenPatch {
                    link_padding_block: Some(8.),
                    link_padding_inline_start: Some(24.),
                }),
                ..Default::default()
            },
        );
        let token = GlobalToken::resolve(&config);
        let anchor = token.anchor_token(&config);
        assert_eq!(anchor.link_padding_block, 8.);
        assert_eq!(anchor.link_padding_inline_start, 24.);

        let json = serde_json::to_value(&anchor).unwrap();
        assert_eq!(json["linkPaddingBlock"], 8.0);
        assert_eq!(json["linkPaddingInlineStart"], 24.0);
    }

    #[test]
    fn anchor_token_compact_algorithm_shrinks_padding() {
        let config = ThemeConfig {
            algorithm: vec![Algorithm::Compact],
            ..Default::default()
        };
        let token = GlobalToken::resolve(&config);
        let anchor = token.anchor_token(&config);
        // paddingXXS 在紧凑算法下保持不变，linkPaddingInlineStart 使用 padding 随算法缩小。
        assert_eq!(anchor.link_padding_block, 4.);
        assert!(anchor.link_padding_inline_start < 16.);
    }
}
