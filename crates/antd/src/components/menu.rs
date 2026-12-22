//! antd 风格 Menu 导航菜单组件。
//!
//! 对齐 antd `Menu`：`items`（菜单项 / 子菜单 / 分组 / 分割线、图标、额外内容、
//! 危险项、禁用项、逐项点击与标题点击回调）、`mode`（vertical / horizontal / inline）、
//! `theme`（light / dark）、`inlineCollapsed`、`inlineIndent`、受控 / 非受控
//! `selectedKeys` 与 `openKeys`、`multiple`、`selectable`、`triggerSubMenuAction`、
//! 子菜单打开 / 关闭延迟、`expandIcon` / `expandIconPosition`、`popupOffset`、
//! `onSelect` / `onDeselect` / `onClick` / `onOpenChange` 与组件 Token 覆盖。
//!
//! 交互实现：
//! - `vertical` / `horizontal` 与折叠态 `inline` 的子菜单使用 `gpui::base::Popover`
//!   渲染弹出面板；hover 触发带延迟关闭，确保指针从标题移入面板时不闪烁。
//! - `inline` 非折叠态的子菜单在列表内展开，子项按 `inlineIndent` 逐级缩进。
//! - 水平菜单的选中项 / 含选中子项的子菜单在底部绘制活动指示条；暗色主题使用
//!   `dark*` 系列 Token。

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::panic::Location;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use antd_icons::{DownOutlined, RightOutlined};
use gpui::base::{Popover, PopoverState, StyledExt as _};
use gpui::{
    div, px, relative, Anchor as GpuiAnchor, AnyElement, App, Div, ElementId, Global,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, RenderOnce,
    SharedString, Stateful, StatefulInteractiveElement as _, Styled, StyleRefinement, Window,
};

use crate::theme::{self, GlobalToken, MenuToken};

// ======================================================================
// ==                          类型定义                                ==
// ======================================================================

/// 菜单展示模式（对齐 antd `mode`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MenuMode {
    /// 垂直菜单（子菜单弹出）。
    #[default]
    Vertical,
    /// 水平菜单（子菜单向下弹出）。
    Horizontal,
    /// 内嵌菜单（子菜单在列表内展开）。
    Inline,
}

impl MenuMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
            Self::Inline => "inline",
        }
    }
}

impl std::fmt::Display for MenuMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for MenuMode {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(match value {
            "vertical" => Self::Vertical,
            "horizontal" => Self::Horizontal,
            "inline" => Self::Inline,
            _ => return Err(()),
        })
    }
}

/// 菜单主题（对齐 antd `theme`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MenuTheme {
    /// 亮色主题。
    #[default]
    Light,
    /// 暗色主题。
    Dark,
}

impl MenuTheme {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

impl std::fmt::Display for MenuTheme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for MenuTheme {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(match value {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => return Err(()),
        })
    }
}

/// 子菜单展开触发方式（对齐 antd `triggerSubMenuAction`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MenuTriggerSubMenuAction {
    /// 悬浮展开。
    #[default]
    Hover,
    /// 点击展开。
    Click,
}

impl MenuTriggerSubMenuAction {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hover => "hover",
            Self::Click => "click",
        }
    }
}

/// 子菜单展开图标位置（对齐 antd `expandIconPosition`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MenuExpandIconPosition {
    /// 图标在标题前。
    Start,
    /// 图标在标题后。
    #[default]
    End,
}

/// 展开图标槽位。
#[derive(Clone)]
pub enum MenuExpandIconSlot {
    /// 使用默认图标（水平 / 内嵌为下箭头，弹出子菜单为右箭头）。
    Default,
    /// 隐藏展开图标（对应 JSX `expandIcon={null}`）。
    Hidden,
    /// 自定义图标工厂。
    Custom(Rc<dyn Fn() -> AnyElement>),
}

impl Default for MenuExpandIconSlot {
    fn default() -> Self {
        Self::Default
    }
}

/// 子菜单弹出偏移（对齐 antd `popupOffset`，支持单值与 `[horizontal, vertical]`）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MenuPopupOffset {
    pub horizontal: f64,
    pub vertical: f64,
}

impl From<f64> for MenuPopupOffset {
    fn from(value: f64) -> Self {
        Self {
            horizontal: value,
            vertical: 0.,
        }
    }
}

impl From<(f64, f64)> for MenuPopupOffset {
    fn from((horizontal, vertical): (f64, f64)) -> Self {
        Self {
            horizontal,
            vertical,
        }
    }
}

impl From<[f64; 2]> for MenuPopupOffset {
    fn from([horizontal, vertical]: [f64; 2]) -> Self {
        Self {
            horizontal,
            vertical,
        }
    }
}

/// 菜单项标签：文本或自定义元素。
pub enum MenuLabel {
    Text(SharedString),
    Element(AnyElement),
}

impl MenuLabel {
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self::Text(text.into())
    }

    pub fn element(element: impl IntoElement) -> Self {
        Self::Element(element.into_any_element())
    }
}

/// 菜单项类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MenuItemType {
    /// 普通菜单项。
    #[default]
    Item,
    /// 子菜单。
    SubMenu,
    /// 分组。
    Group,
    /// 分割线。
    Divider,
}

/// 点击菜单项事件（对齐 antd `MenuInfo` 的 `key` / `keyPath`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuClickEvent {
    /// 被点击项的 key。
    pub key: SharedString,
    /// 从当前项到根祖先的 key 路径（叶子 → 根）。
    pub key_path: Vec<SharedString>,
}

/// 选中 / 取消选中事件（对齐 antd `onSelect` / `onDeselect` 参数）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuSelectEvent {
    /// 触发本次选择 / 取消选择的项 key。
    pub key: SharedString,
    /// 从当前项到根祖先的 key 路径（叶子 → 根）。
    pub key_path: Vec<SharedString>,
    /// 变更后的全部选中 key。
    pub selected_keys: Vec<SharedString>,
}

/// 子菜单标题点击事件（对齐 antd 子菜单 `onTitleClick` 参数）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuTitleClickEvent {
    /// 子菜单 key。
    pub key: SharedString,
    /// 从当前子菜单到根祖先的 key 路径（叶子 → 根）。
    pub key_path: Vec<SharedString>,
}

/// 展开子菜单集合变化事件（对齐 antd `onOpenChange(openKeys)`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuOpenChangeEvent {
    pub open_keys: Vec<SharedString>,
}

type MenuClickCallback = Rc<dyn Fn(&MenuClickEvent, &mut Window, &mut App) + 'static>;
type MenuSelectCallback = Rc<dyn Fn(&MenuSelectEvent, &mut Window, &mut App) + 'static>;
type MenuOpenChangeCallback =
    Rc<dyn Fn(&MenuOpenChangeEvent, &mut Window, &mut App) + 'static>;
type MenuTitleClickCallback =
    Rc<dyn Fn(&MenuTitleClickEvent, &mut Window, &mut App) + 'static>;

// ======================================================================
// ==                          菜单数据模型                            ==
// ======================================================================

/// 菜单数据项（对齐 antd `MenuProps['items']` 的联合类型）。
pub struct MenuItem {
    pub(crate) key: Option<SharedString>,
    item_type: MenuItemType,
    label: Option<MenuLabel>,
    icon: Option<AnyElement>,
    extra: Option<MenuLabel>,
    danger: bool,
    disabled: bool,
    children: Vec<MenuItem>,
    title: Option<SharedString>,
    on_click: Option<MenuClickCallback>,
    on_title_click: Option<MenuTitleClickCallback>,
}

