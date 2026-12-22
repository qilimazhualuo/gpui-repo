//! antd 风格 Dropdown 下拉菜单组件。
//!
//! 对齐 antd `Dropdown` / `Dropdown.Button`：`menu.items`（文本 / 自定义元素标签、
//! 图标、额外内容、危险项、禁用项、选中项、分隔线、分组、子菜单、逐项点击回调）、
//! `placement`（12 种弹出位置）、`trigger`（click / hover / contextMenu 可组合）、
//! `arrow`（含 `pointAtCenter`）、受控 / 非受控 `open`、`onOpenChange`（区分
//! trigger / menu 来源）、`disabled`、`destroyOnHidden`、组件 Token 覆盖。
//!
//! 实现基于 `gpui::base::Popover`：菜单关闭时不渲染内容（等价于始终销毁隐藏内容），
//! 悬浮触发带 100ms 关闭延迟以便指针移入菜单面板；子菜单通过嵌套 `Popover`
//! 在菜单项右侧展开（悬浮菜单项或点击展开）。

use std::cell::Cell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::panic::Location;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use antd_icons::{CaretUpFilled, DownOutlined, RightOutlined};
use gpui::base::{Popover, PopoverState, StyledExt as _};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    canvas, div, px, relative, Anchor as GpuiAnchor, AnyElement, App, Bounds, ClickEvent,
    ElementId, Global, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _,
    Pixels, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled, StyleRefinement,
    Window,
};

use crate::theme::{self, DropdownToken, GlobalToken};

/// 悬浮触发菜单的延迟关闭时长（毫秒），对齐 antd 悬浮交互的移入容错。
const HOVER_CLOSE_DELAY_MS: u64 = 100;
/// 箭头距菜单水平边缘的偏移（px，对齐 antd CSS 变量 `arrowOffsetHorizontal`）。
const ARROW_OFFSET_HORIZONTAL: f32 = 12.;
/// 箭头距菜单垂直边缘的偏移（px，对齐 antd CSS 变量 `arrowOffsetVertical`）。
const ARROW_OFFSET_VERTICAL: f32 = 8.;
/// 菜单面板最小宽度（px，对齐 antd `ant-dropdown-menu` 默认最小宽度）。
const MENU_MIN_WIDTH: f32 = 128.;

// ======================================================================
// ==                          类型定义                                ==
// ======================================================================

/// 下拉菜单弹出位置（对齐 antd `placement` 全部 12 种取值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DropdownPlacement {
    #[default]
    BottomLeft,
    Bottom,
    BottomRight,
    TopLeft,
    Top,
    TopRight,
    Left,
    LeftTop,
    LeftBottom,
    Right,
    RightTop,
    RightBottom,
}

impl DropdownPlacement {
    /// 对应 antd 官网文档中的 camelCase 名称。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BottomLeft => "bottomLeft",
            Self::Bottom => "bottom",
            Self::BottomRight => "bottomRight",
            Self::TopLeft => "topLeft",
            Self::Top => "top",
            Self::TopRight => "topRight",
            Self::Left => "left",
            Self::LeftTop => "leftTop",
            Self::LeftBottom => "leftBottom",
            Self::Right => "right",
            Self::RightTop => "rightTop",
            Self::RightBottom => "rightBottom",
        }
    }

    /// 菜单相对触发元素的 GPUI `Anchor` 锚点。
    pub const fn gpui_anchor(self) -> GpuiAnchor {
        match self {
            // 菜单在触发元素下方：锚定触发元素的底边。
            Self::BottomLeft => GpuiAnchor::TopLeft,
            Self::Bottom => GpuiAnchor::TopCenter,
            Self::BottomRight => GpuiAnchor::TopRight,
            // 菜单在触发元素上方：锚定触发元素的顶边。
            Self::TopLeft => GpuiAnchor::BottomLeft,
            Self::Top => GpuiAnchor::BottomCenter,
            Self::TopRight => GpuiAnchor::BottomRight,
            // 菜单在触发元素右侧：锚定触发元素右边中点。
            Self::Right | Self::RightTop | Self::RightBottom => GpuiAnchor::LeftCenter,
            // 菜单在触发元素左侧：锚定触发元素左边中点。
            Self::Left | Self::LeftTop | Self::LeftBottom => GpuiAnchor::RightCenter,
        }
    }

    fn arrow_side(self) -> ArrowSide {
        match self {
            Self::BottomLeft | Self::Bottom | Self::BottomRight => ArrowSide::Top,
            Self::TopLeft | Self::Top | Self::TopRight => ArrowSide::Bottom,
            Self::Right | Self::RightTop | Self::RightBottom => ArrowSide::Left,
            Self::Left | Self::LeftTop | Self::LeftBottom => ArrowSide::Right,
        }
    }

    fn arrow_align(self) -> ArrowAlign {
        match self {
            Self::BottomLeft | Self::TopLeft | Self::LeftTop | Self::RightTop => {
                ArrowAlign::Start
            }
            Self::BottomRight | Self::TopRight | Self::LeftBottom | Self::RightBottom => {
                ArrowAlign::End
            }
            Self::Bottom
            | Self::Top
            | Self::Left
            | Self::Right => ArrowAlign::Center,
        }
    }
}

impl std::fmt::Display for DropdownPlacement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for DropdownPlacement {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(match value {
            "bottomLeft" => Self::BottomLeft,
            "bottom" => Self::Bottom,
            "bottomRight" => Self::BottomRight,
            "topLeft" => Self::TopLeft,
            "top" => Self::Top,
            "topRight" => Self::TopRight,
            "left" => Self::Left,
            "leftTop" => Self::LeftTop,
            "leftBottom" => Self::LeftBottom,
            "right" => Self::Right,
            "rightTop" => Self::RightTop,
            "rightBottom" => Self::RightBottom,
            _ => return Err(()),
        })
    }
}

/// 左右两侧弹出位置的纵向对齐方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SideVerticalAlign {
    Top,
    Bottom,
}

/// 左右两侧弹出位置中需要额外做纵向对齐的取值（顶部 / 底部对齐）；`left` / `right` 可交由
/// GPUI `LeftCenter` / `RightCenter` 锚点直接居中。
fn side_vertical_align(placement: DropdownPlacement) -> Option<SideVerticalAlign> {
    match placement {
        DropdownPlacement::LeftTop | DropdownPlacement::RightTop => {
            Some(SideVerticalAlign::Top)
        }
        DropdownPlacement::LeftBottom | DropdownPlacement::RightBottom => {
            Some(SideVerticalAlign::Bottom)
        }
        _ => None,
    }
}

/// 计算 `LeftTop` / `LeftBottom` / `RightTop` / `RightBottom` 的上下补偿内边距。
///
/// GPUI `Popover` 的 `LeftCenter` / `RightCenter` 锚点只提供纵向居中，因此通过给弹出容器
/// 增加不对称的上下内边距并保持容器中心与触发元素中心重合，把菜单面板推到与触发元素
/// 顶部或底部对齐的位置。
fn side_alignment_padding(
    align: SideVerticalAlign,
    menu_height: f32,
    trigger_height: f32,
) -> (f32, f32) {
    let diff = menu_height - trigger_height;
    match align {
        SideVerticalAlign::Top => (diff.max(0.), (-diff).max(0.)),
        SideVerticalAlign::Bottom => ((-diff).max(0.), diff.max(0.)),
    }
}

/// 触发下拉菜单的行为（对齐 antd `trigger` 取值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DropdownTrigger {
    Click,
    #[default]
    Hover,
    ContextMenu,
}

impl DropdownTrigger {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Click => "click",
            Self::Hover => "hover",
            Self::ContextMenu => "contextMenu",
        }
    }
}

/// 打开 / 关闭状态的来源（对齐 antd `onOpenChange` 的 `info.source`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DropdownOpenSource {
    Trigger,
    Menu,
}

impl DropdownOpenSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Trigger => "trigger",
            Self::Menu => "menu",
        }
    }
}

