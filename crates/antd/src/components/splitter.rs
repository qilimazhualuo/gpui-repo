//! antd 风格 Splitter 分隔面板组件。
//!
//! 对齐 antd `Splitter`：水平 / 垂直分隔、拖拽调整面板大小、折叠 / 展开、
//! lazy 预览、受控 / 非受控尺寸、min / max 约束、自定义拖拽图标与折叠图标。

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::panic::Location;
use std::rc::Rc;
use std::sync::Arc;

use antd_icons::{DownOutlined, LeftOutlined, RightOutlined, UpOutlined};
use gpui::base::StyledExt as _;
use gpui::{
    anchored, deferred, div, point, px, relative, AnchoredPositionMode, App, AnyElement, ClickEvent,
    Global, InteractiveElement, IntoElement, Length, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled,
    StyleRefinement, Window,
};

use crate::theme::{self, GlobalToken, SplitterToken};

// ======================================================================
// ==                          类型定义                                ==
// ======================================================================

/// 分隔面板方向（对齐 antd `orientation`，兼容旧版 `layout` / `vertical`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitterOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// 面板尺寸（对齐 antd `size` / `defaultSize` / `min` / `max`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SplitterSize {
    /// 像素值。
    Px(f64),
    /// 百分比（0.0 ~ 1.0 的 ratio）。
    Percent(f64),
}

impl SplitterSize {
    /// 是否为 0（折叠状态）。
    pub fn is_zero(self) -> bool {
        match self {
            SplitterSize::Px(v) => v.abs() < f64::EPSILON,
            SplitterSize::Percent(v) => v.abs() < f64::EPSILON,
        }
    }

    /// 转换为像素值（需要容器尺寸）。
    pub fn to_px(self, container_size: f64) -> f64 {
        match self {
            SplitterSize::Px(v) => v,
            SplitterSize::Percent(ratio) => ratio * container_size,
        }
    }

    /// 转换为百分比 ratio（需要容器尺寸）。
    pub fn to_ratio(self, container_size: f64) -> f64 {
        match self {
            SplitterSize::Px(v) => {
                if container_size > 0. {
                    v / container_size
                } else {
                    0.
                }
            }
            SplitterSize::Percent(ratio) => ratio,
        }
    }
}

impl From<f64> for SplitterSize {
    fn from(v: f64) -> Self {
        SplitterSize::Px(v)
    }
}

impl From<f32> for SplitterSize {
    fn from(v: f32) -> Self {
        SplitterSize::Px(v as f64)
    }
}

impl From<i32> for SplitterSize {
    fn from(v: i32) -> Self {
        SplitterSize::Px(v as f64)
    }
}

impl From<u16> for SplitterSize {
    fn from(v: u16) -> Self {
        SplitterSize::Px(v as f64)
    }
}

/// 折叠图标显示模式（对齐 antd `showCollapsibleIcon`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShowCollapsibleIconMode {
    #[default]
    Auto,
    True,
    False,
}

/// 面板折叠配置（对齐 antd `collapsible`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SplitterPanelCollapsible {
    /// start 方向可折叠。
    pub start: bool,
    /// end 方向可折叠。
    pub end: bool,
    /// 折叠图标显示模式。
    pub show_collapsible_icon: ShowCollapsibleIconMode,
}

impl From<bool> for SplitterPanelCollapsible {
    fn from(v: bool) -> Self {
        Self {
            start: v,
            end: v,
            show_collapsible_icon: ShowCollapsibleIconMode::Auto,
        }
    }
}

impl SplitterPanelCollapsible {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(mut self, v: bool) -> Self {
        self.start = v;
        self
    }

    pub fn end(mut self, v: bool) -> Self {
        self.end = v;
        self
    }

    pub fn show_collapsible_icon(mut self, mode: ShowCollapsibleIconMode) -> Self {
        self.show_collapsible_icon = mode;
        self
    }
}

/// 自定义图标槽位。
#[derive(Clone)]
pub enum SplitterIconSlot {
    /// 使用默认图标。
    Default,
    /// 自定义图标工厂。
    Custom(Rc<dyn Fn() -> AnyElement>),
    /// 隐藏图标（对应 JSX `null`）。
    Hidden,
}

/// 拖拽图标。
#[derive(Clone)]
pub enum SplitterDraggerIcon {
    /// 使用默认拖拽标识。
    Default,
    /// 自定义拖拽图标工厂。
    Custom(Rc<dyn Fn() -> AnyElement>),
    /// 隐藏拖拽图标（对应 JSX `null`）。
    Hidden,
}

/// Splitter 面板（对齐 antd `Splitter.Panel`）。
pub struct SplitterPanel {
    size: Option<SplitterSize>,
    default_size: Option<SplitterSize>,
    min: Option<SplitterSize>,
    max: Option<SplitterSize>,
    resizable: bool,
    collapsible: Option<SplitterPanelCollapsible>,
    destroy_on_hidden: bool,
    content: AnyElement,
}

impl SplitterPanel {
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            size: None,
            default_size: None,
            min: None,
            max: None,
            resizable: true,
            collapsible: None,
            destroy_on_hidden: false,
            content: content.into_any_element(),
        }
    }

    /// 受控尺寸。
    pub fn size(mut self, size: impl Into<SplitterSize>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// 非受控初始尺寸。
    pub fn default_size(mut self, size: impl Into<SplitterSize>) -> Self {
        self.default_size = Some(size.into());
        self
    }

    /// 最小尺寸。
    pub fn min(mut self, min: impl Into<SplitterSize>) -> Self {
        self.min = Some(min.into());
        self
    }

    /// 最大尺寸。
    pub fn max(mut self, max: impl Into<SplitterSize>) -> Self {
        self.max = Some(max.into());
        self
    }

    /// 是否可拖拽调整（默认 true）。
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// 折叠配置。
    pub fn collapsible(mut self, collapsible: impl Into<SplitterPanelCollapsible>) -> Self {
        self.collapsible = Some(collapsible.into());
        self
    }

    /// 隐藏时销毁子内容。
    pub fn destroy_on_hidden(mut self, v: bool) -> Self {
        self.destroy_on_hidden = v;
        self
    }
}

// ======================================================================
// ==                        尺寸算法                                  ==
// ======================================================================

/// 解析百分比字符串（如 `"40%"`）。
#[allow(dead_code)]
fn get_ptg(s: &str) -> Option<f64> {
    s.strip_suffix('%')
        .and_then(|v| v.parse::<f64>().ok())
        .map(|v| v / 100.)
}

/// 解析尺寸字符串：`"40%"` → Percent，数字 → Px。
#[allow(dead_code)]
fn parse_size(s: &str) -> Option<SplitterSize> {
    if let Some(ratio) = get_ptg(s) {
        Some(SplitterSize::Percent(ratio))
    } else if let Ok(v) = s.parse::<f64>() {
        Some(SplitterSize::Px(v))
    } else {
        None
    }
}

/// 将像素 / 百分比尺寸转换为百分比 ratio。
fn size_to_ptg(size: SplitterSize, container: f64) -> f64 {
    match size {
        SplitterSize::Px(v) => {
            if container > 0. {
                v / container
            } else {
                0.
            }
        }
        SplitterSize::Percent(r) => r,
    }
}

/// 对齐 antd `getLimitSize`：字符串 / 百分比换算为 px，未定义时取默认值。
fn get_limit_size(size: Option<SplitterSize>, container: f64, default_limit: f64) -> f64 {
    match size {
        Some(SplitterSize::Px(v)) => v,
        Some(SplitterSize::Percent(r)) => r * container,
        None => default_limit,
    }
}

/// antd `fitPtgSizes`：将百分比尺寸 clamp 到 min/max 并归一化到总和为 1。
fn fit_ptg_sizes(sizes: &[f64], min_sizes: &[Option<f64>], max_sizes: &[Option<f64>]) -> Vec<f64> {
    let n = sizes.len();
    let merged_min: Vec<f64> = (0..n)
        .map(|i| {
            if sizes[i] == 0. {
                0.
            } else {
                min_sizes[i].unwrap_or(0.)
            }
        })
        .collect();
    let merged_max: Vec<f64> = (0..n)
        .map(|i| {
            if sizes[i] == 0. {
                0.
            } else {
                max_sizes[i].unwrap_or(1.)
            }
        })
        .collect();

    let invalid_limits = (0..n).any(|i| merged_min[i] > merged_max[i]);
    let total_min: f64 = merged_min.iter().sum();
    let total_max: f64 = merged_max.iter().sum();

    if invalid_limits || total_min > 1. || total_max < 1. {
        return sizes.to_vec();
    }

    let result: Vec<f64> = (0..n)
        .map(|i| sizes[i].clamp(merged_min[i], merged_max[i]))
        .collect();
    let total: f64 = result.iter().sum();

    if (total - 1.).abs() < 1e-12 {
        return result;
    }

    let grow = total < 1.;
    let spaces: Vec<f64> = (0..n)
        .map(|i| {
            if grow {
                merged_max[i] - result[i]
            } else {
                result[i] - merged_min[i]
            }
        })
        .collect();
    let total_space: f64 = spaces.iter().sum();
    let rest = 1. - total;

    if total_space.abs() < 1e-12 {
        return result;
    }

    (0..n)
        .map(|i| result[i] + rest * (spaces[i] / total_space))
        .collect()
}