impl MenuItem {
    /// 创建普通菜单项。
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: Some(key.into()),
            item_type: MenuItemType::Item,
            label: Some(MenuLabel::Text(label.into())),
            icon: None,
            extra: None,
            danger: false,
            disabled: false,
            children: Vec::new(),
            title: None,
            on_click: None,
            on_title_click: None,
        }
    }

    /// 创建使用自定义元素标签的菜单项。
    pub fn element(key: impl Into<SharedString>, label: impl IntoElement) -> Self {
        Self {
            key: Some(key.into()),
            item_type: MenuItemType::Item,
            label: Some(MenuLabel::Element(label.into_any_element())),
            icon: None,
            extra: None,
            danger: false,
            disabled: false,
            children: Vec::new(),
            title: None,
            on_click: None,
            on_title_click: None,
        }
    }

    /// 创建子菜单。
    pub fn submenu(
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        children: impl IntoIterator<Item = MenuItem>,
    ) -> Self {
        Self {
            key: Some(key.into()),
            item_type: MenuItemType::SubMenu,
            label: Some(MenuLabel::Text(label.into())),
            icon: None,
            extra: None,
            danger: false,
            disabled: false,
            children: children.into_iter().collect(),
            title: None,
            on_click: None,
            on_title_click: None,
        }
    }

    /// 创建分组。
    pub fn group(label: impl Into<SharedString>) -> Self {
        Self {
            key: None,
            item_type: MenuItemType::Group,
            label: Some(MenuLabel::Text(label.into())),
            icon: None,
            extra: None,
            danger: false,
            disabled: false,
            children: Vec::new(),
            title: None,
            on_click: None,
            on_title_click: None,
        }
    }

    /// 创建分割线。
    pub fn divider() -> Self {
        Self {
            key: None,
            item_type: MenuItemType::Divider,
            label: None,
            icon: None,
            extra: None,
            danger: false,
            disabled: false,
            children: Vec::new(),
            title: None,
            on_click: None,
            on_title_click: None,
        }
    }

    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(MenuLabel::Text(label.into()));
        self
    }

    pub fn label_element(mut self, label: impl IntoElement) -> Self {
        self.label = Some(MenuLabel::Element(label.into_any_element()));
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn extra(mut self, extra: impl Into<SharedString>) -> Self {
        self.extra = Some(MenuLabel::Text(extra.into()));
        self
    }

    pub fn extra_element(mut self, extra: impl IntoElement) -> Self {
        self.extra = Some(MenuLabel::Element(extra.into_any_element()));
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn child(mut self, child: MenuItem) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = MenuItem>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn on_click(
        mut self,
        callback: impl Fn(&MenuClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(callback));
        self
    }

    pub fn on_title_click(
        mut self,
        callback: impl Fn(&MenuTitleClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_title_click = Some(Rc::new(callback));
        self
    }
}

// ======================================================================
// ==                        全局状态与工具                             ==
// ======================================================================

#[derive(Default, Clone)]
struct MenuSubmenuHoverState {
    trigger_hovered: bool,
    panel_hovered: bool,
    generation: u64,
}

#[derive(Default, Clone)]
struct PopupAlignmentState {
    padding_top: f32,
    padding_bottom: f32,
    ready: bool,
}

#[derive(Default, Clone)]
struct MenuInstanceState {
    initialized: bool,
    selected_keys: Vec<SharedString>,
    open_keys: Vec<SharedString>,
    hover: HashMap<SharedString, MenuSubmenuHoverState>,
    popup_alignments: HashMap<SharedString, PopupAlignmentState>,
}

#[derive(Default)]
struct MenuGlobalState {
    instances: HashMap<usize, MenuInstanceState>,
}

impl Global for MenuGlobalState {}

fn menu_instance_id(caller: &'static Location<'static>, key: Option<usize>) -> usize {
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

struct MenuRuntime {
    instance_id: usize,
    on_select: Option<MenuSelectCallback>,
    on_deselect: Option<MenuSelectCallback>,
    on_click: Option<MenuClickCallback>,
    on_open_change: Option<MenuOpenChangeCallback>,
    sub_menu_open_delay_ms: u64,
    sub_menu_close_delay_ms: u64,
}

impl MenuRuntime {
    fn new(
        instance_id: usize,
        on_select: Option<MenuSelectCallback>,
        on_deselect: Option<MenuSelectCallback>,
        on_click: Option<MenuClickCallback>,
        on_open_change: Option<MenuOpenChangeCallback>,
        sub_menu_open_delay: f64,
        sub_menu_close_delay: f64,
    ) -> Rc<Self> {
        Rc::new(Self {
            instance_id,
            on_select,
            on_deselect,
            on_click,
            on_open_change,
            sub_menu_open_delay_ms: (sub_menu_open_delay.max(0.) * 1000.).round() as u64,
            sub_menu_close_delay_ms: (sub_menu_close_delay.max(0.) * 1000.).round() as u64,
        })
    }
}

/// 把当前项 key 与祖先路径组合成 antd 风格的 `keyPath`（叶子 → 根）。
fn compute_key_path(parent_path: &[SharedString], key: &SharedString) -> Vec<SharedString> {
    let mut path = Vec::with_capacity(parent_path.len() + 1);
    path.push(key.clone());
    path.extend(parent_path.iter().rev().cloned());
    path
}

/// 计算点击菜单项后的选中集合与动作：
/// `Some(true)` = 选中，`Some(false)` = 取消选中，`None` = 无变化。
fn next_selected_keys(
    current: &[SharedString],
    key: &SharedString,
    multiple: bool,
) -> (Vec<SharedString>, Option<bool>) {
    let exists = current.iter().any(|item| item == key);
    if exists {
        if multiple {
            let next = current
                .iter()
                .filter(|item| *item != key)
                .cloned()
                .collect();
            (next, Some(false))
        } else {
            (current.to_vec(), None)
        }
    } else if multiple {
        let mut next = current.to_vec();
        next.push(key.clone());
        (next, Some(true))
    } else {
        (vec![key.clone()], Some(true))
    }
}

/// 计算展开集合在打开 / 关闭某个子菜单后的结果。
fn next_open_keys(current: &[SharedString], key: &SharedString, open: bool) -> Vec<SharedString> {
    if open {
        if current.iter().any(|item| item == key) {
            current.to_vec()
        } else {
            let mut next = current.to_vec();
            next.push(key.clone());
            next
        }
    } else {
        current
            .iter()
            .filter(|item| *item != key)
            .cloned()
            .collect()
    }
}

fn read_open_state(instance_id: usize, cx: &App) -> Vec<SharedString> {
    cx.try_global::<MenuGlobalState>()
        .and_then(|global| global.instances.get(&instance_id))
        .map(|state| state.open_keys.clone())
        .unwrap_or_default()
}

fn set_submenu_open(
    runtime: &Rc<MenuRuntime>,
    key: &SharedString,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let new_keys = {
        let global = cx.default_global::<MenuGlobalState>();
        let state = global.instances.entry(runtime.instance_id).or_default();
        let next = next_open_keys(&state.open_keys, key, open);
        if next == state.open_keys {
            return;
        }
        state.open_keys = next.clone();
        if open {
            state.hover.entry(key.clone()).or_default();
        } else {
            state.hover.remove(key);
        }
        next
    };
    if let Some(callback) = &runtime.on_open_change {
        callback(&MenuOpenChangeEvent { open_keys: new_keys }, window, cx);
    }
    cx.refresh_windows();
}

fn close_all_open_keys(runtime: &Rc<MenuRuntime>, window: &mut Window, cx: &mut App) {
    let changed = {
        let global = cx.default_global::<MenuGlobalState>();
        let state = global.instances.entry(runtime.instance_id).or_default();
        if state.open_keys.is_empty() {
            false
        } else {
            state.open_keys.clear();
            state.hover.clear();
            true
        }
    };
    if changed {
        if let Some(callback) = &runtime.on_open_change {
            callback(
                &MenuOpenChangeEvent {
                    open_keys: Vec::new(),
                },
                window,
                cx,
            );
        }
        cx.refresh_windows();
    }
}

fn schedule_submenu_hover_action(
    runtime: Rc<MenuRuntime>,
    key: SharedString,
    generation: u64,
    open: bool,
    delay_ms: u64,
    window: &mut Window,
    cx: &mut App,
) {
    let async_window = window.to_async(cx);
    async_window
        .spawn(async move |cx| {
            if delay_ms > 0 {
                cx.background_executor()
                    .timer(Duration::from_millis(delay_ms))
                    .await;
            }
            cx.update(move |window, cx| {
                let should_apply = {
                    let global = cx.default_global::<MenuGlobalState>();
                    let state = global.instances.get(&runtime.instance_id);
                    let hover = state.and_then(|state| state.hover.get(&key));
                    let open_now = state
                        .map(|state| state.open_keys.iter().any(|item| item == &key))
                        .unwrap_or(false);
                    match hover {
                        Some(hover) if hover.generation == generation => {
                            if open {
                                hover.trigger_hovered && !open_now
                            } else {
                                open_now && !hover.trigger_hovered && !hover.panel_hovered
                            }
                        }
                        _ => false,
                    }
                };
                if should_apply {
                    set_submenu_open(&runtime, &key, open, window, cx);
                }
            })
            .ok();
        })
        .detach();
}

fn handle_submenu_trigger_hover(
    runtime: &Rc<MenuRuntime>,
    key: &SharedString,
    hovered: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let (generation, should_open, should_schedule_close) = {
        let open_now = read_open_state(runtime.instance_id, cx)
            .iter()
            .any(|item| item == key);
        let global = cx.default_global::<MenuGlobalState>();
        let state = global.instances.entry(runtime.instance_id).or_default();
        let hover = state.hover.entry(key.clone()).or_default();
        hover.trigger_hovered = hovered;
        hover.generation = hover.generation.wrapping_add(1);
        let generation = hover.generation;
        let should_open = hovered && !open_now;
        let should_schedule_close =
            !hovered && open_now && !hover.panel_hovered;
        (generation, should_open, should_schedule_close)
    };

    if hovered {
        if runtime.sub_menu_open_delay_ms > 0 && should_open {
            schedule_submenu_hover_action(
                runtime.clone(),
                key.clone(),
                generation,
                true,
                runtime.sub_menu_open_delay_ms,
                window,
                cx,
            );
        } else if should_open {
            set_submenu_open(runtime, key, true, window, cx);
        }
    } else if should_schedule_close {
        schedule_submenu_hover_action(
            runtime.clone(),
            key.clone(),
            generation,
            false,
            runtime.sub_menu_close_delay_ms,
            window,
            cx,
        );
    }
}

fn handle_submenu_panel_hover(
    runtime: &Rc<MenuRuntime>,
    key: &SharedString,
    hovered: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let (generation, should_schedule_close) = {
        let open_now = read_open_state(runtime.instance_id, cx)
            .iter()
            .any(|item| item == key);
        let global = cx.default_global::<MenuGlobalState>();
        let state = global.instances.entry(runtime.instance_id).or_default();
        let hover = state.hover.entry(key.clone()).or_default();
        hover.panel_hovered = hovered;
        hover.generation = hover.generation.wrapping_add(1);
        let generation = hover.generation;
        let should_schedule_close = !hovered && open_now && !hover.trigger_hovered;
        (generation, should_schedule_close)
    };

    if should_schedule_close {
        schedule_submenu_hover_action(
            runtime.clone(),
            key.clone(),
            generation,
            false,
            runtime.sub_menu_close_delay_ms,
            window,
            cx,
        );
    }
}

fn handle_leaf_click(
    runtime: &Rc<MenuRuntime>,
    key: SharedString,
    key_path: Vec<SharedString>,
    item_on_click: Option<MenuClickCallback>,
    selectable: bool,
    multiple: bool,
    close_popups: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let event = MenuClickEvent {
        key: key.clone(),
        key_path: key_path.clone(),
    };
    if let Some(callback) = &item_on_click {
        callback(&event, window, cx);
    }
    if let Some(callback) = &runtime.on_click {
        callback(&event, window, cx);
    }

    if selectable {
        let (new_keys, action) = {
            let global = cx.default_global::<MenuGlobalState>();
            let state = global.instances.entry(runtime.instance_id).or_default();
            let (next, action) = next_selected_keys(&state.selected_keys, &key, multiple);
            if action.is_some() {
                state.selected_keys = next.clone();
            }
            (next, action)
        };
        if let Some(selected) = action {
            let event = MenuSelectEvent {
                key: key.clone(),
                key_path,
                selected_keys: new_keys,
            };
            let callback = if selected {
                &runtime.on_select
            } else {
                &runtime.on_deselect
            };
            if let Some(callback) = callback {
                callback(&event, window, cx);
            }
        }
    }

    if close_popups {
        close_all_open_keys(runtime, window, cx);
    }
    cx.refresh_windows();
}

fn handle_submenu_title_click(
    runtime: &Rc<MenuRuntime>,
    key: SharedString,
    key_path: Vec<SharedString>,
    item_on_title_click: Option<MenuTitleClickCallback>,
    toggle: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let event = MenuTitleClickEvent {
        key: key.clone(),
        key_path,
    };
    if let Some(callback) = &item_on_title_click {
        callback(&event, window, cx);
    }
    if toggle {
        let open_now = read_open_state(runtime.instance_id, cx)
            .iter()
            .any(|item| item == &key);
        set_submenu_open(runtime, &key, !open_now, window, cx);
    }
}

/// 计算右侧弹出面板与触发项顶部对齐所需的不对称内边距。
///
/// GPUI `Popover` 的 `LeftCenter` 只提供纵向居中，因此给弹出容器增加上下不对称
/// 内边距并保持容器中心与触发项中心重合，使面板顶部与触发项顶部对齐。
fn side_alignment_padding(menu_height: f32, trigger_height: f32) -> (f32, f32) {
    let diff = menu_height - trigger_height;
    (diff.max(0.), (-diff).max(0.))
}

fn item_has_selected(item: &MenuItem, selected: &[SharedString]) -> bool {
    match item.item_type {
        MenuItemType::Item => item
            .key
            .as_ref()
            .is_some_and(|key| selected.iter().any(|selected| selected == key)),
        MenuItemType::SubMenu | MenuItemType::Group => item
            .children
            .iter()
            .any(|child| item_has_selected(child, selected)),
        MenuItemType::Divider => false,
    }
}

// ======================================================================
// ==                        渲染上下文与辅助                            ==
// ======================================================================

#[derive(Clone)]
struct MenuContext {
    token: Arc<GlobalToken>,
    component_token: MenuToken,
    runtime: Rc<MenuRuntime>,
    mode: MenuMode,
    menu_theme: MenuTheme,
    selected_keys: Vec<SharedString>,
    open_keys: Vec<SharedString>,
    inline_collapsed: bool,
    inline_indent: f64,
    multiple: bool,
    selectable: bool,
    trigger_sub_menu_action: MenuTriggerSubMenuAction,
    expand_icon: MenuExpandIconSlot,
    expand_icon_position: MenuExpandIconPosition,
    popup_offset: MenuPopupOffset,
}

impl MenuContext {
    fn is_dark(&self) -> bool {
        self.menu_theme == MenuTheme::Dark
    }

    fn is_inline_expanded_mode(&self) -> bool {
        self.mode == MenuMode::Inline && !self.inline_collapsed
    }
}

fn render_label(label: Option<MenuLabel>) -> Option<AnyElement> {
    match label {
        Some(MenuLabel::Text(text)) => {
            if text.is_empty() {
                None
            } else {
                Some(div().child(text).into_any_element())
            }
        }
        Some(MenuLabel::Element(element)) => Some(element),
        None => None,
    }
}

fn fallback_key(parent_path: &[SharedString], index: usize) -> SharedString {
    if parent_path.is_empty() {
        SharedString::from(index.to_string())
    } else {
        let prefix = parent_path
            .iter()
            .map(|key| key.as_ref())
            .collect::<Vec<_>>()
            .join("/");
        SharedString::from(format!("{prefix}/{index}"))
    }
}

fn path_string(parent_path: &[SharedString], key: &SharedString) -> String {
    if parent_path.is_empty() {
        key.to_string()
    } else {
        let prefix = parent_path
            .iter()
            .map(|part| part.as_ref())
            .collect::<Vec<_>>()
            .join("/");
        format!("{prefix}/{key}")
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PopupDirection {
    Below,
    Right,
}

#[derive(Clone)]
struct PopupAlignRender {
    align_key: SharedString,
    trigger_height: f32,
    padding_top: f32,
    padding_bottom: f32,
    ready: bool,
}

struct RowParts {
    row_id: SharedString,
    label: Option<MenuLabel>,
    icon: Option<AnyElement>,
    extra: Option<MenuLabel>,
    arrow: Option<AnyElement>,
    arrow_start: bool,
    danger: bool,
    disabled: bool,
    selected: bool,
    active_bar: bool,
    level: usize,
    in_popup: bool,
    horizontal_root: bool,
    collapsed_root: bool,
}

fn expand_icon_rotation(direction: PopupDirection, is_open: bool) -> f32 {
    if !is_open {
        return 0.;
    }
    match direction {
        // 向下箭头展开时向上翻转 180°。
        PopupDirection::Below => 180.,
        // 向右箭头展开时向下翻转 90°。
        PopupDirection::Right => 90.,
    }
}

fn render_default_expand_icon(direction: PopupDirection, is_open: bool) -> AnyElement {
    let rotation = expand_icon_rotation(direction, is_open);
    let icon: AnyElement = match direction {
        PopupDirection::Below => DownOutlined::new().rotate(rotation).into_any_element(),
        PopupDirection::Right => RightOutlined::new().rotate(rotation).into_any_element(),
    };
    div()
        .flex()
        .items_center()
        .justify_center()
        .child(icon)
        .into_any_element()
}

fn render_expand_icon(
    ctx: &MenuContext,
    direction: PopupDirection,
    is_open: bool,
) -> Option<AnyElement> {
    match &ctx.expand_icon {
        MenuExpandIconSlot::Default => Some(render_default_expand_icon(direction, is_open)),
        MenuExpandIconSlot::Hidden => None,
        MenuExpandIconSlot::Custom(factory) => Some(factory()),
    }
}

fn build_menu_row(parts: RowParts, ctx: &MenuContext) -> Stateful<Div> {
    let t = &ctx.token;
    let ct = &ctx.component_token;
    let dark = ctx.is_dark();
    let horizontal_root = parts.horizontal_root;
    let collapsed_root = parts.collapsed_root;

    let normal_color = if dark {
        ct.dark_item_color
    } else {
        ct.item_color
    }
    .to_hsla();
    let hover_color = if dark {
        ct.dark_item_hover_color
    } else {
        ct.item_hover_color
    }
    .to_hsla();
    let selected_color = if horizontal_root && !dark {
        ct.horizontal_item_selected_color
    } else if dark {
        ct.dark_item_selected_color
    } else {
        ct.item_selected_color
    }
    .to_hsla();
    let hover_bg = if horizontal_root {
        if dark {
            ct.dark_item_hover_bg
        } else {
            ct.horizontal_item_hover_bg
        }
    } else if dark {
        ct.dark_item_hover_bg
    } else {
        ct.item_hover_bg
    }
    .to_hsla();
    let selected_bg = if horizontal_root {
        if dark {
            ct.dark_item_selected_bg
        } else {
            ct.horizontal_item_selected_bg
        }
    } else if dark {
        ct.dark_item_selected_bg
    } else {
        ct.item_selected_bg
    }
    .to_hsla();
    let selected_hover_bg = if horizontal_root {
        selected_bg
    } else if dark {
        t.map.color_primary_hover.to_hsla()
    } else {
        t.alias.control_item_bg_active_hover.to_hsla()
    };
    let disabled_color = t.alias.color_text_disabled.to_hsla();
    let disabled_selected_bg = ct.item_active_bg_disabled.to_hsla();
    let danger_color = t.map.color_error_text.to_hsla();
    let danger_hover_color = t.map.color_error_text_hover.to_hsla();
    let secondary_color = t.map.color_text_secondary.to_hsla();

    let text_color = if parts.disabled {
        disabled_color
    } else if parts.danger {
        danger_color
    } else if parts.selected {
        selected_color
    } else {
        normal_color
    };

    let (height, margin_x, margin_y, padding_left, padding_right, radius) = if horizontal_root {
        let padding = ct.horizontal_item_padding;
        let margin = ct.horizontal_item_margin;
        (
            ct.horizontal_item_height as f32,
            margin.left as f32,
            margin.top as f32,
            padding.left as f32,
            padding.right as f32,
            ct.horizontal_item_border_radius as f32,
        )
    } else if collapsed_root {
        (
            ct.item_height as f32,
            ct.item_margin_inline as f32,
            ct.item_margin_block as f32,
            0.,
            0.,
            ct.item_border_radius as f32,
        )
    } else {
        let indent = if ctx.mode == MenuMode::Inline && !parts.in_popup {
            parts.level as f64 * ctx.inline_indent
        } else {
            0.
        };
        (
            ct.item_height as f32,
            ct.item_margin_inline as f32,
            ct.item_margin_block as f32,
            (ct.item_padding_inline + indent) as f32,
            ct.item_padding_inline as f32,
            if parts.in_popup {
                ct.sub_menu_item_border_radius as f32
            } else {
                ct.item_border_radius as f32
            },
        )
    };

    let icon_px = if collapsed_root {
        ct.collapsed_icon_size as f32
    } else {
        ct.icon_size as f32
    };
    let icon_gap = if collapsed_root {
        ct.collapsed_margin_inline_end as f32
    } else {
        ct.icon_margin_inline_end as f32
    };

    let is_selected = parts.selected;
    let is_disabled = parts.disabled;
    let is_danger = parts.danger;
    let label_el = render_label(parts.label);
    let extra_el = render_label(parts.extra);

    let mut row = div()
        .id(parts.row_id)
        .relative()
        .flex()
        .items_center()
        .h(px(height))
        .mx(px(margin_x))
        .my(px(margin_y))
        .pl(px(padding_left))
        .pr(px(padding_right))
        .rounded(px(radius))
        .text_size(px(t.map.font_size as f32))
        .line_height(relative(t.map.line_height as f32))
        .text_color(text_color);

    if parts.selected {
        row = row.bg(if parts.disabled {
            disabled_selected_bg
        } else {
            selected_bg
        });
    }

    if collapsed_root {
        row = row.justify_center();
        if let Some(icon) = parts.icon {
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .text_size(px(icon_px))
                    .child(icon),
            );
        } else if let Some(label_el) = label_el {
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(label_el),
            );
        }
        return row;
    }

    let gap = t.alias.margin_xs as f32;

    let (arrow_start, arrow_end) = if parts.arrow_start {
        (parts.arrow, None)
    } else {
        (None, parts.arrow)
    };

    if let Some(arrow) = arrow_start {
        row = row.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .mr(px(gap))
                .text_size(px(icon_px))
                .child(arrow),
        );
    }
    if let Some(icon) = parts.icon {
        row = row.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .mr(px(icon_gap))
                .text_size(px(icon_px))
                .child(icon),
        );
    }
    if let Some(label_el) = label_el {
        row = row.child(
            div()
                .flex()
                .items_center()
                .flex_1()
                .min_w(px(0.))
                .overflow_hidden()
                .whitespace_nowrap()
                .child(label_el),
        );
    } else {
        row = row.child(div().flex_1().min_w(px(0.)));
    }

    if let Some(extra_el) = extra_el {
        let extra_color = if parts.disabled {
            disabled_color
        } else if parts.danger {
            danger_color
        } else {
            secondary_color
        };
        row = row.child(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .ml(px(gap))
                .text_size(px(t.map.font_size as f32))
                .text_color(extra_color)
                .child(extra_el),
        );
    }
    if let Some(arrow) = arrow_end {
        row = row.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .ml(px(gap))
                .text_size(px(icon_px))
                .child(arrow),
        );
    }

    if horizontal_root && parts.active_bar {
        row = row.child(
            div()
                .absolute()
                .bottom(px(0.))
                .left(px(padding_left))
                .right(px(padding_right))
                .h(px(ct.active_bar_width as f32))
                .bg(ct.active_bar_color.to_hsla()),
        );
    }

    if is_disabled {
        row = row.cursor_not_allowed();
    } else {
        let hover_style = move |style: StyleRefinement| {
            let style = style.bg(if is_selected {
                selected_hover_bg
            } else {
                hover_bg
            });
            if is_danger {
                style.text_color(danger_hover_color)
            } else if is_selected {
                style.text_color(selected_color)
            } else {
                style.text_color(hover_color)
            }
        };
        row = row.cursor_pointer().hover(hover_style);
    }

    row
}