/// `onOpenChange` 回调事件（`open` 为新的打开状态，`source` 为来源）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DropdownOpenChangeEvent {
    pub open: bool,
    pub source: DropdownOpenSource,
}

type DropdownClickCallback = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type DropdownOpenChangeCallback =
    Rc<dyn Fn(&DropdownOpenChangeEvent, &mut Window, &mut App) + 'static>;

/// 菜单项标签：文本或自定义元素。
pub enum DropdownLabel {
    Text(SharedString),
    Element(AnyElement),
}

impl DropdownLabel {
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self::Text(text.into())
    }

    pub fn element(element: impl IntoElement) -> Self {
        Self::Element(element.into_any_element())
    }

    #[cfg(test)]
    fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text.as_ref()),
            Self::Element(_) => None,
        }
    }
}

/// 菜单项类型（对齐 antd `MenuProps['items']` 的 `type`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DropdownMenuItemType {
    #[default]
    Item,
    Divider,
    Group,
}

/// 下拉菜单项（对齐 antd `MenuProps['items']` / `ItemType`）。
///
/// 字段支持 `key`、`label`（文本或自定义元素）、`icon`、`extra`（右侧额外内容）、
/// `danger`、`disabled`、`selected`、`children`（子菜单）与 `on_click`。
pub struct DropdownMenuItem {
    key: Option<SharedString>,
    item_type: DropdownMenuItemType,
    label: Option<DropdownLabel>,
    icon: Option<AnyElement>,
    extra: Option<DropdownLabel>,
    danger: bool,
    disabled: bool,
    selected: bool,
    children: Vec<DropdownMenuItem>,
    on_click: Option<DropdownClickCallback>,
}

impl DropdownMenuItem {
    /// 创建普通文本菜单项。
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: Some(key.into()),
            item_type: DropdownMenuItemType::Item,
            label: Some(DropdownLabel::text(label)),
            icon: None,
            extra: None,
            danger: false,
            disabled: false,
            selected: false,
            children: Vec::new(),
            on_click: None,
        }
    }

    /// 创建标签为自定义元素的菜单项。
    pub fn element(key: impl Into<SharedString>, label: impl IntoElement) -> Self {
        Self {
            key: Some(key.into()),
            item_type: DropdownMenuItemType::Item,
            label: Some(DropdownLabel::element(label)),
            icon: None,
            extra: None,
            danger: false,
            disabled: false,
            selected: false,
            children: Vec::new(),
            on_click: None,
        }
    }

    /// 创建分隔线项（对应 antd `{ type: 'divider' }`）。
    pub fn divider() -> Self {
        Self {
            key: None,
            item_type: DropdownMenuItemType::Divider,
            label: None,
            icon: None,
            extra: None,
            danger: false,
            disabled: false,
            selected: false,
            children: Vec::new(),
            on_click: None,
        }
    }

    /// 创建分组标题项（对应 antd `{ type: 'group', label, children }`）。
    pub fn group(label: impl Into<SharedString>) -> Self {
        Self {
            key: None,
            item_type: DropdownMenuItemType::Group,
            label: Some(DropdownLabel::text(label)),
            icon: None,
            extra: None,
            danger: false,
            disabled: false,
            selected: false,
            children: Vec::new(),
            on_click: None,
        }
    }

    /// 创建带子菜单的菜单项。
    pub fn submenu(
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        children: impl IntoIterator<Item = DropdownMenuItem>,
    ) -> Self {
        Self::new(key, label).children(children)
    }

    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// 设置文本标签。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(DropdownLabel::text(label));
        self
    }

    /// 设置自定义元素标签。
    pub fn label_element(mut self, label: impl IntoElement) -> Self {
        self.label = Some(DropdownLabel::element(label));
        self
    }

    /// 设置左侧图标（图标字号跟随 `fontSizeIcon`）。
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// 设置右侧额外内容（文本）。
    pub fn extra(mut self, extra: impl Into<SharedString>) -> Self {
        self.extra = Some(DropdownLabel::text(extra));
        self
    }

    /// 设置右侧额外内容（自定义元素）。
    pub fn extra_element(mut self, extra: impl IntoElement) -> Self {
        self.extra = Some(DropdownLabel::element(extra));
        self
    }

    /// 危险项样式。
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// 禁用菜单项。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 选中态（配合可选中菜单示例使用）。
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// 追加子菜单项（非空时渲染为带右箭头的子菜单）。
    pub fn child(mut self, child: DropdownMenuItem) -> Self {
        self.children.push(child);
        self
    }

    /// 批量设置子菜单项。
    pub fn children(mut self, children: impl IntoIterator<Item = DropdownMenuItem>) -> Self {
        self.children.extend(children);
        self
    }

    /// 点击回调（仅普通菜单项触发；子菜单项点击展开子菜单）。
    pub fn on_click(
        mut self,
        callback: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(callback));
        self
    }
}

/// 下拉菜单数据源（对齐 antd `menu={{ items }}`）。
pub struct DropdownMenu {
    items: Vec<DropdownMenuItem>,
}

impl DropdownMenu {
    pub fn new(items: impl IntoIterator<Item = DropdownMenuItem>) -> Self {
        Self {
            items: items.into_iter().collect(),
        }
    }