/// antd `autoPtgSizes`：自动填充未定义的百分比尺寸。
fn auto_ptg_sizes(
    ptg_sizes: &[Option<f64>],
    min_ptg_sizes: &[Option<f64>],
    max_ptg_sizes: &[Option<f64>],
) -> Vec<f64> {
    let n = ptg_sizes.len();
    let mut current_total_ptg = 0.;
    let mut undefined_indexes = Vec::new();

    for (i, &size) in ptg_sizes.iter().enumerate() {
        match size {
            None => undefined_indexes.push(i),
            Some(v) => current_total_ptg += v,
        }
    }

    let rest_ptg = 1. - current_total_ptg;
    let undefined_count = undefined_indexes.len();

    if n > 0 && undefined_count == 0 && (current_total_ptg - 1.).abs() > 1e-12 {
        if current_total_ptg.abs() < 1e-12 {
            let avg = 1. / n as f64;
            return vec![avg; n];
        }
        let scale = 1. / current_total_ptg;
        let scaled: Vec<f64> = ptg_sizes.iter().map(|s| s.unwrap_or(0.) * scale).collect();
        return fit_ptg_sizes(&scaled, min_ptg_sizes, max_ptg_sizes);
    }

    if rest_ptg < 0. {
        let scale = 1. / current_total_ptg;
        return ptg_sizes
            .iter()
            .map(|s| match s {
                Some(v) => v * scale,
                None => 0.,
            })
            .collect();
    }

    let mut sum_min = 0.0f64;
    let mut sum_max = 0.0f64;
    let mut limit_min = 0.0f64;
    let mut limit_max = 1.0f64;
    for &idx in &undefined_indexes {
        let min = min_ptg_sizes[idx].unwrap_or(0.);
        let max = max_ptg_sizes[idx].unwrap_or(1.);
        sum_min += min;
        sum_max += max;
        limit_min = limit_min.max(min);
        limit_max = limit_max.min(max);
    }

    if sum_min > 1. && sum_max < 1. {
        let avg = 1. / undefined_count as f64;
        return ptg_sizes.iter().map(|s| s.unwrap_or(avg)).collect();
    }

    let rest_avg = rest_ptg / undefined_count as f64;
    if limit_min <= rest_avg && rest_avg <= limit_max {
        return ptg_sizes.iter().map(|s| s.unwrap_or(rest_avg)).collect();
    }

    let mut result: Vec<f64> = ptg_sizes.iter().map(|s| s.unwrap_or(0.)).collect();
    let mut remain = rest_ptg - sum_min;
    for &idx in &undefined_indexes {
        let min = min_ptg_sizes[idx].unwrap_or(0.);
        let max = max_ptg_sizes[idx].unwrap_or(1.);
        result[idx] = min;
        let can_add = max - min;
        let add = can_add.min(remain);
        result[idx] += add;
        remain -= add;
    }

    result
}

// ======================================================================
// ==                      Resizable 判定                              ==
// ======================================================================

/// antd `getCollapsible`：将 `collapsible` prop 转换为内部结构。
fn get_collapsible(collapsible: Option<&SplitterPanelCollapsible>) -> SplitterPanelCollapsible {
    match collapsible {
        Some(c) => *c,
        None => SplitterPanelCollapsible::default(),
    }
}

/// antd `getShowCollapsibleIcon`。
fn get_show_collapsible_icon(
    prev_collapsible: bool,
    prev_show: ShowCollapsibleIconMode,
    next_collapsible: bool,
    next_show: ShowCollapsibleIconMode,
) -> ShowCollapsibleIconMode {
    use ShowCollapsibleIconMode::*;
    if prev_collapsible && next_collapsible {
        if prev_show == True || next_show == True {
            return True;
        }
        if prev_show == Auto || next_show == Auto {
            return Auto;
        }
        return False;
    }
    if prev_collapsible {
        return prev_show;
    }
    if next_collapsible {
        return next_show;
    }
    False
}

/// 单个 split bar 的 resizable 信息。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResizableInfo {
    pub resizable: bool,
    pub start_collapsible: bool,
    pub end_collapsible: bool,
    pub show_start_collapsible_icon: ShowCollapsibleIconMode,
    pub show_end_collapsible_icon: ShowCollapsibleIconMode,
}

/// antd `useResizable`：计算每个 split bar 的 resizable / collapsible 信息。
fn compute_resizable_infos(
    items: &[SplitterPanel],
    px_sizes: &[f64],
    reverse: bool,
) -> Vec<ResizableInfo> {
    let mut infos = Vec::new();
    for i in 0..items.len().saturating_sub(1) {
        let prev_item = &items[i];
        let next_item = &items[i + 1];
        let prev_size = px_sizes.get(i).copied().unwrap_or(0.);
        let next_size = px_sizes.get(i + 1).copied().unwrap_or(0.);

        let prev_resizable = prev_item.resizable;
        let next_resizable = next_item.resizable;
        let prev_min = prev_item.min;
        let next_min = next_item.min;
        let prev_collapsible = get_collapsible(prev_item.collapsible.as_ref());
        let next_collapsible = get_collapsible(next_item.collapsible.as_ref());

        let merged_resizable = prev_resizable
            && next_resizable
            && (prev_size != 0. || prev_min.is_none())
            && (next_size != 0. || next_min.is_none());

        let prev_end_collapsible = prev_collapsible.end && prev_size > 0.;
        let next_start_expandable = next_collapsible.start && next_size == 0. && prev_size > 0.;
        let start_collapsible = prev_end_collapsible || next_start_expandable;

        let next_start_collapsible = next_collapsible.start && next_size > 0.;
        let prev_end_expandable = prev_collapsible.end && prev_size == 0. && next_size > 0.;
        let end_collapsible = next_start_collapsible || prev_end_expandable;

        let show_start_icon = get_show_collapsible_icon(
            prev_end_collapsible,
            prev_collapsible.show_collapsible_icon,
            next_start_expandable,
            next_collapsible.show_collapsible_icon,
        );
        let show_end_icon = get_show_collapsible_icon(
            next_start_collapsible,
            next_collapsible.show_collapsible_icon,
            prev_end_expandable,
            prev_collapsible.show_collapsible_icon,
        );

        infos.push(ResizableInfo {
            resizable: merged_resizable,
            start_collapsible: if reverse {
                end_collapsible
            } else {
                start_collapsible
            },
            end_collapsible: if reverse {
                start_collapsible
            } else {
                end_collapsible
            },
            show_start_collapsible_icon: if reverse {
                show_end_icon
            } else {
                show_start_icon
            },
            show_end_collapsible_icon: if reverse {
                show_start_icon
            } else {
                show_end_icon
            },
        });
    }
    infos
}

// ======================================================================
// ==                        状态存储                                  ==
// ======================================================================

/// 单个 Splitter 实例的运行时状态。
#[derive(Debug, Clone)]
struct SplitterState {
    /// 容器尺寸（px）。
    container_size: f64,
    /// 内部尺寸状态（百分比 / 像素 / 未定义）。
    inner_sizes: Vec<Option<SplitterSize>>,
    /// 当前拖拽的 bar index 和是否已确认。
    moving: Option<(usize, bool)>,
    /// 拖拽开始时的像素尺寸缓存。
    cache_sizes: Vec<f64>,
    /// 折叠缓存尺寸。
    cache_collapsed_sizes: Vec<Option<f64>>,
    /// 拖拽开始位置（窗口坐标）。
    drag_start_pos: Option<(f64, f64)>,
    /// lazy 预览偏移。
    lazy_offset: f64,
    /// 上一次渲染的像素尺寸。
    last_px_sizes: Vec<f64>,
}

impl Default for SplitterState {
    fn default() -> Self {
        Self {
            container_size: 0.,
            inner_sizes: Vec::new(),
            moving: None,
            cache_sizes: Vec::new(),
            cache_collapsed_sizes: Vec::new(),
            drag_start_pos: None,
            lazy_offset: 0.,
            last_px_sizes: Vec::new(),
        }
    }
}