fn render_divider(ctx: &MenuContext) -> AnyElement {
    let t = &ctx.token;
    div()
        .h(px(1.))
        .mx(px(ctx.component_token.item_margin_inline as f32))
        .my(px(ctx.component_token.item_margin_block as f32))
        .bg(t.alias.color_split.to_hsla())
        .into_any_element()
}

fn build_popup_panel(
    children: Vec<MenuItem>,
    panel_path: Vec<SharedString>,
    ctx: &MenuContext,
    direction: PopupDirection,
    align: Option<PopupAlignRender>,
) -> AnyElement {
    let t = &ctx.token;
    let ct = &ctx.component_token;
    let dark = ctx.is_dark();
    let panel_bg = if dark {
        ct.dark_popup_bg
    } else {
        ct.popup_bg
    }
    .to_hsla();
    let panel_border = if dark {
        t.alias.color_split
    } else {
        t.map.color_border_secondary
    }
    .to_hsla();
    let panel_text = if dark {
        ct.dark_item_color
    } else {
        ct.item_color
    }
    .to_hsla();

    let rows = render_menu_items(children, &panel_path, 0, true, ctx);

    let shadows: Vec<gpui::BoxShadow> = t
        .alias
        .box_shadow_secondary
        .0
        .iter()
        .map(|s| gpui::BoxShadow {
            color: s.color.to_hsla(),
            offset: gpui::point(px(s.x as f32), px(s.y as f32)),
            blur_radius: px(s.blur as f32),
            spread_radius: px(s.spread as f32),
            inset: s.inset,
        })
        .collect();

    let mut panel = div()
        .flex()
        .flex_col()
        .min_w(px(ct.dropdown_width as f32))
        .py(px(ct.item_margin_block as f32))
        .rounded(px(t.map.border_radius_lg as f32))
        .bg(panel_bg)
        .border_1()
        .border_color(panel_border)
        .text_size(px(t.map.font_size as f32))
        .line_height(relative(t.map.line_height as f32))
        .text_color(panel_text)
        .children(rows);
    if !shadows.is_empty() {
        panel = panel.shadow(shadows);
    }

    let wrapper_id = SharedString::from(format!(
        "menu-popup-wrapper-{}-{}",
        ctx.runtime.instance_id,
        panel_path
            .iter()
            .map(|part| part.as_ref())
            .collect::<Vec<_>>()
            .join("-")
    ));

    let (pad_left, pad_top, pad_bottom, opacity) = match direction {
        PopupDirection::Below => (
            ctx.popup_offset.horizontal.max(0.) as f32,
            ctx.popup_offset.vertical.max(0.) as f32,
            0.,
            1.,
        ),
        PopupDirection::Right => {
            let (padding_top, padding_bottom, ready) = match &align {
                Some(align) => (align.padding_top, align.padding_bottom, align.ready),
                None => (0., 0., true),
            };
            let horizontal = ctx.popup_offset.horizontal.max(0.) as f32;
            let vertical = ctx.popup_offset.vertical as f32;
            let (offset_top, offset_bottom) = if vertical >= 0. {
                (vertical * 2., 0.)
            } else {
                (0., -vertical * 2.)
            };
            (
                horizontal,
                padding_top + offset_top,
                padding_bottom + offset_bottom,
                if ready { 1. } else { 0. },
            )
        }
    };

    let mut inner = div().id(wrapper_id).flex().flex_col().child(panel);

    if ctx.trigger_sub_menu_action == MenuTriggerSubMenuAction::Hover {
        let runtime = ctx.runtime.clone();
        let hover_key = panel_path.last().cloned().unwrap_or_default();
        inner = inner.on_hover(move |hovered, window, cx| {
            handle_submenu_panel_hover(&runtime, &hover_key, *hovered, window, cx);
        });
    }

    let mut wrapper = div()
        .flex()
        .flex_col()
        .pl(px(pad_left))
        .pt(px(pad_top))
        .pb(px(pad_bottom))
        .opacity(opacity)
        .child(inner);

    if let Some(align) = align
        && direction == PopupDirection::Right
    {
        let runtime = ctx.runtime.clone();
        let align_key = align.align_key.clone();
        let trigger_height = align.trigger_height;
        wrapper = wrapper.on_children_prepainted(move |bounds, _window, cx| {
            let Some(child) = bounds.first() else {
                return;
            };
            let menu_height = f32::from(child.size.height);
            if !menu_height.is_finite() || menu_height <= 0. {
                return;
            }
            let (target_top, target_bottom) =
                side_alignment_padding(menu_height, trigger_height);
            let changed = {
                let global = cx.default_global::<MenuGlobalState>();
                let state = global.instances.entry(runtime.instance_id).or_default();
                let align = state.popup_alignments.entry(align_key.clone()).or_default();
                let changed = !align.ready
                    || (align.padding_top - target_top).abs() > 0.5
                    || (align.padding_bottom - target_bottom).abs() > 0.5;
                if changed {
                    align.padding_top = target_top;
                    align.padding_bottom = target_bottom;
                    align.ready = true;
                }
                changed
            };
            if changed {
                cx.refresh_windows();
            }
        });
    }

    wrapper.into_any_element()
}