    pub fn item(mut self, item: DropdownMenuItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = DropdownMenuItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl From<Vec<DropdownMenuItem>> for DropdownMenu {
    fn from(items: Vec<DropdownMenuItem>) -> Self {
        Self { items }
    }
}

impl<const N: usize> From<[DropdownMenuItem; N]> for DropdownMenu {
    fn from(items: [DropdownMenuItem; N]) -> Self {
        Self {
            items: Vec::from(items),
        }
    }
}

// ======================================================================
// ==                        全局状态与工具                             ==
// ======================================================================

#[derive(Default, Clone)]
struct DropdownInstanceState {
    /// 是否已完成首次渲染（用于只应用一次 `default_open`）。
    initialized: bool,
    /// 最近一次有效打开状态（受控时每次渲染同步为受控值）。
    open: bool,
    trigger_hovered: bool,
    panel_hovered: bool,
    /// 延迟关闭代际号，进入触发区 / 菜单区时递增以取消先前定时器。
    hover_generation: u64,
    /// 本次鼠标按下是否命中触发区（用于区分关闭来源 trigger / menu）。
    trigger_pressed: bool,
    /// 当前展开的子菜单路径（如 `2/1`），包含祖先路径则祖先保持展开。
    active_submenu: Option<SharedString>,
    /// 左右两侧角落位置（Top / Bottom）用于校正纵向对齐的上下内边距。
    side_padding_top: f32,
    side_padding_bottom: f32,
    /// 当前对齐内边距是否已完成测量（未完成时先隐藏一帧，避免出现在居中位置闪烁）。
    side_padding_ready: bool,
}

impl DropdownInstanceState {
    fn reset_popup_transients(&mut self) {
        self.trigger_hovered = false;
        self.panel_hovered = false;
        self.trigger_pressed = false;
        self.active_submenu = None;
        self.side_padding_ready = false;
        self.hover_generation = self.hover_generation.wrapping_add(1);
    }
}

#[derive(Default)]
struct DropdownGlobalState {
    instances: HashMap<usize, DropdownInstanceState>,
}

impl Global for DropdownGlobalState {}

fn dropdown_instance_id(caller: &'static Location<'static>, key: Option<usize>) -> usize {
    let mut hasher = std::hash::DefaultHasher::new();
    caller.file().hash(&mut hasher);
    caller.line().hash(&mut hasher);
    caller.column().hash(&mut hasher);
    key.hash(&mut hasher);
    hasher.finish() as usize
}

fn hash_str(value: &str) -> usize {
    let mut hasher = std::hash::DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish() as usize
}

struct DropdownRuntime {
    instance_id: usize,
    on_open_change: Option<DropdownOpenChangeCallback>,
}

impl DropdownRuntime {
    fn new(instance_id: usize, on_open_change: Option<DropdownOpenChangeCallback>) -> Rc<Self> {
        Rc::new(Self {
            instance_id,
            on_open_change,
        })
    }
}

/// 更新实例的打开状态；仅在状态变化时触发用户 `onOpenChange` 并刷新窗口。
fn set_open(
    runtime: &DropdownRuntime,
    target: bool,
    source: DropdownOpenSource,
    window: &mut Window,
    cx: &mut App,
) {
    let changed = {
        let global = cx.default_global::<DropdownGlobalState>();
        let state = global.instances.entry(runtime.instance_id).or_default();
        if state.open == target {
            false
        } else {
            state.open = target;
            if target {
                state.active_submenu = None;
            } else {
                state.reset_popup_transients();
            }
            true
        }
    };
    if changed {
        if let Some(callback) = &runtime.on_open_change {
            callback(
                &DropdownOpenChangeEvent {
                    open: target,
                    source,
                },
                window,
                cx,
            );
        }
        cx.refresh_windows();
    }
}

fn set_active_submenu(runtime: &DropdownRuntime, desired: Option<SharedString>, cx: &mut App) {
    let changed = {
        let global = cx.default_global::<DropdownGlobalState>();
        let state = global.instances.entry(runtime.instance_id).or_default();
        if state.active_submenu != desired {
            state.active_submenu = desired;
            true
        } else {
            false
        }
    };
    if changed {
        cx.refresh_windows();
    }
}

fn schedule_hover_close(
    runtime: Rc<DropdownRuntime>,
    generation: u64,
    window: &mut Window,
    cx: &mut App,
) {
    let async_window = window.to_async(cx);
    async_window
        .spawn(async move |cx| {
            cx.background_executor()
                .timer(Duration::from_millis(HOVER_CLOSE_DELAY_MS))
                .await;
            cx.update(move |window, cx| {
                let should_close = {
                    let global = cx.default_global::<DropdownGlobalState>();
                    global.instances.get(&runtime.instance_id).is_some_and(|state| {
                        state.hover_generation == generation
                            && state.open
                            && !state.trigger_hovered
                            && !state.panel_hovered
                    })
                };
                if should_close {
                    set_open(&runtime, false, DropdownOpenSource::Trigger, window, cx);
                }
            })
            .ok();
        })
        .detach();
}

fn handle_trigger_hover(
    runtime: &Rc<DropdownRuntime>,
    hovered: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let (generation, should_schedule) = {
        let global = cx.default_global::<DropdownGlobalState>();
        let state = global.instances.entry(runtime.instance_id).or_default();
        state.trigger_hovered = hovered;
        state.hover_generation = state.hover_generation.wrapping_add(1);
        let generation = state.hover_generation;
        let should_schedule = !hovered && state.open && !state.panel_hovered;
        (generation, should_schedule)
    };
    if hovered {
        set_open(runtime, true, DropdownOpenSource::Trigger, window, cx);
    } else if should_schedule {
        schedule_hover_close(runtime.clone(), generation, window, cx);
    }
}

fn handle_panel_hover(
    runtime: &Rc<DropdownRuntime>,
    hovered: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let (generation, should_schedule) = {
        let global = cx.default_global::<DropdownGlobalState>();
        let state = global.instances.entry(runtime.instance_id).or_default();
        state.panel_hovered = hovered;
        state.hover_generation = state.hover_generation.wrapping_add(1);
        let generation = state.hover_generation;
        let should_schedule = !hovered && state.open && !state.trigger_hovered;
        (generation, should_schedule)
    };
    if should_schedule {
        schedule_hover_close(runtime.clone(), generation, window, cx);
    }
}

// ======================================================================
// ==                        面板渲染辅助                               ==
// ======================================================================

#[derive(Clone, Copy)]
enum ArrowSide {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Clone, Copy)]
enum ArrowAlign {
    Start,
    Center,
    End,
}

#[derive(Clone, Copy)]
struct ArrowSpec {
    side: ArrowSide,
    align: ArrowAlign,
}

#[derive(Clone)]
struct DropdownRenderContext {
    token: Arc<GlobalToken>,
    component_token: DropdownToken,
    runtime: Rc<DropdownRuntime>,
    allow_hover_close: bool,
    active_submenu: Option<SharedString>,
}

type PlacementMeasure = Rc<Cell<Option<(Bounds<Pixels>, Bounds<Pixels>)>>>;

struct SideAdjustSpec {
    align: SideVerticalAlign,
    padding_top: f32,
    padding_bottom: f32,
    visible: bool,
    measure: PlacementMeasure,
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

fn render_label(label: Option<DropdownLabel>) -> Option<AnyElement> {
    match label {
        Some(DropdownLabel::Text(text)) => {
            if text.is_empty() {
                None
            } else {
                Some(div().child(text).into_any_element())
            }
        }
        Some(DropdownLabel::Element(element)) => Some(element),
        None => None,
    }
}

fn render_arrow(spec: ArrowSpec, token: &GlobalToken) -> AnyElement {
    let color = token.map.color_bg_elevated.to_hsla();
    let rotation = match spec.side {
        ArrowSide::Top => 0.,
        ArrowSide::Bottom => 180.,
        ArrowSide::Left => 270.,
        ArrowSide::Right => 90.,
    };
    let icon = CaretUpFilled::new()
        .size(px(12.))
        .text_color(color)
        .rotate(rotation);
    let mut el = div().absolute().flex();
    el = match spec.side {
        ArrowSide::Top => el
            .top(px(-5.))
            .left(px(0.))
            .right(px(0.))
            .flex_row()
            .map(|el| match spec.align {
                ArrowAlign::Start => el.justify_start().pl(px(ARROW_OFFSET_HORIZONTAL)),
                ArrowAlign::Center => el.justify_center(),
                ArrowAlign::End => el.justify_end().pr(px(ARROW_OFFSET_HORIZONTAL)),
            }),
        ArrowSide::Bottom => el
            .bottom(px(-5.))
            .left(px(0.))
            .right(px(0.))
            .flex_row()
            .map(|el| match spec.align {
                ArrowAlign::Start => el.justify_start().pl(px(ARROW_OFFSET_HORIZONTAL)),
                ArrowAlign::Center => el.justify_center(),
                ArrowAlign::End => el.justify_end().pr(px(ARROW_OFFSET_HORIZONTAL)),
            }),
        ArrowSide::Left => el
            .left(px(-5.))
            .top(px(0.))
            .bottom(px(0.))
            .flex_col()
            .map(|el| match spec.align {
                ArrowAlign::Start => el.justify_start().pt(px(ARROW_OFFSET_VERTICAL)),
                ArrowAlign::Center => el.justify_center(),
                ArrowAlign::End => el.justify_end().pb(px(ARROW_OFFSET_VERTICAL)),
            }),
        ArrowSide::Right => el
            .right(px(-5.))
            .top(px(0.))
            .bottom(px(0.))
            .flex_col()
            .map(|el| match spec.align {
                ArrowAlign::Start => el.justify_start().pt(px(ARROW_OFFSET_VERTICAL)),
                ArrowAlign::Center => el.justify_center(),
                ArrowAlign::End => el.justify_end().pb(px(ARROW_OFFSET_VERTICAL)),
            }),
    };
    el.child(icon).into_any_element()
}

fn is_submenu_open(active: Option<&SharedString>, path: &str) -> bool {
    active.is_some_and(|active| {
        active.as_ref() == path
            || active
                .as_ref()
                .strip_prefix(path)
                .is_some_and(|rest| rest.starts_with('/'))
    })
}

fn render_menu_row(item: DropdownMenuItem, path: String, ctx: &DropdownRenderContext) -> AnyElement {
    let DropdownMenuItem {
        key: _,
        item_type,
        label,
        icon,
        extra,
        danger,
        disabled,
        selected,
        children,
        on_click,
    } = item;

    if item_type == DropdownMenuItemType::Divider {
        let divider_color = ctx.token.alias.color_split.to_hsla();
        return div()
            .h(px(1.))
            .mx(px(4.))
            .my(px(4.))
            .bg(divider_color)
            .into_any_element();
    }

    if item_type == DropdownMenuItemType::Group {
        let t = &ctx.token;
        let group_label = render_label(label);
        let mut group = div().flex().flex_col();
        if let Some(group_label) = group_label {
            group = group.child(
                div()
                    .px(px(16.))
                    .py(px(4.))
                    .text_size(px(12.))
                    .line_height(relative(t.map.line_height_sm as f32))
                    .text_color(t.map.color_text_secondary.to_hsla())
                    .child(group_label),
            );
        }
        let rows = render_menu_items(children, &path, ctx);
        return group.children(rows).into_any_element();
    }

    let t = &ctx.token;
    let has_children = !children.is_empty();
    let font_size = t.map.font_size as f32;
    let line_height = t.map.line_height as f32;
    let item_height = t.map.control_height_lg as f32;
    let radius = t.map.border_radius_lg as f32;
    let icon_size = t.alias.font_size_icon as f32;
    let gap = t.alias.margin_xs as f32;
    let padding_inline = t.alias.control_padding_horizontal as f32;
    let hover_bg = t.alias.control_item_bg_hover.to_hsla();
    let selected_bg = t.map.color_primary_bg.to_hsla();
    let selected_hover_bg = t.map.color_primary_bg_hover.to_hsla();
    let normal_color = t.map.color_text.to_hsla();
    let selected_color = t.map.color_primary_text.to_hsla();
    let danger_color = t.map.color_error_text.to_hsla();
    let danger_hover_color = t.map.color_error_text_hover.to_hsla();
    let disabled_color = t.alias.color_text_disabled.to_hsla();
    let secondary_color = t.map.color_text_secondary.to_hsla();

    let text_color = if disabled {
        disabled_color
    } else if danger {
        danger_color
    } else if selected {
        selected_color
    } else {
        normal_color
    };

    let label_el = render_label(label);
    let extra_el = render_label(extra);

    let mut row = div()
        .id(SharedString::from(format!(
            "dropdown-row-{}-{}",
            ctx.runtime.instance_id,
            path.replace('/', "-")
        )))
        .flex()
        .items_center()
        .gap(px(gap))
        .h(px(item_height))
        .mx(px(4.))
        .px(px(padding_inline))
        .rounded(px(radius))
        .text_size(px(font_size))
        .line_height(relative(line_height))
        .when(selected && !disabled, |el| el.bg(selected_bg))
        .text_color(text_color);

    if let Some(icon) = icon {
        row = row.child(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .text_size(px(icon_size))
                .child(icon),
        );
    }
    if let Some(label_el) = label_el {
        row = row.child(
            div()
                .flex()
                .items_center()
                .flex_auto()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .child(label_el),
        );
    } else {
        row = row.child(div().flex_1());
    }
    if let Some(extra_el) = extra_el {
        row = row.child(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .ml_auto()
                .text_size(px(font_size))
                .text_color(if disabled {
                    disabled_color
                } else if danger {
                    danger_color
                } else {
                    secondary_color
                })
                .child(extra_el),
        );
    }
    if has_children {
        row = row.child(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .ml_auto()
                .text_size(px(icon_size))
                .child(RightOutlined),
        );
    }

    if disabled {
        row = row.cursor_not_allowed();
    } else {
        let hover_style = move |style: StyleRefinement| {
            let style = if selected {
                style.bg(selected_hover_bg)
            } else {
                style.bg(hover_bg)
            };
            if danger {
                style.text_color(danger_hover_color)
            } else {
                style
            }
        };
        row = row.cursor_pointer().hover(hover_style);
    }

    // 子菜单悬浮意图：带 children 的项记录子菜单路径；普通项收起其子级，仅保留祖先子菜单。
    let hover_path = path.clone();
    let runtime_hover = ctx.runtime.clone();
    let is_disabled = disabled;
    row = row.on_hover(move |hovered, _window, cx| {
        if !*hovered || is_disabled {
            return;
        }
        if has_children {
            set_active_submenu(
                &runtime_hover,
                Some(SharedString::from(hover_path.clone())),
                cx,
            );
        } else {
            let parent = hover_path
                .rsplit_once('/')
                .map(|(parent, _)| SharedString::from(parent.to_string()));
            set_active_submenu(&runtime_hover, parent, cx);
        }
    });

    if !disabled && !has_children {
        let runtime_click = ctx.runtime.clone();
        let click_cb = on_click;
        row = row.on_click(move |event, window, cx| {
            if let Some(callback) = &click_cb {
                callback(event, window, cx);
            }
            set_open(
                &runtime_click,
                false,
                DropdownOpenSource::Menu,
                window,
                cx,
            );
        });
    } else if !disabled && has_children {
        let runtime_click = ctx.runtime.clone();
        let click_path: SharedString = SharedString::from(path.clone());
        row = row.on_click(move |_event, _window, cx| {
            set_active_submenu(&runtime_click, Some(click_path.clone()), cx);
        });
    }

    if has_children {
        let open_submenu = is_submenu_open(ctx.active_submenu.as_ref(), &path);
        let submenu_id = ElementId::named_usize(
            SharedString::from(format!("dropdown-submenu-{}", ctx.runtime.instance_id)),
            hash_str(&path),
        );
        let content_ctx = ctx.clone();
        let content_prefix = path.clone();
        let trigger_id = SharedString::from(format!(
            "dropdown-submenu-trigger-{}-{}",
            ctx.runtime.instance_id,
            path.replace('/', "-")
        ));
        // 阻止触发项点击冒泡到嵌套 Popover 的根节点（其内部会自行 toggle）；
        // 子菜单展开完全由 active_submenu 受控。
        let trigger = div()
            .id(trigger_id)
            .on_mouse_down(MouseButton::Left, |_event, _window, cx| {
                cx.stop_propagation();
            })
            .child(row)
            .into_any_element();
        return Popover::new(submenu_id)
            .anchor(GpuiAnchor::LeftCenter)
            .offset(px(4.))
            .open(open_submenu)
            .overlay_closable(false)
            .trigger_with(move |_is_open, _, _| trigger)
            .content(move |_state, _window, _cx| {
                build_menu_panel(children, &content_prefix, &content_ctx, None, None)
            })
            .into_any_element();
    }

    row.into_any_element()
}

fn render_menu_items(
    items: Vec<DropdownMenuItem>,
    prefix: &str,
    ctx: &DropdownRenderContext,
) -> Vec<AnyElement> {
    let mut rendered = Vec::new();
    for (index, item) in items.into_iter().enumerate() {
        let path = if prefix.is_empty() {
            index.to_string()
        } else {
            format!("{prefix}/{index}")
        };
        rendered.push(render_menu_row(item, path, ctx));
    }
    rendered
}

fn build_menu_panel(
    items: Vec<DropdownMenuItem>,
    prefix: &str,
    ctx: &DropdownRenderContext,
    arrow: Option<ArrowSpec>,
    side_adjust: Option<SideAdjustSpec>,
) -> AnyElement {
    let t = &ctx.token;
    let panel_bg = t.map.color_bg_elevated.to_hsla();
    let panel_border = t.map.color_border_secondary.to_hsla();
    let panel_radius = t.map.border_radius_lg as f32;
    let shadows = t.alias.box_shadow_secondary.to_gpui_shadows();
    let panel_id = SharedString::from(format!(
        "dropdown-panel-{}-{}",
        ctx.runtime.instance_id,
        prefix.replace('/', "-")
    ));

    let rows = render_menu_items(items, prefix, ctx);
    let mut panel = div()
        .flex()
        .flex_col()
        .min_w(px(MENU_MIN_WIDTH))
        .py(px(ctx.component_token.padding_block as f32))
        .rounded(px(panel_radius))
        .bg(panel_bg)
        .border_1()
        .border_color(panel_border)
        .text_size(px(t.map.font_size as f32))
        .line_height(relative(t.map.line_height as f32))
        .text_color(t.map.color_text.to_hsla());
    if !shadows.is_empty() {
        panel = panel.shadow(shadows);
    }
    panel = panel.children(rows);

    let mut wrapper = div()
        .id(panel_id)
        .relative()
        .flex()
        .flex_col()
        .child(panel);

    if let Some(arrow) = arrow {
        wrapper = wrapper.child(render_arrow(arrow, t));
    }

    if ctx.allow_hover_close {
        let runtime_hover = ctx.runtime.clone();
        wrapper = wrapper.on_hover(move |hovered, window, cx| {
            handle_panel_hover(&runtime_hover, *hovered, window, cx);
        });
    }

    let Some(adjust) = side_adjust else {
        return wrapper.into_any_element();
    };

    let runtime = ctx.runtime.clone();
    let measure = adjust.measure;
    let current_top = adjust.padding_top;
    let current_bottom = adjust.padding_bottom;
    let align = adjust.align;
    // 在 Positioner 完成首轮测量后（on_position 已写入 measure），于内容 prepaint 阶段
    // 计算并回写下一帧所需的上下内边距；仅当数值或就绪态变化时刷新窗口，避免循环重绘。
    let adjust_canvas = canvas(
        move |_bounds, _window, cx| {
            let Some((resolved, trigger)) = measure.get() else {
                return;
            };
            let menu_height =
                f32::from(resolved.size.height) - current_top - current_bottom;
            let trigger_height = f32::from(trigger.size.height);
            let (target_top, target_bottom) =
                side_alignment_padding(align, menu_height, trigger_height);
            let needs_refresh = {
                let global = cx.default_global::<DropdownGlobalState>();
                let state = global.instances.entry(runtime.instance_id).or_default();
                let padding_changed =
                    (state.side_padding_top - target_top).abs() > 0.5
                        || (state.side_padding_bottom - target_bottom).abs() > 0.5;
                if padding_changed {
                    state.side_padding_top = target_top;
                    state.side_padding_bottom = target_bottom;
                }
                let was_ready = state.side_padding_ready;
                if !was_ready {
                    state.side_padding_ready = true;
                }
                padding_changed || !was_ready
            };
            if needs_refresh {
                cx.refresh_windows();
            }
        },
        |_, _, _, _| {},
    );

    div()
        .flex()
        .flex_col()
        .pt(px(adjust.padding_top))
        .pb(px(adjust.padding_bottom))
        .opacity(if adjust.visible { 1. } else { 0. })
        .child(wrapper)
        .child(adjust_canvas.absolute().size_0())
        .into_any_element()
}

// ======================================================================
// ==                         Dropdown 组件                            ==
// ======================================================================

enum DropdownTriggerContent {
    None,
    Element(AnyElement),
    Builder(Box<dyn FnOnce(bool) -> AnyElement>),
}

/// antd Dropdown 下拉菜单。用法：
/// ```ignore
/// Dropdown::new()
///     .items([
///         DropdownMenuItem::new("1", "1st menu item"),
///         DropdownMenuItem::new("2", "2nd menu item"),
///     ])
///     .on_open_change(|event, _, _| println!("{} {}", event.open, event.source.as_str()))
///     .child(Button::new("Hover me"))
/// ```
#[derive(IntoElement)]
pub struct Dropdown {
    items: Vec<DropdownMenuItem>,
    triggers: Vec<DropdownTrigger>,
    placement: DropdownPlacement,
    arrow: bool,
    arrow_point_at_center: bool,
    open: Option<bool>,
    default_open: bool,
    disabled: bool,
    destroy_on_hidden: bool,
    on_open_change: Option<DropdownOpenChangeCallback>,
    trigger_content: DropdownTriggerContent,
    theme: Option<Arc<GlobalToken>>,
    component_token: Option<DropdownToken>,
    style: StyleRefinement,
    instance_key: Option<usize>,
    caller: &'static Location<'static>,
}

impl Default for Dropdown {
    fn default() -> Self {
        Self::new()
    }
}

impl Dropdown {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            triggers: vec![DropdownTrigger::Hover],
            placement: DropdownPlacement::BottomLeft,
            arrow: false,
            arrow_point_at_center: false,
            open: None,
            default_open: false,
            disabled: false,
            destroy_on_hidden: false,
            on_open_change: None,
            trigger_content: DropdownTriggerContent::None,
            theme: None,
            component_token: None,
            style: StyleRefinement::default(),
            instance_key: None,
            caller: Location::caller(),
        }
    }