/// 全局 Splitter 状态存储。
#[derive(Default)]
struct SplitterGlobalState {
    instances: HashMap<usize, SplitterState>,
}

impl Global for SplitterGlobalState {}

fn splitter_instance_id(caller: &'static Location<'static>, instance_key: Option<usize>) -> usize {
    let mut hasher = std::hash::DefaultHasher::new();
    caller.file().hash(&mut hasher);
    caller.line().hash(&mut hasher);
    caller.column().hash(&mut hasher);
    instance_key.hash(&mut hasher);
    hasher.finish() as usize
}

// ======================================================================
// ==                        回调类型                                  ==
// ======================================================================

type ResizeCallback = Rc<dyn Fn(&[f64], &mut Window, &mut App) + 'static>;
type CollapseCallback = Rc<dyn Fn(&[bool], &[f64], &mut Window, &mut App) + 'static>;
type DoubleClickCallback = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

// ======================================================================
// ==                      Splitter 组件                               ==
// ======================================================================

/// antd `Splitter` 分隔面板。
///
/// 用法：
/// ```ignore
/// Splitter::new()
///     .panel(SplitterPanel::new(content1).collapsible(true))
///     .panel(SplitterPanel::new(content2))
///     .panel(SplitterPanel::new(content3))
/// ```
#[derive(IntoElement)]
pub struct Splitter {
    orientation: SplitterOrientation,
    destroy_on_hidden: bool,
    dragger_icon: Option<SplitterDraggerIcon>,
    collapsible_icon_slots: Option<(Option<SplitterIconSlot>, Option<SplitterIconSlot>)>,
    collapsible_motion: bool,
    lazy: bool,
    panels: Vec<SplitterPanel>,
    on_resize_start: Option<ResizeCallback>,
    on_resize: Option<ResizeCallback>,
    on_resize_end: Option<ResizeCallback>,
    on_collapse: Option<CollapseCallback>,
    on_dragger_double_click: Option<DoubleClickCallback>,
    theme: Option<Arc<GlobalToken>>,
    component_token: Option<SplitterToken>,
    style: StyleRefinement,
    instance_key: Option<usize>,
    caller: &'static Location<'static>,
}