fn render_menu_items(
    items: Vec<MenuItem>,
    parent_path: &[SharedString],
    level: usize,
    in_popup: bool,
    ctx: &MenuContext,
) -> Vec<AnyElement> {
    let mut rendered = Vec::with_capacity(items.len());
    for (index, item) in items.into_iter().enumerate() {
        let key = item
            .key
            .clone()
            .unwrap_or_else(|| fallback_key(parent_path, index));
        let key_text = path_string(parent_path, &key);
        let key_path = compute_key_path(parent_path, &key);

        let MenuItem {
            key: _,
            item_type,
            label,
            icon,
            extra,
            danger,
            disabled,
            children,
            title: _,
            on_click,
            on_title_click,
        } = item;

        match item_type {
            MenuItemType::Divider => {
                rendered.push(render_divider(ctx));
            }
            MenuItemType::Group => {
                let ct = &ctx.component_token;
                let group_color = if ctx.is_dark() {
                    ct.dark_group_title_color
                } else {
                    ct.group_title_color
                }
                .to_hsla();
                let padding = ct.group_title_padding;
                let mut group = div().flex().flex_col();
                if let Some(group_label) = render_label(label) {
                    group = group.child(
                        div()
                            .pl(px(padding.left as f32))
                            .pr(px(padding.right as f32))
                            .pt(px(padding.top as f32))
                            .pb(px(padding.bottom as f32))
                            .text_size(px(ct.group_title_font_size as f32))
                            .line_height(relative(ct.group_title_line_height as f32))
                            .text_color(group_color)
                            .child(group_label),
                    );
                }
                let inner = render_menu_items(children, parent_path, level, in_popup, ctx);
                group = group.children(inner);
                rendered.push(group.into_any_element());
            }
            MenuItemType::Item => {
                let horizontal_root = !in_popup && ctx.mode == MenuMode::Horizontal;
                let collapsed_root =
                    !in_popup && ctx.mode == MenuMode::Inline && ctx.inline_collapsed;
                let selected = ctx.selected_keys.iter().any(|item| item == &key);
                let row_id = SharedString::from(format!(
                    "menu-item-{}-{}-{}",
                    ctx.runtime.instance_id,
                    key_text,
                    hash_str(&key_text)
                ));
                let mut row = build_menu_row(
                    RowParts {
                        row_id,
                        label,
                        icon,
                        extra,
                        arrow: None,
                        arrow_start: false,
                        danger,
                        disabled,
                        selected,
                        active_bar: horizontal_root && selected,
                        level,
                        in_popup,
                        horizontal_root,
                        collapsed_root,
                    },
                    ctx,
                );
                if !disabled {
                    let runtime = ctx.runtime.clone();
                    let selectable = ctx.selectable;
                    let multiple = ctx.multiple;
                    let close_popups = !ctx.is_inline_expanded_mode();
                    let click_key = key.clone();
                    let click_path = key_path.clone();
                    row = row.on_click(move |_event, window, cx| {
                        handle_leaf_click(
                            &runtime,
                            click_key.clone(),
                            click_path.clone(),
                            on_click.clone(),
                            selectable,
                            multiple,
                            close_popups,
                            window,
                            cx,
                        );
                    });
                }
                rendered.push(row.into_any_element());
            }
            MenuItemType::SubMenu => {
                let horizontal_root = !in_popup && ctx.mode == MenuMode::Horizontal;
                let collapsed_root =
                    !in_popup && ctx.mode == MenuMode::Inline && ctx.inline_collapsed;
                let open = ctx.open_keys.iter().any(|item| item == &key);
                let has_selected_child = children
                    .iter()
                    .any(|child| item_has_selected(child, &ctx.selected_keys));
                let selected = horizontal_root && has_selected_child;
                let inline_expanded = ctx.is_inline_expanded_mode() && !in_popup;
                let popup_direction =
                    if !in_popup && (ctx.mode == MenuMode::Horizontal || inline_expanded) {
                        PopupDirection::Below
                    } else {
                        PopupDirection::Right
                    };
                let use_popup = !inline_expanded;

                let arrow = if collapsed_root {
                    None
                } else {
                    render_expand_icon(ctx, popup_direction, open)
                };
                let arrow_start =
                    ctx.expand_icon_position == MenuExpandIconPosition::Start && !collapsed_root;
                let row_id = SharedString::from(format!(
                    "menu-submenu-{}-{}-{}",
                    ctx.runtime.instance_id,
                    key_text,
                    hash_str(&key_text)
                ));
                let mut row = build_menu_row(
                    RowParts {
                        row_id,
                        label,
                        icon,
                        extra,
                        arrow,
                        arrow_start,
                        danger,
                        disabled,
                        selected,
                        active_bar: horizontal_root && (selected || has_selected_child),
                        level,
                        in_popup,
                        horizontal_root,
                        collapsed_root,
                    },
                    ctx,
                );

                let click_toggle = inline_expanded
                    || ctx.trigger_sub_menu_action == MenuTriggerSubMenuAction::Click;

                if !use_popup {
                    if !disabled {
                        let runtime = ctx.runtime.clone();
                        let click_key = key.clone();
                        let click_path = key_path.clone();
                        row = row.on_click(move |_event, window, cx| {
                            handle_submenu_title_click(
                                &runtime,
                                click_key.clone(),
                                click_path.clone(),
                                on_title_click.clone(),
                                true,
                                window,
                                cx,
                            );
                        });
                    }
                    let mut submenu = div().flex().flex_col().child(row);
                    if open {
                        let mut child_path = parent_path.to_vec();
                        child_path.push(key.clone());
                        let sub_bg = if ctx.is_dark() {
                            ctx.component_token.dark_sub_menu_item_bg
                        } else {
                            ctx.component_token.sub_menu_item_bg
                        }
                        .to_hsla();
                        let child_rows =
                            render_menu_items(children, &child_path, level + 1, false, ctx);
                        submenu = submenu.child(
                            div()
                                .flex()
                                .flex_col()
                                .bg(sub_bg)
                                .children(child_rows),
                        );
                    }
                    rendered.push(submenu.into_any_element());
                    continue;
                }

                // 弹出模式：标题行作为 Popover 触发器，内容面板为子菜单项。
                if !disabled {
                    let runtime = ctx.runtime.clone();
                    let click_key = key.clone();
                    let click_path = key_path.clone();
                    row = row.on_mouse_down(MouseButton::Left, move |_event, window, cx| {
                        cx.stop_propagation();
                        handle_submenu_title_click(
                            &runtime,
                            click_key.clone(),
                            click_path.clone(),
                            on_title_click.clone(),
                            click_toggle,
                            window,
                            cx,
                        );
                    });

                    if ctx.trigger_sub_menu_action == MenuTriggerSubMenuAction::Hover {
                        let runtime = ctx.runtime.clone();
                        let hover_key = key.clone();
                        row = row.on_hover(move |hovered, window, cx| {
                            handle_submenu_trigger_hover(
                                &runtime,
                                &hover_key,
                                *hovered,
                                window,
                                cx,
                            );
                        });
                    }
                } else {
                    row = row.on_mouse_down(MouseButton::Left, move |_event, _window, cx| {
                        cx.stop_propagation();
                    });
                }

                let mut child_path = parent_path.to_vec();
                child_path.push(key.clone());
                let popover_id = ElementId::named_usize(
                    SharedString::from(format!("menu-submenu-popover-{}", ctx.runtime.instance_id)),
                    hash_str(&key_text),
                );
                let align_key = SharedString::from(format!(
                    "menu-popup-align-{}-{}",
                    ctx.runtime.instance_id, key_text
                ));
                let trigger_height = ctx.component_token.item_height as f32;
                let anchor = match popup_direction {
                    PopupDirection::Below => GpuiAnchor::TopLeft,
                    PopupDirection::Right => GpuiAnchor::LeftCenter,
                };
                let content_ctx = ctx.clone();
                let content_path = child_path;
                let content_key = align_key.clone();
                let content_direction = popup_direction;
                let needs_align = popup_direction == PopupDirection::Right;
                let runtime_for_popover = ctx.runtime.clone();
                let runtime_open_change = ctx.runtime.clone();
                let open_key = key.clone();
                let popover = Popover::new(popover_id)
                    .anchor(anchor)
                    .offset(px(0.))
                    .open(open)
                    .on_open_change(move |open, window, cx| {
                        if !*open {
                            set_submenu_open(
                                &runtime_open_change,
                                &open_key,
                                false,
                                window,
                                cx,
                            );
                        }
                    })
                    .trigger_with(move |_is_open, _window, _cx| row.into_any_element())
                    .content(move |_state: &mut PopoverState, _window, cx| {
                        let align = if needs_align {
                            let global = cx.default_global::<MenuGlobalState>();
                            let state = global
                                .instances
                                .get(&runtime_for_popover.instance_id)
                                .and_then(|state| state.popup_alignments.get(&content_key));
                            Some(PopupAlignRender {
                                align_key: content_key.clone(),
                                trigger_height,
                                padding_top: state.map(|s| s.padding_top).unwrap_or(0.),
                                padding_bottom: state.map(|s| s.padding_bottom).unwrap_or(0.),
                                ready: state.map(|s| s.ready).unwrap_or(false),
                            })
                        } else {
                            None
                        };
                        build_popup_panel(
                            children,
                            content_path.clone(),
                            &content_ctx,
                            content_direction,
                            align,
                        )
                    });
                rendered.push(popover.into_any_element());
            }
        }
    }
    rendered
}