    /// 使用菜单项列表创建 Dropdown。
    #[track_caller]
    pub fn with_items(items: impl IntoIterator<Item = DropdownMenuItem>) -> Self {
        Self::new().items(items)
    }

    /// 追加单个菜单项。
    pub fn item(mut self, item: DropdownMenuItem) -> Self {
        self.items.push(item);
        self
    }

    /// 批量追加菜单项（对应 antd `menu.items`）。
    pub fn items(mut self, items: impl IntoIterator<Item = DropdownMenuItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// 追加菜单数据源（`DropdownMenu` / `Vec<DropdownMenuItem>` / 数组）。
    pub fn menu(mut self, menu: impl Into<DropdownMenu>) -> Self {
        self.items.extend(menu.into().items);
        self
    }

    /// 设置触发行为（单个值，对应 antd `trigger={['click']}` 等）。
    pub fn trigger(mut self, trigger: DropdownTrigger) -> Self {
        self.triggers = vec![trigger];
        self
    }

    /// 设置组合触发行为（对应 antd `trigger={['click', 'hover']}`）。
    pub fn triggers(mut self, triggers: impl IntoIterator<Item = DropdownTrigger>) -> Self {
        self.triggers = triggers.into_iter().collect();
        self
    }

    /// 点击触发（`trigger={['click']}`）。
    pub fn click(self) -> Self {
        self.trigger(DropdownTrigger::Click)
    }

    /// 悬浮触发（`trigger={['hover']}`，默认）。
    pub fn hover(self) -> Self {
        self.trigger(DropdownTrigger::Hover)
    }

    /// 右键菜单触发（`trigger={['contextMenu']}`）。
    pub fn context_menu(self) -> Self {
        self.trigger(DropdownTrigger::ContextMenu)
    }

    /// 菜单弹出位置（默认 `BottomLeft`）。
    pub fn placement(mut self, placement: DropdownPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// 是否显示箭头（对应 antd `arrow`）。
    pub fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = arrow;
        self
    }

    /// 箭头是否指向触发元素中心（对应 antd `arrow={{ pointAtCenter: true }}`）。
    pub fn arrow_point_at_center(mut self, point_at_center: bool) -> Self {
        self.arrow_point_at_center = point_at_center;
        self
    }

    /// 受控打开状态（对应 antd `open`）。
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// 非受控初始打开状态（对应 antd `defaultOpen`）。
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// 打开 / 关闭状态变化回调（对应 antd `onOpenChange(open, info)`）。
    pub fn on_open_change(
        mut self,
        callback: impl Fn(&DropdownOpenChangeEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(callback));
        self
    }

    /// 禁用下拉菜单（对应 antd `disabled`）。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 隐藏时销毁弹出内容（对应 antd `destroyOnHidden`；本实现关闭即不渲染内容）。
    pub fn destroy_on_hidden(mut self, destroy: bool) -> Self {
        self.destroy_on_hidden = destroy;
        self
    }

    /// 设置触发元素（对应 Dropdown 的 children）。
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.trigger_content = DropdownTriggerContent::Element(child.into_any_element());
        self
    }