impl Splitter {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            orientation: SplitterOrientation::Horizontal,
            destroy_on_hidden: false,
            dragger_icon: None,
            collapsible_icon_slots: None,
            collapsible_motion: false,
            lazy: false,
            panels: Vec::new(),
            on_resize_start: None,
            on_resize: None,
            on_resize_end: None,
            on_collapse: None,
            on_dragger_double_click: None,
            theme: None,
            component_token: None,
            style: StyleRefinement::default(),
            instance_key: None,
            caller: Location::caller(),
        }
    }

    /// 垂直方向。
    pub fn vertical(mut self) -> Self {
        self.orientation = SplitterOrientation::Vertical;
        self
    }

    /// 水平方向。
    pub fn horizontal(mut self) -> Self {
        self.orientation = SplitterOrientation::Horizontal;
        self
    }

    /// 设置方向。
    pub fn orientation(mut self, orientation: SplitterOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// 添加面板。
    pub fn panel(mut self, panel: SplitterPanel) -> Self {
        self.panels.push(panel);
        self
    }

    /// 批量添加面板。
    pub fn panels(mut self, panels: impl IntoIterator<Item = SplitterPanel>) -> Self {
        self.panels.extend(panels);
        self
    }

    /// 隐藏时销毁子内容。
    pub fn destroy_on_hidden(mut self, v: bool) -> Self {
        self.destroy_on_hidden = v;
        self
    }

    /// 自定义拖拽图标。
    pub fn dragger_icon<E, F>(mut self, factory: F) -> Self
    where
        E: IntoElement,
        F: Fn() -> E + 'static,
    {
        self.dragger_icon = Some(SplitterDraggerIcon::Custom(Rc::new(move || {
            factory().into_any_element()
        })));
        self
    }

    /// 隐藏拖拽图标（对应 JSX `draggerIcon={null}`）。
    pub fn dragger_icon_hidden(mut self) -> Self {
        self.dragger_icon = Some(SplitterDraggerIcon::Hidden);
        self
    }

    /// 根级 `collapsible.icon` 配置。
    pub fn collapsible_icons(
        mut self,
        start: Option<SplitterIconSlot>,
        end: Option<SplitterIconSlot>,
    ) -> Self {
        self.collapsible_icon_slots = Some((start, end));
        self
    }

    /// 设置折叠动画开关。
    pub fn collapsible_motion(mut self, motion: bool) -> Self {
        self.collapsible_motion = motion;
        self
    }

    /// lazy 预览模式。
    pub fn lazy(mut self, lazy: bool) -> Self {
        self.lazy = lazy;
        self
    }

    /// 拖拽开始回调。
    pub fn on_resize_start(
        mut self,
        callback: impl Fn(&[f64], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_resize_start = Some(Rc::new(callback));
        self
    }

    /// 拖拽中回调。
    pub fn on_resize(mut self, callback: impl Fn(&[f64], &mut Window, &mut App) + 'static) -> Self {
        self.on_resize = Some(Rc::new(callback));
        self
    }

    /// 拖拽结束回调。
    pub fn on_resize_end(
        mut self,
        callback: impl Fn(&[f64], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_resize_end = Some(Rc::new(callback));
        self
    }

    /// 折叠 / 展开回调。
    pub fn on_collapse(
        mut self,
        callback: impl Fn(&[bool], &[f64], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_collapse = Some(Rc::new(callback));
        self
    }

    /// 拖拽条双击回调。
    pub fn on_dragger_double_click(
        mut self,
        callback: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dragger_double_click = Some(Rc::new(callback));
        self
    }

    /// 指定全局主题 token。
    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }

    /// 指定组件 token。
    pub fn component_token(mut self, token: SplitterToken) -> Self {
        self.component_token = Some(token);
        self
    }

    /// 可选实例标识。
    pub fn instance_key(mut self, key: impl Hash) -> Self {
        let mut hasher = std::hash::DefaultHasher::new();
        key.hash(&mut hasher);
        self.instance_key = Some(hasher.finish() as usize);
        self
    }
}

impl Default for Splitter {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Splitter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

// ======================================================================
// ==                      拖拽 / 折叠上下文                           ==
// ======================================================================

#[derive(Clone)]
struct DragContext {
    instance_id: usize,
    is_vertical: bool,
    lazy: bool,
    container_size: f64,
    min_sizes: Vec<Option<SplitterSize>>,
    max_sizes: Vec<Option<SplitterSize>>,
    resizable_infos: Vec<ResizableInfo>,
    ptg_sizes: Vec<f64>,
    on_resize: Option<ResizeCallback>,
    on_resize_end: Option<ResizeCallback>,
}

#[derive(Clone)]
struct DragStartContext {
    instance_id: usize,
    on_resize_start: Option<ResizeCallback>,
}

#[derive(Clone)]
struct CollapseContext {
    instance_id: usize,
    container_size: f64,
    min_sizes: Vec<Option<SplitterSize>>,
    max_sizes: Vec<Option<SplitterSize>>,
    on_resize: Option<ResizeCallback>,
    on_resize_end: Option<ResizeCallback>,
    on_collapse: Option<CollapseCallback>,
}

// ======================================================================
// ==                      RenderOnce 实现                             ==
// ======================================================================

impl RenderOnce for Splitter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Splitter {
            orientation,
            destroy_on_hidden,
            dragger_icon,
            collapsible_icon_slots,
            collapsible_motion: _,
            lazy,
            panels,
            on_resize_start,
            on_resize,
            on_resize_end,
            on_collapse,
            on_dragger_double_click,
            theme,
            component_token,
            style,
            instance_key,
            caller,
        } = self;

        let token = theme.unwrap_or_else(|| theme::current(cx));
        let component_token = component_token.unwrap_or_else(|| {
            let config = cx
                .try_global::<theme::AntTheme>()
                .map(|t| t.config.clone())
                .unwrap_or_default();
            token.splitter_token(&config)
        });

        let instance_id = splitter_instance_id(caller, instance_key);
        let is_vertical = orientation == SplitterOrientation::Vertical;
        let reverse = false;
        let n = panels.len();
        let split_bar_size = component_token.split_bar_size;
        let split_trigger_size = component_token.split_trigger_size;
        let split_bar_draggable_size = component_token.split_bar_draggable_size;

        // ===== 获取或初始化状态 =====
        let (container_size, state_inner_sizes) = {
            let state = cx
                .default_global::<SplitterGlobalState>()
                .instances
                .entry(instance_id)
                .or_insert_with(|| {
                    let mut s = SplitterState::default();
                    s.inner_sizes = panels.iter().map(|p| p.default_size).collect();
                    s.cache_collapsed_sizes = vec![None; n];
                    s
                });
            if state.cache_collapsed_sizes.len() < n {
                state.cache_collapsed_sizes.resize(n, None);
            }
            (state.container_size, state.inner_sizes.clone())
        };

        // ===== 计算当前尺寸 =====
        let prop_sizes: Vec<Option<SplitterSize>> = panels.iter().map(|p| p.size).collect();
        let mut sizes: Vec<Option<SplitterSize>> = if prop_sizes.iter().any(|s| s.is_some()) {
            prop_sizes
        } else {
            state_inner_sizes
        };
        sizes.resize(n, None);

        let min_ptg: Vec<Option<f64>> = panels
            .iter()
            .map(|p| p.min.map(|m| size_to_ptg(m, container_size)))
            .collect();
        let max_ptg: Vec<Option<f64>> = panels
            .iter()
            .map(|p| p.max.map(|m| size_to_ptg(m, container_size)))
            .collect();

        let ptg_list: Vec<Option<f64>> = sizes
            .iter()
            .map(|s| match s {
                Some(SplitterSize::Percent(r)) => Some(*r),
                Some(SplitterSize::Px(v)) => {
                    if container_size > 0. {
                        Some(*v / container_size)
                    } else {
                        None
                    }
                }
                None => None,
            })
            .collect();

        let ptg_sizes = auto_ptg_sizes(&ptg_list, &min_ptg, &max_ptg);
        let px_sizes: Vec<f64> = if container_size > 0. {
            ptg_sizes.iter().map(|&r| r * container_size).collect()
        } else {
            vec![0.; n]
        };

        let resizable_infos = compute_resizable_infos(&panels, &px_sizes, reverse);

        // 更新状态中缓存的当前像素尺寸（供拖拽 / 折叠使用），并读取渲染所需状态
        let (moving, lazy_offset_state) = {
            let st = cx.default_global::<SplitterGlobalState>();
            let st = st.instances.entry(instance_id).or_default();
            st.last_px_sizes = px_sizes.clone();
            (st.moving, st.lazy_offset)
        };

        let min_sizes: Vec<Option<SplitterSize>> = panels.iter().map(|p| p.min).collect();
        let max_sizes: Vec<Option<SplitterSize>> = panels.iter().map(|p| p.max).collect();

        let drag_ctx = DragContext {
            instance_id,
            is_vertical,
            lazy,
            container_size,
            min_sizes: min_sizes.clone(),
            max_sizes: max_sizes.clone(),
            resizable_infos: resizable_infos.clone(),
            ptg_sizes: ptg_sizes.clone(),
            on_resize: on_resize.clone(),
            on_resize_end: on_resize_end.clone(),
        };
        let drag_start_ctx = DragStartContext {
            instance_id,
            on_resize_start: on_resize_start.clone(),
        };
        let collapse_ctx = CollapseContext {
            instance_id,
            container_size,
            min_sizes,
            max_sizes,
            on_resize: on_resize.clone(),
            on_resize_end: on_resize_end.clone(),
            on_collapse: on_collapse.clone(),
        };

        // ===== 渲染面板和 split bar =====
        let mut children: Vec<AnyElement> = Vec::new();

        for (idx, panel) in panels.into_iter().enumerate() {
            let is_collapsed = if container_size > 0. {
                px_sizes[idx].abs() < 1e-6
            } else {
                sizes
                    .get(idx)
                    .copied()
                    .flatten()
                    .map(|s| s.is_zero())
                    .unwrap_or(false)
            };

            let destroy = destroy_on_hidden || panel.destroy_on_hidden;
            let content_el = if destroy && is_collapsed {
                div().into_any_element()
            } else {
                panel.content
            };

            let mut panel_div = div()
                .flex()
                .flex_col()
                .min_w(px(0.))
                .min_h(px(0.))
                .overflow_hidden();

            panel_div = if is_vertical {
                panel_div.w_full()
            } else {
                panel_div.h_full()
            };

            if container_size > 0. {
                panel_div = panel_div
                    .flex_basis(px(px_sizes[idx] as f32))
                    .flex_grow_0()
                    .flex_shrink_1();
            } else {
                panel_div = match sizes.get(idx).copied().flatten() {
                    Some(SplitterSize::Px(v)) => panel_div
                        .flex_basis(px(v as f32))
                        .flex_grow_0()
                        .flex_shrink_1(),
                    Some(SplitterSize::Percent(r)) => panel_div
                        .flex_basis(relative(r as f32))
                        .flex_grow_0()
                        .flex_shrink_1(),
                    None => panel_div
                        .flex_basis(Length::Auto)
                        .flex_grow_1()
                        .flex_shrink_0(),
                };
            }

            children.push(panel_div.child(content_el).into_any_element());

            // Split bar
            if idx + 1 < n {
                let info = resizable_infos[idx];
                let is_active = moving.map(|(i, _)| i) == Some(idx);
                let lazy_offset = if lazy { lazy_offset_state } else { 0. };
                let show_preview = lazy && is_active && lazy_offset.abs() > 0.01;

                let bar = build_split_bar(
                    idx,
                    is_vertical,
                    is_active,
                    info.resizable,
                    &component_token,
                    &token,
                    dragger_icon.clone(),
                    &collapsible_icon_slots,
                    &info,
                    &drag_ctx,
                    &drag_start_ctx,
                    &collapse_ctx,
                    &on_dragger_double_click,
                    instance_id,
                    lazy_offset,
                    show_preview,
                    lazy,
                    split_bar_size,
                    split_trigger_size,
                    split_bar_draggable_size,
                );
                children.push(bar);
            }
        }

        // ===== 拖拽遮罩（全窗口，捕获拖拽过程中的 move / up） =====
        if moving.is_some() {
            let viewport = window.viewport_size();
            let mut mask = div()
                .w(viewport.width)
                .h(viewport.height)
                .occlude();
            mask = if is_vertical {
                mask.cursor_row_resize()
            } else {
                mask.cursor_col_resize()
            };

            let move_ctx = drag_ctx.clone();
            mask = mask.on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                handle_drag_move(&move_ctx, event, window, cx);
            });

            let up_ctx = drag_ctx.clone();
            mask = mask.on_mouse_up(MouseButton::Left, move |_event: &MouseUpEvent, window, cx| {
                handle_drag_end(&up_ctx, window, cx);
            });

            children.push(
                deferred(
                    anchored()
                        .position_mode(AnchoredPositionMode::Window)
                        .position(point(px(0.), px(0.)))
                        .child(mask),
                )
                .with_priority(1)
                .into_any_element(),
            );
        }

        // ===== 根容器 =====
        let layout_child_count = if n > 0 { n * 2 - 1 } else { 0 };
        let mut root = div().flex().items_stretch().w_full().h_full().relative();

        root = if is_vertical {
            root.flex_col()
        } else {
            root.flex_row()
        };

        root = root.refine_style(&style);

        // 容器尺寸测量：on_children_prepainted 给出直接子元素 bounds，取并集即容器范围。
        root = root.on_children_prepainted({
            let instance_id = instance_id;
            let is_vertical = is_vertical;
            move |bounds, _window, cx| {
                if bounds.is_empty() || layout_child_count == 0 {
                    return;
                }
                let mut min_x = f32::MAX;
                let mut min_y = f32::MAX;
                let mut max_x = f32::MIN;
                let mut max_y = f32::MIN;
                for b in bounds.iter().take(layout_child_count) {
                    let x0 = f32::from(b.origin.x);
                    let y0 = f32::from(b.origin.y);
                    let x1 = f32::from(b.origin.x + b.size.width);
                    let y1 = f32::from(b.origin.y + b.size.height);
                    min_x = min_x.min(x0);
                    min_y = min_y.min(y0);
                    max_x = max_x.max(x1);
                    max_y = max_y.max(y1);
                }
                if max_x <= min_x || max_y <= min_y {
                    return;
                }
                let measured = if is_vertical {
                    (max_y - min_y) as f64
                } else {
                    (max_x - min_x) as f64
                };
                if !measured.is_finite() || measured <= 0. {
                    return;
                }
                let previous = cx
                    .try_global::<SplitterGlobalState>()
                    .and_then(|s| s.instances.get(&instance_id))
                    .map(|s| s.container_size);
                if previous
                    .map(|old| (old - measured).abs() > 0.5)
                    .unwrap_or(true)
                {
                    cx.default_global::<SplitterGlobalState>()
                        .instances
                        .entry(instance_id)
                        .or_default()
                        .container_size = measured;
                    cx.refresh_windows();
                }
            }
        });

        root.children(children)
    }
}