// ======================================================================
// ==                         Menu 组件                                ==
// ======================================================================

/// antd Menu 导航菜单。用法：
/// ```ignore
/// Menu::new()
///     .mode(MenuMode::Inline)
///     .items([
///         MenuItem::new("1", "Option 1"),
///         MenuItem::submenu("sub", "Navigation", [
///             MenuItem::new("sub-1", "Option 1"),
///         ]),
///     ])
///     .on_select(|event, _, _| println!("{}", event.key))
/// ```
#[derive(IntoElement)]
pub struct Menu {
    items: Vec<MenuItem>,
    mode: MenuMode,
    menu_theme: MenuTheme,
    inline_collapsed: bool,
    inline_indent: f64,
    selected_keys: Option<Vec<SharedString>>,
    default_selected_keys: Vec<SharedString>,
    open_keys: Option<Vec<SharedString>>,
    default_open_keys: Vec<SharedString>,
    multiple: bool,
    selectable: bool,
    trigger_sub_menu_action: MenuTriggerSubMenuAction,
    sub_menu_open_delay: f64,
    sub_menu_close_delay: f64,
    force_sub_menu_render: bool,
    expand_icon: MenuExpandIconSlot,
    expand_icon_position: MenuExpandIconPosition,
    collapsed_width: Option<f64>,
    popup_offset: MenuPopupOffset,
    on_select: Option<MenuSelectCallback>,
    on_deselect: Option<MenuSelectCallback>,
    on_click: Option<MenuClickCallback>,
    on_open_change: Option<MenuOpenChangeCallback>,
    theme: Option<Arc<GlobalToken>>,
    component_token: Option<MenuToken>,
    style: StyleRefinement,
    instance_key: Option<usize>,
    caller: &'static Location<'static>,
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

impl Menu {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            mode: MenuMode::Vertical,
            menu_theme: MenuTheme::Light,
            inline_collapsed: false,
            inline_indent: 24.,
            selected_keys: None,
            default_selected_keys: Vec::new(),
            open_keys: None,
            default_open_keys: Vec::new(),
            multiple: false,
            selectable: true,
            trigger_sub_menu_action: MenuTriggerSubMenuAction::Hover,
            sub_menu_open_delay: 0.,
            sub_menu_close_delay: 0.1,
            force_sub_menu_render: false,
            expand_icon: MenuExpandIconSlot::Default,
            expand_icon_position: MenuExpandIconPosition::End,
            collapsed_width: None,
            popup_offset: MenuPopupOffset::default(),
            on_select: None,
            on_deselect: None,
            on_click: None,
            on_open_change: None,
            theme: None,
            component_token: None,
            style: StyleRefinement::default(),
            instance_key: None,
            caller: Location::caller(),
        }
    }

    /// 使用菜单项列表创建 Menu。
    #[track_caller]
    pub fn with_items(items: impl IntoIterator<Item = MenuItem>) -> Self {
        Self::new().items(items)
    }

    pub fn item(mut self, item: MenuItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn mode(mut self, mode: MenuMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn vertical(self) -> Self {
        self.mode(MenuMode::Vertical)
    }

    pub fn horizontal(self) -> Self {
        self.mode(MenuMode::Horizontal)
    }

    pub fn inline(self) -> Self {
        self.mode(MenuMode::Inline)
    }

    /// 菜单主题（light / dark，对齐 antd `theme`；全局 Token 句柄使用 [`Menu::theme`]）。
    pub fn theme_mode(mut self, theme: MenuTheme) -> Self {
        self.menu_theme = theme;
        self
    }

    pub fn light_theme(self) -> Self {
        self.theme_mode(MenuTheme::Light)
    }

    pub fn dark_theme(self) -> Self {
        self.theme_mode(MenuTheme::Dark)
    }

    pub fn inline_collapsed(mut self, collapsed: bool) -> Self {
        self.inline_collapsed = collapsed;
        self
    }

    pub fn inline_indent(mut self, indent: f64) -> Self {
        self.inline_indent = indent;
        self
    }

    /// 受控选中 key（对齐 antd `selectedKeys`）。
    pub fn selected_keys(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.selected_keys = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    /// 非受控初始选中 key（对齐 antd `defaultSelectedKeys`）。
    pub fn default_selected_keys(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_selected_keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// 受控展开子菜单 key（对齐 antd `openKeys`）。
    pub fn open_keys(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.open_keys = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    /// 非受控初始展开子菜单 key（对齐 antd `defaultOpenKeys`）。
    pub fn default_open_keys(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_open_keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// 是否允许多选（对齐 antd `multiple`）。
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// 是否可选中（对齐 antd `selectable`，默认 true）。
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// 子菜单展开触发方式（对齐 antd `triggerSubMenuAction`）。
    pub fn trigger_sub_menu_action(mut self, action: MenuTriggerSubMenuAction) -> Self {
        self.trigger_sub_menu_action = action;
        self
    }

    /// 子菜单展开延迟（秒，对齐 antd `subMenuOpenDelay`）。
    pub fn sub_menu_open_delay(mut self, delay: f64) -> Self {
        self.sub_menu_open_delay = delay;
        self
    }

    /// 子菜单收起延迟（秒，对齐 antd `subMenuCloseDelay`）。
    pub fn sub_menu_close_delay(mut self, delay: f64) -> Self {
        self.sub_menu_close_delay = delay;
        self
    }

    /// 强制渲染子菜单内容（对齐 antd `forceSubMenuRender`）。
    ///
    /// GPUI 的 Popover 在关闭时不会构建内容，因此当前仅保留该配置项以兼容
    /// antd API；内嵌（inline）展开状态始终按需渲染子项。
    pub fn force_sub_menu_render(mut self, force: bool) -> Self {
        self.force_sub_menu_render = force;
        self
    }

    /// 设置展开图标槽位。
    pub fn expand_icon(mut self, icon: MenuExpandIconSlot) -> Self {
        self.expand_icon = icon;
        self
    }

    /// 使用自定义图标工厂（每个子菜单调用一次）。
    pub fn expand_icon_with<E, F>(mut self, factory: F) -> Self
    where
        E: IntoElement + 'static,
        F: Fn() -> E + 'static,
    {
        self.expand_icon = MenuExpandIconSlot::Custom(Rc::new(move || factory().into_any_element()));
        self
    }

    /// 隐藏展开图标（对应 `expandIcon={null}`）。
    pub fn hide_expand_icon(mut self) -> Self {
        self.expand_icon = MenuExpandIconSlot::Hidden;
        self
    }

    /// 展开图标位置（start / end）。
    pub fn expand_icon_position(mut self, position: MenuExpandIconPosition) -> Self {
        self.expand_icon_position = position;
        self
    }

    /// 折叠时菜单宽度（px，默认取组件 Token `collapsedWidth`）。
    pub fn collapsed_width(mut self, width: f64) -> Self {
        self.collapsed_width = Some(width);
        self
    }

    /// 子菜单弹出偏移（对齐 antd `popupOffset`）。
    pub fn popup_offset(mut self, offset: impl Into<MenuPopupOffset>) -> Self {
        self.popup_offset = offset.into();
        self
    }

    pub fn on_select(
        mut self,
        callback: impl Fn(&MenuSelectEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(callback));
        self
    }

    pub fn on_deselect(
        mut self,
        callback: impl Fn(&MenuSelectEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_deselect = Some(Rc::new(callback));
        self
    }

    pub fn on_click(
        mut self,
        callback: impl Fn(&MenuClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(callback));
        self
    }

    pub fn on_open_change(
        mut self,
        callback: impl Fn(&MenuOpenChangeEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(callback));
        self
    }

    /// 指定全局主题 token。
    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }

    /// 直接覆盖组件级 Token。
    pub fn component_token(mut self, token: MenuToken) -> Self {
        self.component_token = Some(token);
        self
    }

    /// 同一调用点创建多个 Menu 时用于区分状态 id。
    pub fn instance_key(mut self, key: impl Hash) -> Self {
        let mut hasher = std::hash::DefaultHasher::new();
        key.hash(&mut hasher);
        self.instance_key = Some(hasher.finish() as usize);
        self
    }
}

impl Styled for Menu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Menu {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Menu {
            items,
            mode,
            menu_theme,
            inline_collapsed,
            inline_indent,
            selected_keys: selected_prop,
            default_selected_keys,
            open_keys: open_prop,
            default_open_keys,
            multiple,
            selectable,
            trigger_sub_menu_action,
            sub_menu_open_delay,
            sub_menu_close_delay,
            force_sub_menu_render: _,
            expand_icon,
            expand_icon_position,
            collapsed_width,
            popup_offset,
            on_select,
            on_deselect,
            on_click,
            on_open_change,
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
        let mut component_token =
            component_token.unwrap_or_else(|| token.menu_token(&config));
        if let Some(width) = collapsed_width {
            component_token.collapsed_width = width;
        }
        let instance_id = menu_instance_id(caller, instance_key);

        let runtime = MenuRuntime::new(
            instance_id,
            on_select,
            on_deselect,
            on_click,
            on_open_change,
            sub_menu_open_delay,
            sub_menu_close_delay,
        );

        let (selected_keys, open_keys) = {
            let global = cx.default_global::<MenuGlobalState>();
            let state = global.instances.entry(instance_id).or_default();
            if !state.initialized {
                state.initialized = true;
                state.selected_keys = default_selected_keys;
                state.open_keys = default_open_keys;
            }
            if let Some(selected) = selected_prop {
                state.selected_keys = selected;
            }
            if let Some(open) = open_prop {
                state.open_keys = open;
            }
            (state.selected_keys.clone(), state.open_keys.clone())
        };

        let ctx = MenuContext {
            token: token.clone(),
            component_token: component_token.clone(),
            runtime,
            mode,
            menu_theme,
            selected_keys,
            open_keys,
            inline_collapsed,
            inline_indent,
            multiple,
            selectable,
            trigger_sub_menu_action,
            expand_icon,
            expand_icon_position,
            popup_offset,
        };

        let dark = menu_theme == MenuTheme::Dark;
        let horizontal = mode == MenuMode::Horizontal;
        let collapsed_root = mode == MenuMode::Inline && inline_collapsed;
        let root_bg = if dark {
            component_token.dark_item_bg
        } else {
            component_token.item_bg
        }
        .to_hsla();
        let root_text = if dark {
            component_token.dark_item_color
        } else {
            component_token.item_color
        }
        .to_hsla();

        let mut root = div()
            .flex()
            .min_w(px(0.))
            .bg(root_bg)
            .text_size(px(token.map.font_size as f32))
            .line_height(relative(token.map.line_height as f32))
            .text_color(root_text);

        if horizontal {
            root = root
                .flex_row()
                .items_center()
                .w_full()
                .h(px(component_token.horizontal_line_height as f32))
                .border_b_1()
                .border_color(token.alias.color_split.to_hsla());
        } else {
            root = root.flex_col().w_full();
            if collapsed_root {
                root = root.w(px(component_token.collapsed_width as f32));
            }
        }

        let rows = render_menu_items(items, &[], 0, false, &ctx);
        root = root.children(rows).refine_style(&style);
        root.into_any_element()
    }
}

// ======================================================================
// ==                            测试                                  ==
// ======================================================================

#[cfg(test)]
mod tests {
    use antd_icons::AppstoreOutlined;

    use super::*;
    use crate::theme::{ComponentTheme, MenuTokenPatch, ThemeConfig};

    #[test]
    fn mode_theme_and_trigger_conversions() {
        assert_eq!(MenuMode::default(), MenuMode::Vertical);
        assert_eq!(
            "horizontal".parse::<MenuMode>(),
            Ok(MenuMode::Horizontal)
        );
        assert_eq!(MenuMode::Inline.to_string(), "inline");
        assert!("unknown".parse::<MenuMode>().is_err());

        assert_eq!(MenuTheme::default(), MenuTheme::Light);
        assert_eq!("dark".parse::<MenuTheme>(), Ok(MenuTheme::Dark));
        assert_eq!(MenuTheme::Dark.to_string(), "dark");
        assert!("blue".parse::<MenuTheme>().is_err());

        assert_eq!(
            MenuTriggerSubMenuAction::default(),
            MenuTriggerSubMenuAction::Hover
        );
        assert_eq!(MenuTriggerSubMenuAction::Click.as_str(), "click");
        assert_eq!(MenuExpandIconPosition::default(), MenuExpandIconPosition::End);
        assert_eq!(MenuPopupOffset::from(4.), MenuPopupOffset { horizontal: 4., vertical: 0. });
        assert_eq!(
            MenuPopupOffset::from((3., 5.)),
            MenuPopupOffset { horizontal: 3., vertical: 5. }
        );
        assert_eq!(
            MenuPopupOffset::from([7., 9.]),
            MenuPopupOffset { horizontal: 7., vertical: 9. }
        );
    }

    #[test]
    fn expand_icon_rotation_reflects_open_state() {
        assert_eq!(expand_icon_rotation(PopupDirection::Below, false), 0.);
        assert_eq!(expand_icon_rotation(PopupDirection::Below, true), 180.);
        assert_eq!(expand_icon_rotation(PopupDirection::Right, false), 0.);
        assert_eq!(expand_icon_rotation(PopupDirection::Right, true), 90.);
    }

    #[test]
    fn menu_item_builders_and_types() {
        let item = MenuItem::new("key", "Label")
            .icon(AppstoreOutlined)
            .extra("extra")
            .danger(true)
            .disabled(true)
            .title("tooltip")
            .on_click(|_, _, _| {});
        assert_eq!(item.key.as_deref(), Some("key"));
        assert_eq!(item.item_type, MenuItemType::Item);
        assert!(item.icon.is_some());
        assert_eq!(
            item.extra.as_ref().and_then(|extra| match extra {
                MenuLabel::Text(text) => Some(text.as_ref()),
                MenuLabel::Element(_) => None,
            }),
            Some("extra")
        );
        assert!(item.danger);
        assert!(item.disabled);
        assert!(item.on_click.is_some());

        let element_item = MenuItem::element("el", div().child("custom"))
            .label_element(div().child("override"))
            .extra_element(div().child("extra"));
        assert!(matches!(element_item.label, Some(MenuLabel::Element(_))));
        assert!(matches!(element_item.extra, Some(MenuLabel::Element(_))));

        let divider = MenuItem::divider();
        assert_eq!(divider.item_type, MenuItemType::Divider);

        let group = MenuItem::group("Group title")
            .children([MenuItem::new("a", "A")]);
        assert_eq!(group.item_type, MenuItemType::Group);
        assert_eq!(group.children.len(), 1);

        let submenu = MenuItem::submenu(
            "sub",
            "Submenu",
            [MenuItem::new("x", "X")],
        )
        .on_title_click(|_, _, _| {});
        assert_eq!(submenu.item_type, MenuItemType::SubMenu);
        assert_eq!(submenu.children.len(), 1);
        assert!(submenu.on_title_click.is_some());
    }

    #[test]
    fn menu_defaults_and_builders() {
        let menu = Menu::new();
        assert_eq!(menu.mode, MenuMode::Vertical);
        assert_eq!(menu.menu_theme, MenuTheme::Light);
        assert!(!menu.inline_collapsed);
        assert_eq!(menu.inline_indent, 24.);
        assert!(menu.selectable);
        assert!(!menu.multiple);
        assert_eq!(menu.trigger_sub_menu_action, MenuTriggerSubMenuAction::Hover);
        assert_eq!(menu.sub_menu_open_delay, 0.);
        assert_eq!(menu.sub_menu_close_delay, 0.1);
        assert_eq!(menu.expand_icon_position, MenuExpandIconPosition::End);
        assert!(menu.selected_keys.is_none());
        assert!(menu.open_keys.is_none());

        let menu = Menu::with_items([
            MenuItem::new("1", "One"),
            MenuItem::submenu("sub", "Sub", [MenuItem::new("sub-1", "Sub One")]),
        ])
        .item(MenuItem::divider())
        .horizontal()
        .dark_theme()
        .inline_collapsed(true)
        .inline_indent(16.)
        .selected_keys(["1"])
        .default_selected_keys(["2"])
        .open_keys(["sub"])
        .default_open_keys(["sub"])
        .multiple(true)
        .selectable(false)
        .trigger_sub_menu_action(MenuTriggerSubMenuAction::Click)
        .sub_menu_open_delay(0.2)
        .sub_menu_close_delay(0.3)
        .force_sub_menu_render(true)
        .expand_icon_position(MenuExpandIconPosition::Start)
        .collapsed_width(96.)
        .popup_offset((4., 6.))
        .instance_key("menu-1");

        assert_eq!(menu.items.len(), 3);
        assert_eq!(menu.mode, MenuMode::Horizontal);
        assert_eq!(menu.menu_theme, MenuTheme::Dark);
        assert!(menu.inline_collapsed);
        assert_eq!(menu.inline_indent, 16.);
        assert_eq!(menu.selected_keys, Some(vec![SharedString::from("1")]));
        assert_eq!(menu.default_selected_keys, vec![SharedString::from("2")]);
        assert_eq!(menu.open_keys, Some(vec![SharedString::from("sub")]));
        assert_eq!(menu.default_open_keys, vec![SharedString::from("sub")]);
        assert!(menu.multiple);
        assert!(!menu.selectable);
        assert_eq!(menu.sub_menu_open_delay, 0.2);
        assert_eq!(menu.sub_menu_close_delay, 0.3);
        assert!(menu.force_sub_menu_render);
        assert_eq!(menu.expand_icon_position, MenuExpandIconPosition::Start);
        assert_eq!(menu.collapsed_width, Some(96.));
        assert_eq!(menu.popup_offset, MenuPopupOffset { horizontal: 4., vertical: 6. });
        assert!(menu.instance_key.is_some());
    }

    #[test]
    fn key_paths_and_selection_helpers() {
        let path = vec![SharedString::from("sub"), SharedString::from("root")];
        let key = SharedString::from("leaf");
        assert_eq!(
            compute_key_path(&path, &key),
            vec![
                SharedString::from("leaf"),
                SharedString::from("root"),
                SharedString::from("sub"),
            ]
        );

        let a = SharedString::from("a");
        let b = SharedString::from("b");
        let current = vec![a.clone()];
        assert_eq!(
            next_selected_keys(&current, &a, false),
            (vec![a.clone()], None)
        );
        assert_eq!(
            next_selected_keys(&current, &a, true),
            (Vec::new(), Some(false))
        );
        assert_eq!(
            next_selected_keys(&current, &b, false),
            (vec![b.clone()], Some(true))
        );
        assert_eq!(
            next_selected_keys(&current, &b, true),
            (vec![a.clone(), b.clone()], Some(true))
        );
    }

    #[test]
    fn open_keys_helpers() {
        let a = SharedString::from("a");
        let b = SharedString::from("b");
        let current = vec![a.clone()];
        assert_eq!(next_open_keys(&current, &a, true), vec![a.clone()]);
        assert_eq!(next_open_keys(&current, &b, true), vec![a.clone(), b.clone()]);
        assert_eq!(next_open_keys(&current, &a, false), Vec::<SharedString>::new());
        assert_eq!(next_open_keys(&current, &b, false), vec![a.clone()]);
    }

    #[test]
    fn selected_descendant_detection() {
        let selected = vec![SharedString::from("leaf")];
        let submenu = MenuItem::submenu(
            "sub",
            "Sub",
            [
                MenuItem::new("other", "Other"),
                MenuItem::group("Group").children([MenuItem::new("leaf", "Leaf")]),
            ],
        );
        assert!(item_has_selected(&submenu, &selected));
        assert!(!item_has_selected(&MenuItem::new("other", "Other"), &selected));
    }

    #[test]
    fn side_alignment_padding_aligns_child_top() {
        for (menu_height, trigger_height) in [(120., 40.), (20., 40.)] {
            let (pt, pb) = side_alignment_padding(menu_height, trigger_height);
            let container_height = menu_height + pt + pb;
            let menu_top = -container_height / 2. + pt;
            // 容器中心与触发项中心重合，面板顶部应与触发项顶部对齐。
            assert!((menu_top + trigger_height / 2.).abs() < 0.01);
        }
    }

    #[test]
    fn menu_instance_id_is_stable_per_caller_and_key() {
        let a = Menu::new();
        let caller = a.caller;
        assert_eq!(
            menu_instance_id(caller, a.instance_key),
            menu_instance_id(caller, None)
        );
        let keyed = Menu::new().instance_key("other");
        assert_ne!(
            menu_instance_id(caller, a.instance_key),
            menu_instance_id(caller, keyed.instance_key)
        );
        let other_caller = Menu::with_items([MenuItem::new("1", "One")]).caller;
        assert_ne!(
            menu_instance_id(caller, None),
            menu_instance_id(other_caller, None)
        );
    }

    #[test]
    fn menu_token_defaults_patch_and_serde() {
        let config = ThemeConfig::default();
        let token = GlobalToken::resolve(&config);
        let menu = token.menu_token(&config);
        assert_eq!(menu.z_index_popup, 1050.);
        assert_eq!(menu.dropdown_width, 160.);
        assert_eq!(menu.item_color, token.map.color_text);
        assert_eq!(menu.item_bg, token.map.color_bg_container);
        assert_eq!(menu.item_hover_color, token.map.color_primary);
        assert_eq!(menu.item_selected_bg, token.alias.control_item_bg_active);
        assert_eq!(menu.item_height, 40.);
        assert_eq!(menu.item_border_radius, token.map.border_radius_lg);
        assert_eq!(menu.icon_margin_inline_end, token.alias.margin_xs);
        assert_eq!(menu.group_title_color, token.alias.color_text_description);
        assert_eq!(menu.inline_indent, 24.);
        assert_eq!(menu.popup_bg, token.map.color_bg_elevated);
        assert_eq!(menu.active_bar_width, token.map.line_width_bold);
        assert_eq!(menu.dark_item_bg, theme::Rgba::from_bytes(0x00, 0x15, 0x29, 0xff));
        assert_eq!(menu.dark_item_selected_bg, token.map.color_primary);

        let mut config = ThemeConfig::default();
        config.components.insert(
            "Menu".to_string(),
            ComponentTheme {
                menu: Some(MenuTokenPatch {
                    item_height: Some(48.),
                    item_border_radius: Some(12.),
                    inline_indent: Some(16.),
                    dropdown_width: Some(200.),
                    z_index_popup: Some(1300.),
                    ..Default::default()
                }),
                ..Default::default()
            },
        );
        let token = GlobalToken::resolve(&config);
        let menu = token.menu_token(&config);
        assert_eq!(menu.item_height, 48.);
        assert_eq!(menu.item_border_radius, 12.);
        assert_eq!(menu.inline_indent, 16.);
        assert_eq!(menu.dropdown_width, 200.);
        assert_eq!(menu.z_index_popup, 1300.);

        let json = serde_json::to_value(&menu).unwrap();
        assert_eq!(json["itemHeight"], 48.0);
        assert_eq!(json["itemBorderRadius"], 12.0);
        assert_eq!(json["zIndexPopup"], 1300.0);
    }

    #[test]
    fn menu_token_compact_algorithm_and_inherit_component() {
        let mut config = ThemeConfig {
            algorithm: vec![theme::Algorithm::Compact],
            ..Default::default()
        };
        let token = GlobalToken::resolve(&config);
        let menu = token.menu_token(&config);
        assert_eq!(menu.item_height, 40.);
        assert_eq!(menu.item_border_radius, token.map.border_radius_lg);

        config.components.insert(
            "Menu".to_string(),
            ComponentTheme {
                algorithm: theme::ComponentAlgorithm::Inherit,
                patch: theme::TokenPatch {
                    map: theme::MapTokenPatch {
                        color_bg_container: Some(theme::Rgba::from_bytes(1, 2, 3, 0xff)),
                        ..Default::default()
                    },
                    ..Default::default()
                },
                ..Default::default()
            },
        );
        let token = GlobalToken::resolve(&config);
        let menu = token.menu_token(&config);
        assert_eq!(menu.item_bg, theme::Rgba::from_bytes(1, 2, 3, 0xff));
    }
}