    /// 设置触发元素（`child` 别名）。
    pub fn trigger_element(self, child: impl IntoElement) -> Self {
        self.child(child)
    }

    /// 使用可读取打开状态的工厂构造触发元素。
    pub fn trigger_with<E, F>(mut self, builder: F) -> Self
    where
        E: IntoElement + 'static,
        F: FnOnce(bool) -> E + 'static,
    {
        self.trigger_content =
            DropdownTriggerContent::Builder(Box::new(move |open| builder(open).into_any_element()));
        self
    }

    /// 指定全局主题 token。
    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }

    /// 直接覆盖组件级 Token。
    pub fn component_token(mut self, token: DropdownToken) -> Self {
        self.component_token = Some(token);
        self
    }

    /// 同一调用点创建多个 Dropdown 时用于区分状态 id。
    pub fn instance_key(mut self, key: impl Hash) -> Self {
        let mut hasher = std::hash::DefaultHasher::new();
        key.hash(&mut hasher);
        self.instance_key = Some(hasher.finish() as usize);
        self
    }
}

impl Styled for Dropdown {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Dropdown {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Dropdown {
            items,
            triggers,
            placement,
            arrow,
            arrow_point_at_center,
            open,
            default_open,
            disabled,
            destroy_on_hidden: _,
            on_open_change,
            trigger_content,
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
        let component_token = component_token.unwrap_or_else(|| token.dropdown_token(&config));
        let instance_id = dropdown_instance_id(caller, instance_key);