// ======================================================================
// ==                      Split Bar 构建                              ==
// ======================================================================

#[allow(clippy::too_many_arguments)]
fn build_split_bar(
    index: usize,
    is_vertical: bool,
    is_active: bool,
    resizable: bool,
    component_token: &SplitterToken,
    token: &GlobalToken,
    dragger_icon: Option<SplitterDraggerIcon>,
    collapsible_icon_slots: &Option<(Option<SplitterIconSlot>, Option<SplitterIconSlot>)>,
    info: &ResizableInfo,
    drag_ctx: &DragContext,
    drag_start_ctx: &DragStartContext,
    collapse_ctx: &CollapseContext,
    on_dragger_double_click: &Option<DoubleClickCallback>,
    instance_id: usize,
    lazy_offset: f64,
    show_preview: bool,
    lazy: bool,
    split_bar_size: f64,
    split_trigger_size: f64,
    split_bar_draggable_size: f64,
) -> AnyElement {
    let half_trigger = split_trigger_size / 2.;
    let mut bar = div().relative().flex_shrink_0();

    bar = if is_vertical {
        bar.w_full().h(px(0.))
    } else {
        bar.w(px(0.)).h_full()
    };

    // ===== lazy 预览 =====
    if lazy && show_preview {
        let preview = if is_vertical {
            div()
                .absolute()
                .top(px(lazy_offset as f32))
                .left(px(0.))
                .w_full()
                .h(px(split_bar_size as f32))
                .bg(token.map.color_primary.to_hsla())
                .opacity(0.2)
        } else {
            div()
                .absolute()
                .top(px(0.))
                .left(px(lazy_offset as f32))
                .w(px(split_bar_size as f32))
                .h_full()
                .bg(token.map.color_primary.to_hsla())
                .opacity(0.2)
        };
        bar = bar.child(preview);
    }

    // ===== Dragger =====
    let drag_group = SharedString::from(format!("splitter-drag-{}-{}", instance_id, index));

    let mut dragger = if is_vertical {
        div()
            .absolute()
            .top(px(-half_trigger as f32))
            .left(px(0.))
            .right(px(0.))
            .h(px(split_trigger_size as f32))
    } else {
        div()
            .absolute()
            .top(px(0.))
            .bottom(px(0.))
            .left(px(-half_trigger as f32))
            .w(px(split_trigger_size as f32))
    };

    dragger = if resizable {
        if is_vertical {
            dragger.cursor_row_resize()
        } else {
            dragger.cursor_col_resize()
        }
    } else {
        dragger.cursor_default()
    };
    dragger = dragger.group(drag_group.clone());

    // ::before — hover 背景层（尺寸 = splitBarSize）
    let before_bg = if resizable && is_active {
        token.alias.control_item_bg_active_hover
    } else {
        token.alias.control_item_bg_hover
    };
    let hover_bg = token.alias.control_item_bg_active;
    let mut before = if is_vertical {
        div()
            .absolute()
            .left(px(0.))
            .right(px(0.))
            .top(px(((split_trigger_size - split_bar_size) / 2.) as f32))
            .h(px(split_bar_size as f32))
            .bg(before_bg.to_hsla())
    } else {
        div()
            .absolute()
            .top(px(0.))
            .bottom(px(0.))
            .left(px(((split_trigger_size - split_bar_size) / 2.) as f32))
            .w(px(split_bar_size as f32))
            .bg(before_bg.to_hsla())
    };
    if resizable && !is_active {
        before = before.group_hover(drag_group.clone(), move |style| {
            style.bg(hover_bg.to_hsla())
        });
    }
    dragger = dragger.child(before);

    let has_customize_dragger = dragger_icon.is_some();

    // ::after — 拖拽标识（尺寸 = splitBarSize × splitBarDraggableSize）
    if resizable && !has_customize_dragger {
        let after_color = token.map.color_fill.to_hsla();
        dragger = dragger.child(if is_vertical {
            div()
                .absolute()
                .left(px(0.))
                .right(px(0.))
                .top(px(((split_trigger_size - split_bar_size) / 2.) as f32))
                .h(px(split_bar_size as f32))
                .flex()
                .justify_center()
                .child(
                    div()
                        .h_full()
                        .w(px(split_bar_draggable_size as f32))
                        .bg(after_color),
                )
        } else {
            div()
                .absolute()
                .top(px(0.))
                .bottom(px(0.))
                .left(px(((split_trigger_size - split_bar_size) / 2.) as f32))
                .w(px(split_bar_size as f32))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .w_full()
                        .h(px(split_bar_draggable_size as f32))
                        .bg(after_color),
                )
        });
    }

    // Dragger 图标
    if resizable {
        if let Some(icon_type) = &dragger_icon {
            match icon_type {
                SplitterDraggerIcon::Default => {}
                SplitterDraggerIcon::Custom(factory) => {
                    let icon_color = if is_active {
                        token.map.color_primary
                    } else {
                        token.map.color_fill
                    };
                    let hover_color = token.map.color_primary;
                    let icon_wrap = div()
                        .absolute()
                        .top(px(0.))
                        .bottom(px(0.))
                        .left(px(0.))
                        .right(px(0.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(icon_color.to_hsla())
                        .group_hover(drag_group.clone(), move |style| {
                            style.text_color(hover_color.to_hsla())
                        })
                        .child(factory());
                    dragger = dragger.child(icon_wrap);
                }
                SplitterDraggerIcon::Hidden => {}
            }
        }
    }

    // Dragger 交互
    let dragger_id = SharedString::from(format!("splitter-dragger-{}-{}", instance_id, index));
    let mut dragger = dragger.id(dragger_id);

    {
        let on_dbl = on_dragger_double_click.clone();
        let idx = index;
        dragger = dragger.on_click(move |event: &ClickEvent, window, cx| {
            if event.click_count() >= 2 {
                if let Some(cb) = &on_dbl {
                    cb(&idx, window, cx);
                }
            }
        });
    }

    if resizable {
        let start_ctx = drag_start_ctx.clone();
        let idx = index;
        dragger = dragger.on_mouse_down(
            MouseButton::Left,
            move |event: &MouseDownEvent, window, cx| {
                if event.click_count >= 2 {
                    return;
                }
                handle_drag_start(&start_ctx, idx, event, window, cx);
            },
        );

        let move_ctx = drag_ctx.clone();
        dragger = dragger.on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
            handle_drag_move(&move_ctx, event, window, cx);
        });

        let up_ctx = drag_ctx.clone();
        dragger = dragger.on_mouse_up(MouseButton::Left, move |_event, window, cx| {
            handle_drag_end(&up_ctx, window, cx);
        });
    }

    bar = bar.child(dragger);

    // ===== 折叠按钮 =====
    if info.start_collapsible {
        if let Some(collapse_bar) = build_collapse_bar(
            index,
            true,
            is_vertical,
            component_token,
            token,
            collapsible_icon_slots,
            info.show_start_collapsible_icon,
            collapse_ctx,
            instance_id,
            drag_group.clone(),
        ) {
            bar = bar.child(collapse_bar);
        }
    }

    if info.end_collapsible {
        if let Some(collapse_bar) = build_collapse_bar(
            index,
            false,
            is_vertical,
            component_token,
            token,
            collapsible_icon_slots,
            info.show_end_collapsible_icon,
            collapse_ctx,
            instance_id,
            drag_group.clone(),
        ) {
            bar = bar.child(collapse_bar);
        }
    }

    bar.into_any_element()
}

// ======================================================================
// ==                      折叠按钮构建                                ==
// ======================================================================