        let effective_open = {
            let global = cx.default_global::<DropdownGlobalState>();
            let state = global.instances.entry(instance_id).or_default();
            if !state.initialized {
                state.initialized = true;
                state.open = default_open;
            }
            if let Some(forced) = open {
                if !forced && state.open {
                    state.reset_popup_transients();
                }
                state.open = forced;
            }
            if disabled {
                if state.open {
                    state.reset_popup_transients();
                }
                state.open = false;
            }
            state.open
        };

        let active_submenu = {
            let global = cx.default_global::<DropdownGlobalState>();
            global
                .instances
                .get(&instance_id)
                .and_then(|state| state.active_submenu.clone())
        };

        let hover_enabled = !disabled && triggers.contains(&DropdownTrigger::Hover);
        let click_enabled = !disabled && triggers.contains(&DropdownTrigger::Click);
        let context_enabled = !disabled && triggers.contains(&DropdownTrigger::ContextMenu);

        let side_align = side_vertical_align(placement);
        let (side_padding_top, side_padding_bottom, side_padding_ready) =
            if side_align.is_some() {
                let global = cx.default_global::<DropdownGlobalState>();
                let state = global.instances.entry(instance_id).or_default();
                (
                    state.side_padding_top,
                    state.side_padding_bottom,
                    state.side_padding_ready,
                )
            } else {
                (0., 0., true)
            };

        let runtime = DropdownRuntime::new(instance_id, on_open_change);
        let ctx = DropdownRenderContext {
            token: token.clone(),
            component_token,
            runtime: runtime.clone(),
            allow_hover_close: hover_enabled,
            active_submenu,
        };

        let arrow_spec = arrow.then(|| ArrowSpec {
            side: placement.arrow_side(),
            align: if arrow_point_at_center {
                ArrowAlign::Center
            } else {
                placement.arrow_align()
            },
        });

        let popover_id = ElementId::named_usize(
            SharedString::from(format!("dropdown-{}", instance_id)),
            instance_id,
        );
        let render_ctx = ctx.clone();
        let placement_measure: PlacementMeasure = Rc::new(Cell::new(None));
        let position_measure = placement_measure.clone();
        let content_measure = placement_measure;
        let trigger_runtime_press = runtime.clone();
        let trigger_runtime_click = runtime.clone();
        let trigger_runtime_right = runtime.clone();
        let trigger_runtime_hover = runtime.clone();
        let popover_runtime = runtime.clone();
        let trigger_id = SharedString::from(format!("dropdown-trigger-{}", instance_id));

        Popover::new(popover_id)
            .anchor(placement.gpui_anchor())
            .offset(px(4.))
            .open(effective_open)
            .on_position(move |resolved, trigger_bounds| {
                position_measure.set(Some((resolved.bounds, trigger_bounds)));
            })
            .refine_style(&style)
            .on_open_change(move |open, window, cx| {
                let source = {
                    let global = cx.default_global::<DropdownGlobalState>();
                    let state = global.instances.entry(popover_runtime.instance_id).or_default();
                    let pressed_trigger = state.trigger_pressed;
                    state.trigger_pressed = false;
                    if pressed_trigger || *open {
                        DropdownOpenSource::Trigger
                    } else {
                        DropdownOpenSource::Menu
                    }
                };
                set_open(&popover_runtime, *open, source, window, cx);
            })
            .trigger_with(move |is_open, _window, _cx| {
                let content: AnyElement = match trigger_content {
                    DropdownTriggerContent::Element(element) => element,
                    DropdownTriggerContent::Builder(builder) => builder(is_open),
                    DropdownTriggerContent::None => div().into_any_element(),
                };

                let mut wrapper = div()
                    .id(trigger_id)
                    .flex()
                    .items_center()
                    .when(disabled, |el| el.cursor_not_allowed())
                    .when(!disabled, |el| el.cursor_pointer())
                    .capture_any_mouse_down(move |_event, _window, cx| {
                        if !disabled {
                            let global = cx.default_global::<DropdownGlobalState>();
                            global
                                .instances
                                .entry(trigger_runtime_press.instance_id)
                                .or_default()
                                .trigger_pressed = true;
                        }
                    })
                    .on_mouse_down(MouseButton::Left, move |_event, window, cx| {
                        cx.stop_propagation();
                        {
                            let global = cx.default_global::<DropdownGlobalState>();
                            global
                                .instances
                                .entry(trigger_runtime_click.instance_id)
                                .or_default()
                                .trigger_pressed = false;
                        }
                        if click_enabled {
                            set_open(
                                &trigger_runtime_click,
                                !effective_open,
                                DropdownOpenSource::Trigger,
                                window,
                                cx,
                            );
                        }
                    })
                    .on_mouse_down(MouseButton::Right, move |_event, window, cx| {
                        cx.stop_propagation();
                        {
                            let global = cx.default_global::<DropdownGlobalState>();
                            global
                                .instances
                                .entry(trigger_runtime_right.instance_id)
                                .or_default()
                                .trigger_pressed = false;
                        }
                        if context_enabled {
                            set_open(
                                &trigger_runtime_right,
                                true,
                                DropdownOpenSource::Trigger,
                                window,
                                cx,
                            );
                        }
                    });
                if hover_enabled {
                    wrapper = wrapper.on_hover(move |hovered, window, cx| {
                        handle_trigger_hover(&trigger_runtime_hover, *hovered, window, cx);
                    });
                }
                wrapper.child(content).into_any_element()
            })
            .content(move |_state: &mut PopoverState, _window, _cx| {
                let side_adjust = side_align.map(|align| SideAdjustSpec {
                    align,
                    padding_top: side_padding_top,
                    padding_bottom: side_padding_bottom,
                    visible: side_padding_ready,
                    measure: content_measure,
                });
                build_menu_panel(items, "", &render_ctx, arrow_spec, side_adjust)
            })
    }
}

// ======================================================================
// ==                      DropdownButton 组件                         ==
// ======================================================================

use crate::components::{Button, ButtonColor, ButtonSize, ButtonVariant};

/// antd `Dropdown.Button`：末端带下拉箭头的按钮，点击/悬浮展开菜单（复用 [`Button`]）。
#[derive(IntoElement)]
pub struct DropdownButton {
    button: Button,
    dropdown: Dropdown,
    disabled: bool,
    loading: bool,
}

impl DropdownButton {
    #[track_caller]
    pub fn new(label: impl Into<SharedString>) -> Self {
        let caller = Location::caller();
        let mut dropdown = Dropdown::new();
        dropdown.caller = caller;
        Self {
            button: Button::new(label).icon(DownOutlined).icon_end(),
            dropdown,
            disabled: false,
            loading: false,
        }
    }

    /// 设置菜单数据源（`DropdownMenu` / `Vec<DropdownMenuItem>` / 数组）。
    pub fn menu(mut self, menu: impl Into<DropdownMenu>) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.menu(menu);
        self
    }

    /// 追加单个菜单项。
    pub fn item(mut self, item: DropdownMenuItem) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.item(item);
        self
    }

    /// 批量追加菜单项。
    pub fn items(mut self, items: impl IntoIterator<Item = DropdownMenuItem>) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.items(items);
        self
    }

    /// 设置触发行为。
    pub fn trigger(mut self, trigger: DropdownTrigger) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.trigger(trigger);
        self
    }

    pub fn triggers(mut self, triggers: impl IntoIterator<Item = DropdownTrigger>) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.triggers(triggers);
        self
    }

    pub fn click(mut self) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.click();
        self
    }

    pub fn hover(mut self) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.hover();
        self
    }

    pub fn context_menu(mut self) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.context_menu();
        self
    }

    pub fn placement(mut self, placement: DropdownPlacement) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.placement(placement);
        self
    }

    pub fn arrow(mut self, arrow: bool) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.arrow(arrow);
        self
    }

    pub fn arrow_point_at_center(mut self, point_at_center: bool) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.arrow_point_at_center(point_at_center);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.open(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.default_open(open);
        self
    }

    pub fn on_open_change(
        mut self,
        callback: impl Fn(&DropdownOpenChangeEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.on_open_change(callback);
        self
    }

    pub fn destroy_on_hidden(mut self, destroy: bool) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.destroy_on_hidden(destroy);
        self
    }

    pub fn instance_key(mut self, key: impl Hash) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.instance_key(key);
        self
    }

    pub fn component_token(mut self, token: DropdownToken) -> Self {
        let dropdown = self.dropdown;
        self.dropdown = dropdown.component_token(token);
        self
    }

    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        let button = self.button;
        let dropdown = self.dropdown;
        self.button = button.theme(theme.clone());
        self.dropdown = dropdown.theme(theme);
        self
    }

    /// 禁用（同时禁用按钮与下拉菜单）。
    pub fn set_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        let button = self.button;
        let dropdown = self.dropdown;
        self.button = button.set_disabled(disabled);
        self.dropdown = dropdown.disabled(disabled || self.loading);
        self
    }

    /// 禁用便捷写法。
    pub fn disabled(self) -> Self {
        self.set_disabled(true)
    }

    /// 加载态（同时禁用下拉避免加载中展开）。
    pub fn set_loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        let button = self.button;
        let dropdown = self.dropdown;
        self.button = button.set_loading(loading);
        self.dropdown = dropdown.disabled(self.disabled || loading);
        self
    }

    pub fn loading(self) -> Self {
        self.set_loading(true)
    }

    pub fn danger(mut self) -> Self {
        let button = self.button;
        self.button = button.danger();
        self
    }

    pub fn primary(mut self) -> Self {
        let button = self.button;
        self.button = button.primary();
        self
    }

    pub fn color(mut self, color: ButtonColor) -> Self {
        let button = self.button;
        self.button = button.color(color);
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        let button = self.button;
        self.button = button.variant(variant);
        self
    }

    pub fn large(mut self) -> Self {
        let button = self.button;
        self.button = button.large();
        self
    }

    pub fn small(mut self) -> Self {
        let button = self.button;
        self.button = button.small();
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        let button = self.button;
        self.button = button.size(size);
        self
    }

    /// 左侧主按钮点击回调。
    pub fn on_click(
        mut self,
        callback: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let button = self.button;
        self.button = button.on_click(callback);
        self
    }
}

impl Styled for DropdownButton {
    fn style(&mut self) -> &mut StyleRefinement {
        self.dropdown.style()
    }
}

impl RenderOnce for DropdownButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            button, dropdown, ..
        } = self;
        dropdown.child(button)
    }
}