#[allow(clippy::too_many_arguments)]
fn build_collapse_bar(
    index: usize,
    is_start: bool,
    is_vertical: bool,
    component_token: &SplitterToken,
    token: &GlobalToken,
    collapsible_icon_slots: &Option<(Option<SplitterIconSlot>, Option<SplitterIconSlot>)>,
    show_mode: ShowCollapsibleIconMode,
    collapse_ctx: &CollapseContext,
    instance_id: usize,
    drag_group: SharedString,
) -> Option<AnyElement> {
    use ShowCollapsibleIconMode::*;

    if show_mode == False {
        return None;
    }

    // 确定图标与 customize 标记
    let (icon_slot, is_customize) = match collapsible_icon_slots {
        Some((start_slot, end_slot)) => {
            let slot = if is_start { start_slot } else { end_slot };
            match slot {
                Some(s) => (
                    s.clone(),
                    matches!(s, SplitterIconSlot::Custom(_) | SplitterIconSlot::Hidden),
                ),
                None => (SplitterIconSlot::Default, false),
            }
        }
        None => (SplitterIconSlot::Default, false),
    };

    let icon_el: AnyElement = match &icon_slot {
        SplitterIconSlot::Default => {
            if is_vertical {
                if is_start {
                    UpOutlined.into_any_element()
                } else {
                    DownOutlined.into_any_element()
                }
            } else if is_start {
                LeftOutlined.into_any_element()
            } else {
                RightOutlined.into_any_element()
            }
        }
        SplitterIconSlot::Custom(factory) => factory(),
        SplitterIconSlot::Hidden => div().into_any_element(),
    };

    let font_size_sm = token.map.font_size_sm as f32;
    let control_height_sm = token.map.control_height_sm as f32;
    let active_bg = token.alias.control_item_bg_active;
    let active_hover_bg = token.alias.control_item_bg_active_hover;
    let hover_bg = token.alias.control_item_bg_hover;

    let mut btn = div()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded(px(token.map.border_radius_xs as f32))
        .text_size(px(token.map.font_size_sm as f32))
        .text_color(token.map.color_text.to_hsla());

    if is_customize {
        btn = btn.bg(gpui::transparent_black());
    } else {
        btn = btn.bg(hover_bg.to_hsla());
    }

    btn = if is_vertical {
        btn.w(px(control_height_sm)).h(px(font_size_sm))
    } else {
        btn.w(px(font_size_sm)).h(px(control_height_sm))
    };

    // 可见性：auto 默认隐藏，hover 时显示；always-visible 始终显示。
    let collapse_id = SharedString::from(format!(
        "splitter-collapse-{}-{}-{}",
        instance_id, index, is_start
    ));
    let mut btn = btn.id(collapse_id);

    if show_mode == Auto {
        btn = btn.opacity(0.);
        if is_customize {
            btn = btn
                .hover(move |style| style.opacity(1.))
                .group_hover(drag_group.clone(), move |style| style.opacity(1.));
        } else {
            btn = btn
                .hover(move |style| style.opacity(1.).bg(active_bg.to_hsla()))
                .active(move |style| style.opacity(1.).bg(active_hover_bg.to_hsla()))
                .group_hover(drag_group.clone(), move |style| style.opacity(1.));
        }
    } else if !is_customize {
        btn = btn
            .hover(move |style| style.bg(active_bg.to_hsla()))
            .active(move |style| style.bg(active_hover_bg.to_hsla()));
    }

    let icon_container = div().flex().items_center().child(icon_el);
    let ctx = collapse_ctx.clone();
    let idx = index;
    let start = is_start;
    let btn = btn.child(icon_container).on_click(move |_event, window, cx| {
        handle_collapse(&ctx, idx, start, window, cx);
    });

    let trigger_half = component_token.split_trigger_size / 2.;
    let wrap = if is_vertical {
        if is_start {
            div()
                .absolute()
                .left(px(0.))
                .right(px(0.))
                .bottom(px(trigger_half as f32))
                .h(px(font_size_sm))
                .flex()
                .justify_center()
                .child(btn)
        } else {
            div()
                .absolute()
                .left(px(0.))
                .right(px(0.))
                .top(px(trigger_half as f32))
                .h(px(font_size_sm))
                .flex()
                .justify_center()
                .child(btn)
        }
    } else if is_start {
        div()
            .absolute()
            .top(px(0.))
            .bottom(px(0.))
            .right(px(trigger_half as f32))
            .w(px(font_size_sm))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(btn)
    } else {
        div()
            .absolute()
            .top(px(0.))
            .bottom(px(0.))
            .left(px(trigger_half as f32))
            .w(px(font_size_sm))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(btn)
    };

    Some(wrap.into_any_element())
}

// ======================================================================
// ==                      拖拽处理                                    ==
// ======================================================================

fn handle_drag_start(
    ctx: &DragStartContext,
    index: usize,
    event: &MouseDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let px = {
        let g = cx.default_global::<SplitterGlobalState>();
        let st = g.instances.entry(ctx.instance_id).or_default();
        st.moving = Some((index, false));
        st.drag_start_pos = Some((
            f64::from(event.position.x),
            f64::from(event.position.y),
        ));
        st.cache_sizes = st.last_px_sizes.clone();
        st.lazy_offset = 0.;
        st.cache_sizes.clone()
    };
    cx.refresh_windows();
    if let Some(cb) = &ctx.on_resize_start {
        cb(&px, window, cx);
    }
}

/// 对齐 antd `useResize.onOffsetUpdate`：确认实际拖拽 bar、按 min/max 约束并返回新像素尺寸。
fn apply_offset(
    st: &mut SplitterState,
    ctx: &DragContext,
    index: usize,
    offset: f64,
) -> Option<Vec<f64>> {
    let container = ctx.container_size.max(1.0);
    let moving = st.moving?;
    let mut merged_index = moving.0;

    if !moving.1 && offset != 0.0 {
        if offset > 0.0 {
            merged_index = index;
        } else {
            let mut found = None;
            for i in (0..=index).rev() {
                let cache = st.cache_sizes.get(i).copied().unwrap_or(0.);
                let resizable = ctx
                    .resizable_infos
                    .get(i)
                    .map(|r| r.resizable)
                    .unwrap_or(false);
                if cache > 0. && resizable {
                    found = Some(i);
                    break;
                }
            }
            if let Some(i) = found {
                merged_index = i;
            }
        }
        st.moving = Some((merged_index, true));
    }

    let next_index = merged_index + 1;
    if next_index >= st.cache_sizes.len() {
        return None;
    }

    let start_min = get_limit_size(
        ctx.min_sizes.get(merged_index).copied().flatten(),
        container,
        0.,
    );
    let end_min = get_limit_size(
        ctx.min_sizes.get(next_index).copied().flatten(),
        container,
        0.,
    );
    let start_max = get_limit_size(
        ctx.max_sizes.get(merged_index).copied().flatten(),
        container,
        container,
    );
    let end_max = get_limit_size(
        ctx.max_sizes.get(next_index).copied().flatten(),
        container,
        container,
    );

    let start_val = st.cache_sizes[merged_index];
    let end_val = st.cache_sizes[next_index];
    let mut merged_offset = offset;

    if start_val + merged_offset < start_min {
        merged_offset = start_min - start_val;
    }
    if end_val - merged_offset < end_min {
        merged_offset = end_val - end_min;
    }
    if start_val + merged_offset > start_max {
        merged_offset = start_max - start_val;
    }
    if end_val - merged_offset > end_max {
        merged_offset = end_val - end_max;
    }

    let mut num_sizes = st.cache_sizes.clone();
    num_sizes[merged_index] = start_val + merged_offset;
    num_sizes[next_index] = end_val - merged_offset;
    Some(num_sizes)
}

enum DragEffect {
    Preview,
    Update(Vec<f64>),
}

fn handle_drag_move(
    ctx: &DragContext,
    event: &MouseMoveEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let effect = {
        let g = cx.default_global::<SplitterGlobalState>();
        let Some(st) = g.instances.get_mut(&ctx.instance_id) else {
            return;
        };
        let Some((orig_index, _)) = st.moving else {
            return;
        };
        let Some(start_pos) = st.drag_start_pos else {
            return;
        };

        let container = ctx.container_size;
        let current_axis = if ctx.is_vertical {
            f64::from(event.position.y)
        } else {
            f64::from(event.position.x)
        };
        let raw_offset = current_axis - if ctx.is_vertical { start_pos.1 } else { start_pos.0 };

        if ctx.lazy {
            // antd SplitBar.getConstrainedOffset：按 aria 百分比范围约束预览偏移
            let n = ctx.ptg_sizes.len();
            if orig_index >= n {
                return;
            }
            let idx = orig_index;
            let mut stack_sizes = Vec::with_capacity(n);
            let mut acc = 0.;
            for &s in &ctx.ptg_sizes {
                acc += s;
                stack_sizes.push(acc);
            }
            let prev_stack = if idx > 0 { stack_sizes[idx - 1] } else { 0. };
            let next_stack = if idx + 1 < n {
                stack_sizes[idx + 1]
            } else {
                1.
            };
            let min_ptg_at = |i: usize| -> f64 {
                match ctx.min_sizes.get(i).copied().flatten() {
                    Some(s) => size_to_ptg(s, container.max(1.0)),
                    None => 0.,
                }
            };
            let max_ptg_at = |i: usize| -> f64 {
                match ctx.max_sizes.get(i).copied().flatten() {
                    Some(s) => size_to_ptg(s, container.max(1.0)),
                    None => 1.,
                }
            };
            let aria_now = stack_sizes[idx];
            let aria_min_start = prev_stack + min_ptg_at(idx);
            let aria_min_end = next_stack - max_ptg_at(idx + 1);
            let aria_max_start = prev_stack + max_ptg_at(idx);
            let aria_max_end = next_stack - min_ptg_at(idx + 1);
            let aria_min = aria_min_start.max(aria_min_end);
            let aria_max = aria_max_start.min(aria_max_end);

            let current_pos = container * aria_now;
            let new_pos = current_pos + raw_offset;
            let min_allowed = (container * aria_min).max(0.);
            let max_allowed = (container * aria_max).min(container);
            let clamped_pos = new_pos.min(max_allowed).max(min_allowed);
            st.lazy_offset = clamped_pos - current_pos;
            DragEffect::Preview
        } else {
            let Some(px) = apply_offset(st, ctx, orig_index, raw_offset) else {
                return;
            };
            st.last_px_sizes = px.clone();
            st.inner_sizes = px.iter().map(|&v| Some(SplitterSize::Px(v))).collect();
            DragEffect::Update(px)
        }
    };

    cx.refresh_windows();
    if let DragEffect::Update(px) = effect {
        if let Some(cb) = &ctx.on_resize {
            cb(&px, window, cx);
        }
    }
}

fn handle_drag_end(ctx: &DragContext, window: &mut Window, cx: &mut App) {
    let result = {
        let g = cx.default_global::<SplitterGlobalState>();
        let Some(st) = g.instances.get_mut(&ctx.instance_id) else {
            return;
        };
        let Some(moving) = st.moving else {
            return;
        };
        let mut out_px: Option<Vec<f64>> = None;

        if ctx.lazy {
            let lazy_offset = st.lazy_offset;
            if lazy_offset.abs() > 1e-9 {
                if let Some(px) = apply_offset(st, ctx, moving.0, lazy_offset) {
                    st.inner_sizes = px.iter().map(|&v| Some(SplitterSize::Px(v))).collect();
                    st.last_px_sizes = px.clone();
                    out_px = Some(px);
                }
            }
        }

        let px = out_px.unwrap_or_else(|| st.last_px_sizes.clone());
        st.moving = None;
        st.drag_start_pos = None;
        st.lazy_offset = 0.;
        px
    };

    cx.refresh_windows();
    if let Some(cb) = &ctx.on_resize_end {
        cb(&result, window, cx);
    }
}

// ======================================================================
// ==                      折叠算法                                    ==
// ======================================================================

/// 对齐 antd `useResize.onCollapse`：折叠 / 展开面板并维护折叠缓存。
#[allow(clippy::too_many_arguments)]
fn compute_collapse(
    current_sizes: &[f64],
    index: usize,
    is_start: bool,
    reverse: bool,
    container_size: f64,
    min_sizes: &[Option<SplitterSize>],
    max_sizes: &[Option<SplitterSize>],
    cache_collapsed: &mut Vec<Option<f64>>,
) -> Vec<f64> {
    let mut sizes = current_sizes.to_vec();
    let adjusted_start = if reverse { !is_start } else { is_start };

    let current_index = if adjusted_start { index } else { index + 1 };
    let target_index = if adjusted_start { index + 1 } else { index };

    if current_index >= sizes.len() || target_index >= sizes.len() {
        return sizes;
    }

    let current_size = sizes[current_index];
    let target_size = sizes[target_index];

    if current_size != 0. && target_size != 0. {
        // 直接折叠
        sizes[current_index] = 0.;
        sizes[target_index] += current_size;
        if cache_collapsed.len() <= index {
            cache_collapsed.resize(index + 1, None);
        }
        cache_collapsed[index] = Some(current_size);
    } else {
        let total_size = current_size + target_size;

        let current_min = get_limit_size(
            min_sizes.get(current_index).copied().flatten(),
            container_size,
            0.,
        );
        let current_max = get_limit_size(
            max_sizes.get(current_index).copied().flatten(),
            container_size,
            container_size,
        );
        let target_min = get_limit_size(
            min_sizes.get(target_index).copied().flatten(),
            container_size,
            0.,
        );
        let target_max = get_limit_size(
            max_sizes.get(target_index).copied().flatten(),
            container_size,
            container_size,
        );

        let limit_start = current_min.max(total_size - target_max);
        let limit_end = current_max.min(total_size - target_min);
        let half_offset = if target_min != 0. {
            target_min
        } else {
            (limit_end - limit_start) / 2.
        };

        let target_cache = cache_collapsed.get(index).copied().flatten();
        let use_cache = match target_cache {
            Some(tc) => {
                let current_cache = total_size - tc;
                tc <= target_max
                    && tc >= target_min
                    && current_cache <= current_max
                    && current_cache >= current_min
            }
            None => false,
        };

        if use_cache {
            let tc = target_cache.unwrap_or(total_size / 2.);
            sizes[target_index] = tc;
            sizes[current_index] = total_size - tc;
        } else {
            sizes[current_index] -= half_offset;
            sizes[target_index] += half_offset;
        }
    }

    sizes
}

fn handle_collapse(
    ctx: &CollapseContext,
    index: usize,
    is_start: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let (collapsed, next) = {
        let g = cx.default_global::<SplitterGlobalState>();
        let Some(st) = g.instances.get_mut(&ctx.instance_id) else {
            return;
        };
        let container = if ctx.container_size > 0. {
            ctx.container_size
        } else {
            st.container_size
        };
        let current_sizes = st.last_px_sizes.clone();
        let next = compute_collapse(
            &current_sizes,
            index,
            is_start,
            false,
            container,
            &ctx.min_sizes,
            &ctx.max_sizes,
            &mut st.cache_collapsed_sizes,
        );
        let collapsed: Vec<bool> = next.iter().map(|&v| v.abs() < f64::EPSILON).collect();
        st.inner_sizes = next.iter().map(|&v| Some(SplitterSize::Px(v))).collect();
        st.last_px_sizes = next.clone();
        (collapsed, next)
    };

    cx.refresh_windows();

    if let Some(cb) = &ctx.on_resize {
        cb(&next, window, cx);
    }
    if let Some(cb) = &ctx.on_resize_end {
        cb(&next, window, cx);
    }
    if let Some(cb) = &ctx.on_collapse {
        cb(&collapsed, &next, window, cx);
    }
}