// ======================================================================
// ==                            单元测试                              ==
// ======================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{ComponentTheme, DropdownTokenPatch, Rgba, ThemeConfig};

    #[test]
    fn placement_maps_to_gpui_anchors() {
        let cases = [
            (DropdownPlacement::BottomLeft, GpuiAnchor::TopLeft),
            (DropdownPlacement::Bottom, GpuiAnchor::TopCenter),
            (DropdownPlacement::BottomRight, GpuiAnchor::TopRight),
            (DropdownPlacement::TopLeft, GpuiAnchor::BottomLeft),
            (DropdownPlacement::Top, GpuiAnchor::BottomCenter),
            (DropdownPlacement::TopRight, GpuiAnchor::BottomRight),
            (DropdownPlacement::Right, GpuiAnchor::LeftCenter),
            (DropdownPlacement::RightTop, GpuiAnchor::LeftCenter),
            (DropdownPlacement::RightBottom, GpuiAnchor::LeftCenter),
            (DropdownPlacement::Left, GpuiAnchor::RightCenter),
            (DropdownPlacement::LeftTop, GpuiAnchor::RightCenter),
            (DropdownPlacement::LeftBottom, GpuiAnchor::RightCenter),
        ];
        for (placement, anchor) in cases {
            assert_eq!(placement.gpui_anchor(), anchor, "placement {placement}");
        }
        assert_eq!(DropdownPlacement::default(), DropdownPlacement::BottomLeft);
        assert_eq!(
            "bottomRight".parse::<DropdownPlacement>(),
            Ok(DropdownPlacement::BottomRight)
        );
        assert!("unknown".parse::<DropdownPlacement>().is_err());
        assert_eq!(DropdownPlacement::RightTop.to_string(), "rightTop");
    }

    #[test]
    fn placement_arrow_side_and_alignment() {
        let spec = ArrowSpec {
            side: DropdownPlacement::BottomLeft.arrow_side(),
            align: DropdownPlacement::BottomLeft.arrow_align(),
        };
        assert!(matches!(spec.side, ArrowSide::Top));
        assert!(matches!(spec.align, ArrowAlign::Start));

        assert!(matches!(
            DropdownPlacement::TopRight.arrow_side(),
            ArrowSide::Bottom
        ));
        assert!(matches!(
            DropdownPlacement::TopRight.arrow_align(),
            ArrowAlign::End
        ));
        assert!(matches!(
            DropdownPlacement::RightBottom.arrow_side(),
            ArrowSide::Left
        ));
        assert!(matches!(
            DropdownPlacement::LeftTop.arrow_align(),
            ArrowAlign::Start
        ));
        assert!(matches!(
            DropdownPlacement::Left.arrow_align(),
            ArrowAlign::Center
        ));
    }

    #[test]
    fn dropdown_defaults_and_builders() {
        let dropdown = Dropdown::new();
        assert_eq!(dropdown.triggers, vec![DropdownTrigger::Hover]);
        assert_eq!(dropdown.placement, DropdownPlacement::BottomLeft);
        assert!(!dropdown.arrow);
        assert!(!dropdown.default_open);
        assert!(!dropdown.disabled);
        assert!(!dropdown.destroy_on_hidden);
        assert!(dropdown.open.is_none());

        let dropdown = Dropdown::with_items([
            DropdownMenuItem::new("1", "1st"),
            DropdownMenuItem::new("2", "2nd"),
        ])
        .item(DropdownMenuItem::divider())
        .menu(DropdownMenu::new([DropdownMenuItem::group("Group")]))
        .click()
        .placement(DropdownPlacement::TopRight)
        .arrow(true)
        .arrow_point_at_center(true)
        .open(true)
        .disabled(true)
        .destroy_on_hidden(true)
        .instance_key("dd-1")
        .child(div());
        assert_eq!(dropdown.items.len(), 4);
        assert_eq!(dropdown.triggers, vec![DropdownTrigger::Click]);
        assert_eq!(dropdown.placement, DropdownPlacement::TopRight);
        assert!(dropdown.arrow);
        assert!(dropdown.arrow_point_at_center);
        assert_eq!(dropdown.open, Some(true));
        assert!(dropdown.disabled);
        assert!(dropdown.destroy_on_hidden);
        assert!(dropdown.instance_key.is_some());

        let triggers = Dropdown::new()
            .triggers([DropdownTrigger::Click, DropdownTrigger::ContextMenu]);
        assert_eq!(
            triggers.triggers,
            vec![DropdownTrigger::Click, DropdownTrigger::ContextMenu]
        );
        assert_eq!(
            Dropdown::new().context_menu().triggers,
            vec![DropdownTrigger::ContextMenu]
        );
        assert_eq!(DropdownTrigger::default(), DropdownTrigger::Hover);
        assert_eq!(DropdownTrigger::ContextMenu.as_str(), "contextMenu");
        assert_eq!(DropdownRequired::source_str(DropdownOpenSource::Menu), "menu");
    }

    // 辅助：验证 OpenSource 字符串
    struct DropdownRequired;
    impl DropdownRequired {
        fn source_str(source: DropdownOpenSource) -> &'static str {
            source.as_str()
        }
    }

    #[test]
    fn menu_item_builders_and_menu_conversion() {
        let item = DropdownMenuItem::new("key", "Label")
            .icon(DownOutlined)
            .extra("extra")
            .danger(true)
            .disabled(true)
            .selected(true)
            .on_click(|_, _, _| {});
        assert_eq!(item.key.as_deref(), Some("key"));
        assert_eq!(
            item.label.as_ref().and_then(DropdownLabel::as_text),
            Some("Label")
        );
        assert_eq!(
            item.extra.as_ref().and_then(DropdownLabel::as_text),
            Some("extra")
        );
        assert!(item.icon.is_some());
        assert!(item.danger);
        assert!(item.disabled);
        assert!(item.selected);
        assert!(item.on_click.is_some());

        let divider = DropdownMenuItem::divider();
        assert_eq!(divider.item_type, DropdownMenuItemType::Divider);

        let group = DropdownMenuItem::group("Group title")
            .children([DropdownMenuItem::new("a", "A")]);
        assert_eq!(group.item_type, DropdownMenuItemType::Group);
        assert_eq!(group.children.len(), 1);

        let submenu = DropdownMenuItem::submenu(
            "sub",
            "Submenu",
            [DropdownMenuItem::new("x", "X")],
        );
        assert_eq!(submenu.item_type, DropdownMenuItemType::Item);
        assert_eq!(submenu.children.len(), 1);

        let element = DropdownMenuItem::element("el", div().child("custom"))
            .label_element(div().child("override"))
            .extra_element(div().child("extra"));
        assert!(matches!(element.label, Some(DropdownLabel::Element(_))));
        assert!(matches!(element.extra, Some(DropdownLabel::Element(_))));
        assert!(element.label.as_ref().unwrap().as_text().is_none());

        let menu: DropdownMenu = vec![DropdownMenuItem::new("1", "One")].into();
        assert_eq!(menu.items.len(), 1);
        let menu: DropdownMenu = [DropdownMenuItem::new("1", "One")].into();
        assert_eq!(menu.items.len(), 1);
        let menu = menu.item(DropdownMenuItem::new("2", "Two")).items([
            DropdownMenuItem::new("3", "Three"),
        ]);
        assert_eq!(menu.items.len(), 3);
    }

    #[test]
    fn dropdown_instance_id_is_stable_per_caller_and_key() {
        let a = Dropdown::new();
        let caller = a.caller;
        assert_eq!(
            dropdown_instance_id(caller, a.instance_key),
            dropdown_instance_id(caller, None)
        );
        let keyed = Dropdown::new().instance_key("other");
        assert_ne!(
            dropdown_instance_id(caller, a.instance_key),
            dropdown_instance_id(caller, keyed.instance_key)
        );
        let other_caller = Dropdown::with_items([DropdownMenuItem::new("1", "One")]).caller;
        assert_ne!(
            dropdown_instance_id(caller, None),
            dropdown_instance_id(other_caller, None)
        );
    }

    #[test]
    fn dropdown_button_builders_forward_config() {
        let button = DropdownButton::new("Actions")
            .items([
                DropdownMenuItem::new("1", "1st"),
                DropdownMenuItem::new("2", "2nd"),
            ])
            .click()
            .placement(DropdownPlacement::BottomRight)
            .arrow(true)
            .default_open(true)
            .danger()
            .large()
            .loading()
            .set_disabled(true)
            .instance_key("db");
        assert_eq!(button.dropdown.items.len(), 2);
        assert_eq!(button.dropdown.triggers, vec![DropdownTrigger::Click]);
        assert_eq!(button.dropdown.placement, DropdownPlacement::BottomRight);
        assert!(button.dropdown.arrow);
        assert!(button.dropdown.default_open);
        assert!(button.dropdown.disabled);
        assert!(button.dropdown.instance_key.is_some());
    }

    #[test]
    fn dropdown_token_defaults_patch_and_serde() {
        let config = ThemeConfig::default();
        let token = GlobalToken::resolve(&config);
        let dropdown = token.dropdown_token(&config);
        assert_eq!(dropdown.padding_block, 5.);
        assert_eq!(dropdown.z_index_popup, 1050.);

        let mut config = ThemeConfig::default();
        config.components.insert(
            "Dropdown".to_string(),
            ComponentTheme {
                dropdown: Some(DropdownTokenPatch {
                    padding_block: Some(12.),
                    z_index_popup: Some(1200.),
                }),
                ..Default::default()
            },
        );
        let token = GlobalToken::resolve(&config);
        let dropdown = token.dropdown_token(&config);
        assert_eq!(dropdown.padding_block, 12.);
        assert_eq!(dropdown.z_index_popup, 1200.);

        let json = serde_json::to_value(&dropdown).unwrap();
        assert_eq!(json["paddingBlock"], 12.0);
        assert_eq!(json["zIndexPopup"], 1200.0);
    }

    #[test]
    fn side_top_and_bottom_align_visible_menu_edges() {
        assert_eq!(side_vertical_align(DropdownPlacement::Left), None);
        assert_eq!(
            side_vertical_align(DropdownPlacement::RightTop),
            Some(SideVerticalAlign::Top)
        );
        assert_eq!(
            side_vertical_align(DropdownPlacement::LeftBottom),
            Some(SideVerticalAlign::Bottom)
        );

        for (align, menu_height, trigger_height) in [
            (SideVerticalAlign::Top, 100., 32.),
            (SideVerticalAlign::Top, 20., 32.),
            (SideVerticalAlign::Bottom, 100., 32.),
            (SideVerticalAlign::Bottom, 20., 32.),
        ] {
            let (pt, pb) = side_alignment_padding(align, menu_height, trigger_height);
            let container_height = menu_height + pt + pb;
            // 容器中心与触发元素中心重合，换算为相对触发元素中心的菜单上下边。
            let menu_top = -container_height / 2. + pt;
            let menu_bottom = menu_top + menu_height;
            match align {
                SideVerticalAlign::Top => {
                    assert!((menu_top + trigger_height / 2.).abs() < 0.01);
                }
                SideVerticalAlign::Bottom => {
                    assert!((menu_bottom - trigger_height / 2.).abs() < 0.01);
                }
            }
        }
    }

    #[test]
    fn submenu_open_paths_include_ancestors() {
        let path: SharedString = "2".into();
        assert!(is_submenu_open(Some(&path), "2"));
        let deep: SharedString = "2/1".into();
        assert!(is_submenu_open(Some(&deep), "2"));
        assert!(is_submenu_open(Some(&deep), "2/1"));
        assert!(!is_submenu_open(Some(&deep), "2/10"));
        assert!(!is_submenu_open(Some(&deep), "3"));
        assert!(!is_submenu_open(None, "2"));
    }

    #[test]
    fn shadow_conversion_matches_list() {
        let token = GlobalToken::resolve(&ThemeConfig::default());
        let shadows = token.alias.box_shadow_secondary.to_gpui_shadows();
        assert_eq!(shadows.len(), token.alias.box_shadow_secondary.0.len());
        let _ = Rgba::parse("#ffffff").unwrap();
    }
}