// ======================================================================
// ==                          测试                                    ==
// ======================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{SplitterTokenPatch, ThemeConfig};

    #[test]
    fn splitter_size_conversions() {
        let px = SplitterSize::Px(100.);
        assert!(!px.is_zero());
        assert_eq!(px.to_px(500.), 100.);
        assert_eq!(px.to_ratio(500.), 0.2);

        let pct = SplitterSize::Percent(0.4);
        assert!(!pct.is_zero());
        assert_eq!(pct.to_px(500.), 200.);
        assert_eq!(pct.to_ratio(500.), 0.4);

        let zero = SplitterSize::Px(0.);
        assert!(zero.is_zero());
    }

    #[test]
    fn splitter_size_from_impls() {
        assert_eq!(SplitterSize::from(100f64), SplitterSize::Px(100.));
        assert_eq!(SplitterSize::from(100f32), SplitterSize::Px(100.));
        assert_eq!(SplitterSize::from(100i32), SplitterSize::Px(100.));
        assert_eq!(SplitterSize::from(100u16), SplitterSize::Px(100.));
    }

    #[test]
    fn fit_ptg_sizes_basic() {
        let sizes = vec![0.5, 0.5];
        let mins = vec![None, None];
        let maxs = vec![None, None];
        let result = fit_ptg_sizes(&sizes, &mins, &maxs);
        assert!((result[0] - 0.5).abs() < 1e-10);
        assert!((result[1] - 0.5).abs() < 1e-10);
    }

    #[test]
    fn fit_ptg_sizes_clamps_to_min_max() {
        let sizes = vec![0.1, 0.9];
        let mins = vec![Some(0.3), None];
        let maxs = vec![None, None];
        let result = fit_ptg_sizes(&sizes, &mins, &maxs);
        assert!((result[0] - 0.3).abs() < 1e-10);
        assert!((result[1] - 0.7).abs() < 1e-10);
    }

    #[test]
    fn fit_ptg_sizes_keeps_zero_panels() {
        let sizes = vec![0., 1.];
        let mins = vec![Some(0.5), None];
        let maxs = vec![None, None];
        let result = fit_ptg_sizes(&sizes, &mins, &maxs);
        assert!((result[0]).abs() < 1e-10);
        assert!((result[1] - 1.).abs() < 1e-10);
    }

    #[test]
    fn auto_ptg_sizes_fills_undefined() {
        let sizes = vec![Some(0.5), None];
        let mins = vec![None, None];
        let maxs = vec![None, None];
        let result = auto_ptg_sizes(&sizes, &mins, &maxs);
        assert!((result[0] - 0.5).abs() < 1e-10);
        assert!((result[1] - 0.5).abs() < 1e-10);
    }

    #[test]
    fn auto_ptg_sizes_scales_all_defined() {
        let sizes = vec![Some(0.3), Some(0.3)];
        let mins = vec![None, None];
        let maxs = vec![None, None];
        let result = auto_ptg_sizes(&sizes, &mins, &maxs);
        assert!((result[0] - 0.5).abs() < 1e-10);
        assert!((result[1] - 0.5).abs() < 1e-10);
    }

    #[test]
    fn auto_ptg_sizes_greedy_fill() {
        let sizes = vec![Some(0.8), None, None];
        let mins = vec![None, Some(0.1), Some(0.1)];
        let maxs = vec![None, Some(0.5), Some(0.5)];
        let result = auto_ptg_sizes(&sizes, &mins, &maxs);
        assert!((result[0] - 0.8).abs() < 1e-10);
        assert!(result[1] >= 0.1 - 1e-10);
        assert!(result[2] >= 0.1 - 1e-10);
        let total: f64 = result.iter().sum();
        assert!((total - 1.).abs() < 1e-10);
    }

    #[test]
    fn resizable_info_basic() {
        let panels = vec![SplitterPanel::new(div()), SplitterPanel::new(div())];
        let px_sizes = vec![100., 100.];
        let infos = compute_resizable_infos(&panels, &px_sizes, false);
        assert_eq!(infos.len(), 1);
        assert!(infos[0].resizable);
        assert!(!infos[0].start_collapsible);
        assert!(!infos[0].end_collapsible);
    }

    #[test]
    fn resizable_info_collapsible() {
        let panels = vec![
            SplitterPanel::new(div()).collapsible(true),
            SplitterPanel::new(div()),
        ];
        let px_sizes = vec![100., 100.];
        let infos = compute_resizable_infos(&panels, &px_sizes, false);
        assert!(infos[0].resizable);
        assert!(infos[0].start_collapsible);
        assert!(!infos[0].end_collapsible);
    }

    #[test]
    fn resizable_info_both_collapsible() {
        let panels = vec![
            SplitterPanel::new(div()).collapsible(true),
            SplitterPanel::new(div()).collapsible(true),
        ];
        let px_sizes = vec![100., 100.];
        let infos = compute_resizable_infos(&panels, &px_sizes, false);
        assert!(infos[0].resizable);
        assert!(infos[0].start_collapsible);
        assert!(infos[0].end_collapsible);
    }

    #[test]
    fn resizable_info_not_resizable_when_panel_resizable_false() {
        let panels = vec![
            SplitterPanel::new(div()).resizable(false),
            SplitterPanel::new(div()),
        ];
        let px_sizes = vec![100., 100.];
        let infos = compute_resizable_infos(&panels, &px_sizes, false);
        assert!(!infos[0].resizable);
    }

    #[test]
    fn get_collapsible_from_bool() {
        let c = get_collapsible(Some(&true.into()));
        assert!(c.start && c.end);
        assert_eq!(c.show_collapsible_icon, ShowCollapsibleIconMode::Auto);

        let c = get_collapsible(None);
        assert!(!c.start && !c.end);
    }

    #[test]
    fn get_show_collapsible_icon_priority() {
        use ShowCollapsibleIconMode::*;
        assert_eq!(get_show_collapsible_icon(true, Auto, true, True), True);
        assert_eq!(get_show_collapsible_icon(true, False, true, Auto), Auto);
        assert_eq!(get_show_collapsible_icon(true, False, true, False), False);
        assert_eq!(get_show_collapsible_icon(true, Auto, false, False), Auto);
        assert_eq!(get_show_collapsible_icon(false, False, true, True), True);
        assert_eq!(get_show_collapsible_icon(false, False, false, False), False);
    }

    #[test]
    fn compute_collapse_direct() {
        let sizes = vec![100., 100.];
        let mut cache = vec![None];
        let result = compute_collapse(&sizes, 0, true, false, 200., &[None, None], &[None, None], &mut cache);
        assert!((result[0]).abs() < 1e-10);
        assert!((result[1] - 200.).abs() < 1e-10);
        assert_eq!(cache[0], Some(100.));
    }

    #[test]
    fn compute_collapse_expand_with_cache() {
        // 左侧面板已折叠，点击 end 折叠按钮展开
        let sizes = vec![0., 200.];
        let mut cache = vec![Some(100.)];
        let result = compute_collapse(&sizes, 0, false, false, 200., &[None, None], &[None, None], &mut cache);
        assert!((result[0] - 100.).abs() < 1e-10);
        assert!((result[1] - 100.).abs() < 1e-10);
    }

    #[test]
    fn compute_collapse_expand_without_cache_halves() {
        let sizes = vec![0., 200.];
        let mut cache = vec![None];
        let result = compute_collapse(&sizes, 0, false, false, 200., &[None, None], &[None, None], &mut cache);
        assert!((result[0] - 100.).abs() < 1e-10);
        assert!((result[1] - 100.).abs() < 1e-10);
    }

    #[test]
    fn get_limit_size_px_percent_and_default() {
        assert_eq!(get_limit_size(Some(SplitterSize::Px(50.)), 200., 0.), 50.);
        assert_eq!(get_limit_size(Some(SplitterSize::Percent(0.2)), 200., 0.), 40.);
        assert_eq!(get_limit_size(None, 200., 200.), 200.);
    }

    #[test]
    fn splitter_token_defaults() {
        let token = SplitterToken::default();
        assert_eq!(token.split_bar_size, 2.);
        assert_eq!(token.split_trigger_size, 6.);
        assert_eq!(token.resize_spinner_size, 20.);
        assert_eq!(token.split_bar_draggable_size, 20.);
    }

    #[test]
    fn splitter_token_patch_apply_to() {
        let mut token = SplitterToken::default();
        let mut patch = SplitterTokenPatch::default();
        patch.split_bar_size = Some(1.);
        patch.split_trigger_size = Some(16.);
        patch.apply_to(&mut token);
        assert_eq!(token.split_bar_size, 1.);
        assert_eq!(token.split_trigger_size, 16.);
        assert_eq!(token.split_bar_draggable_size, 20.);
    }

    #[test]
    fn splitter_token_patch_resize_spinner_linkage() {
        let mut token = SplitterToken::default();
        let mut patch = SplitterTokenPatch::default();
        patch.resize_spinner_size = Some(30.);
        patch.apply_to(&mut token);
        assert_eq!(token.resize_spinner_size, 30.);
        assert_eq!(token.split_bar_draggable_size, 30.);
    }

    #[test]
    fn splitter_token_patch_explicit_draggable_wins() {
        let mut token = SplitterToken::default();
        let mut patch = SplitterTokenPatch::default();
        patch.resize_spinner_size = Some(30.);
        patch.split_bar_draggable_size = Some(10.);
        patch.apply_to(&mut token);
        assert_eq!(token.resize_spinner_size, 30.);
        assert_eq!(token.split_bar_draggable_size, 10.);
    }

    #[test]
    fn splitter_token_from_global_config() {
        let config = ThemeConfig::default();
        let token = GlobalToken::resolve(&config);
        let st = token.splitter_token(&config);
        assert_eq!(st.split_bar_size, 2.);
        assert_eq!(st.split_trigger_size, 6.);
    }

    #[test]
    fn splitter_token_with_component_patch() {
        let config = ThemeConfig {
            components: {
                let mut m = std::collections::HashMap::new();
                m.insert(
                    "Splitter".to_string(),
                    crate::theme::ComponentTheme {
                        splitter: Some(SplitterTokenPatch {
                            split_bar_size: Some(1.),
                            split_trigger_size: Some(16.),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                );
                m
            },
            ..Default::default()
        };
        let token = GlobalToken::resolve(&config);
        let st = token.splitter_token(&config);
        assert_eq!(st.split_bar_size, 1.);
        assert_eq!(st.split_trigger_size, 16.);
    }

    #[test]
    fn parse_size_string() {
        assert_eq!(parse_size("40%"), Some(SplitterSize::Percent(0.4)));
        assert_eq!(parse_size("100"), Some(SplitterSize::Px(100.)));
        assert_eq!(parse_size("abc"), None);
    }
}
