//! antd 风格 Pagination 分页组件。
//!
//! 对齐 antd / rc-pagination：受控与非受控 `current` / `pageSize`、`total`、
//! `pageSizeOptions`、`showSizeChanger`（超过 `totalBoundaryShowSizeChanger` 自动显示）、
//! `showQuickJumper`、`showTotal`、`simple`（含只读模式）、`size`、`align`、
//! `disabled`、`hideOnSinglePage`、`showLessItems`、`showPrevNextJumpers`、
//! `showTitle`、自定义图标、`onChange` / `onShowSizeChange`、组件级 Token 覆盖与
//! `StyleRefinement`。
//!
//! 分页项计算复刻 rc-pagination `Pagination.tsx`；非受控状态与输入框文本保存在
//! `Global` 中，按调用位置 + `instance_key` 区分实例。快速跳转与简易模式输入框
//! 通过 `gpui::base::input::InputState` 实现，事件经轻量只读 View 转发。

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::panic::Location;
use std::rc::Rc;
use std::sync::Arc;

use antd_icons::{
    DoubleLeftOutlined, DoubleRightOutlined, DownOutlined, EllipsisOutlined, LeftOutlined,
    RightOutlined,
};
use gpui::base::input::{InputEditorStyle, InputEvent, InputState};
use gpui::base::{Input, Popover, PopoverState, StyledExt as _};
use gpui::prelude::*;
use gpui::{
    div, px, relative, Anchor as GpuiAnchor, AnyElement, App, Context, Div, ElementId, Entity,
    Global, Hsla, IntoElement, Render, RenderOnce, SharedString, Stateful, StyleRefinement,
    Subscription, Window,
};

use crate::theme::{self, GlobalToken, PaginationToken};

// ======================================================================
// ==                          类型定义                                ==
// ======================================================================

/// 分页尺寸（对齐 antd `size`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PaginationSize {
    #[default]
    Default,
    Small,
}

impl PaginationSize {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Small => "small",
        }
    }

    pub const fn is_small(self) -> bool {
        matches!(self, Self::Small)
    }
}

impl std::fmt::Display for PaginationSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for PaginationSize {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(match value {
            "default" => Self::Default,
            "small" | "mini" => Self::Small,
            _ => return Err(()),
        })
    }
}

/// 分页对齐方式（对齐 antd `align`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaginationAlign {
    Start,
    Center,
    End,
}

impl PaginationAlign {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

impl std::fmt::Display for PaginationAlign {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for PaginationAlign {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(match value {
            "start" => Self::Start,
            "center" => Self::Center,
            "end" => Self::End,
            _ => return Err(()),
        })
    }
}

/// 简易模式配置（对齐 antd `simple` 与 `{ readOnly: true }`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PaginationSimple {
    pub enabled: bool,
    pub read_only: bool,
}

impl PaginationSimple {
    /// 启用可编辑的简易模式。
    pub const fn on() -> Self {
        Self {
            enabled: true,
            read_only: false,
        }
    }

    /// 启用只读简易模式（仅展示当前页 / 总页数）。
    pub const fn read_only() -> Self {
        Self {
            enabled: true,
            read_only: true,
        }
    }
}

impl From<bool> for PaginationSimple {
    fn from(value: bool) -> Self {
        Self {
            enabled: value,
            read_only: false,
        }
    }
}

/// 分页文案（对齐 antd / rc-pagination `locale`，默认 zh_CN）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaginationLocale {
    pub items_per_page: SharedString,
    pub jump_to: SharedString,
    pub jump_to_confirm: SharedString,
    pub page: SharedString,
    pub prev_page: SharedString,
    pub next_page: SharedString,
    pub prev_5: SharedString,
    pub next_5: SharedString,
    pub prev_3: SharedString,
    pub next_3: SharedString,
    pub page_size: SharedString,
}

impl Default for PaginationLocale {
    fn default() -> Self {
        Self {
            items_per_page: SharedString::from("条/页"),
            jump_to: SharedString::from("跳至"),
            jump_to_confirm: SharedString::from("确定"),
            page: SharedString::from("页"),
            prev_page: SharedString::from("上一页"),
            next_page: SharedString::from("下一页"),
            prev_5: SharedString::from("向前 5 页"),
            next_5: SharedString::from("向后 5 页"),
            prev_3: SharedString::from("向前 3 页"),
            next_3: SharedString::from("向后 3 页"),
            page_size: SharedString::from("页码"),
        }
    }
}

type PaginationChangeCallback = Rc<dyn Fn(usize, usize, &mut Window, &mut App) + 'static>;
type PaginationTotalCallback =
    Rc<dyn Fn(usize, (usize, usize), &mut Window, &mut App) -> AnyElement + 'static>;
type PaginationIconFactory = Rc<dyn Fn() -> AnyElement + 'static>;
type PaginationInputHandler =
    Rc<dyn Fn(PaginationInputEvent, &str, &mut Window, &mut App) -> String + 'static>;

struct PaginationIconSlot {
    element: Option<AnyElement>,
    factory: Option<PaginationIconFactory>,
}

impl PaginationIconSlot {
    fn element(element: AnyElement) -> Self {
        Self {
            element: Some(element),
            factory: None,
        }
    }

    fn factory(factory: PaginationIconFactory) -> Self {
        Self {
            element: None,
            factory: Some(factory),
        }
    }

    fn render(mut self) -> Option<AnyElement> {
        if let Some(element) = self.element.take() {
            Some(element)
        } else {
            self.factory.take().map(|factory| factory())
        }
    }
}

// ======================================================================
// ==                        状态与算法                                ==
// ======================================================================

#[derive(Default)]
struct PaginationInstanceState {
    /// 非受控页码。
    current: Option<usize>,
    /// 非受控页容量。
    page_size: Option<usize>,
    /// 简易模式输入框文本。
    simple_text: Option<String>,
    /// 快速跳转输入框文本。
    quick_text: String,
    /// 上一次渲染时的生效页码，用于在页码变化时同步简易模式输入框。
    last_current: Option<usize>,
}

#[derive(Default)]
struct PaginationGlobalState {
    instances: HashMap<usize, PaginationInstanceState>,
}

impl Global for PaginationGlobalState {}

fn pagination_instance_id(caller: &'static Location<'static>, key: Option<usize>) -> usize {
    let mut hasher = std::hash::DefaultHasher::new();
    caller.file().hash(&mut hasher);
    caller.line().hash(&mut hasher);
    caller.column().hash(&mut hasher);
    key.hash(&mut hasher);
    hasher.finish() as usize
}

/// rc-pagination `calculatePage`：按页容量计算总页数（`total = 0` 时返回 0）。
fn calculate_page(page_size: usize, total: usize) -> usize {
    let page_size = page_size.max(1);
    if total == 0 {
        0
    } else {
        (total - 1) / page_size + 1
    }
}

/// rc-pagination `useMergedState` 的 `postState`：
/// `Math.max(1, Math.min(c, calculatePage(undefined, pageSize, total)))`。
fn clamp_current(current: usize, all_pages: usize) -> usize {
    current.min(all_pages).max(1)
}

/// 简易模式 / 分页输入框的 `getValidValue`。
fn get_valid_input_value(input: &str, all_pages: usize, previous: &str) -> String {
    if input.is_empty() {
        return String::new();
    }
    let parsed = if input.trim().is_empty() {
        Some(0.0)
    } else {
        input.trim().parse::<f64>().ok().filter(|v| v.is_finite())
    };
    match parsed {
        None => previous.to_string(),
        Some(v) => {
            if v >= all_pages as f64 {
                all_pages.to_string()
            } else if v.fract() == 0.0 && v.abs() < (i64::MAX as f64) {
                (v as i64).to_string()
            } else {
                v.to_string()
            }
        }
    }
}

/// 快速跳转输入框的 `getValidValue`。
fn parse_quick_number(input: &str) -> Option<f64> {
    if input.is_empty() {
        return None;
    }
    if input.trim().is_empty() {
        return Some(0.0);
    }
    input
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

/// 单个分页项（复刻 rc-pagination `Pagination.tsx` 的 pagerList 生成结果）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PaginationPagerItem {
    Page { page: usize, active: bool },
    DisabledPage { page: usize },
    JumpPrev { target: usize },
    JumpNext { target: usize },
}

fn build_pager_items(
    current: usize,
    all_pages: usize,
    show_less_items: bool,
    show_prev_next_jumpers: bool,
) -> Vec<PaginationPagerItem> {
    let page_buffer_size = if show_less_items { 1 } else { 2 };
    let mut pager_list = Vec::new();

    if all_pages <= 3 + page_buffer_size * 2 {
        if all_pages == 0 {
            pager_list.push(PaginationPagerItem::DisabledPage { page: 1 });
        }
        for page in 1..=all_pages {
            pager_list.push(PaginationPagerItem::Page {
                page,
                active: current == page,
            });
        }
        return pager_list;
    }

    let jump_prev_page = current.saturating_sub(if show_less_items { 3 } else { 5 }).max(1);
    let jump_next_page = (current + if show_less_items { 3 } else { 5 }).min(all_pages);

    let mut left = current.saturating_sub(page_buffer_size).max(1);
    let mut right = (current + page_buffer_size).min(all_pages);
    if current.saturating_sub(1) <= page_buffer_size {
        right = 1 + page_buffer_size * 2;
    }
    if all_pages.saturating_sub(current) <= page_buffer_size {
        left = all_pages.saturating_sub(page_buffer_size * 2);
    }

    let mut pages: Vec<usize> = (left..=right).collect();

    let need_prev_jump = current.saturating_sub(1) >= page_buffer_size * 2 && current != 1 + 2;
    let need_next_jump =
        all_pages.saturating_sub(current) >= page_buffer_size * 2 && current != all_pages - 2;

    if need_prev_jump {
        if show_prev_next_jumpers {
            pager_list.push(PaginationPagerItem::JumpPrev {
                target: jump_prev_page,
            });
        }
    }
    for page in pages.drain(..) {
        pager_list.push(PaginationPagerItem::Page {
            page,
            active: current == page,
        });
    }
    if need_next_jump && show_prev_next_jumpers {
        pager_list.push(PaginationPagerItem::JumpNext {
            target: jump_next_page,
        });
    }

    if left != 1 {
        pager_list.insert(0, PaginationPagerItem::Page { page: 1, active: current == 1 });
    }
    if right != all_pages {
        pager_list.push(PaginationPagerItem::Page {
            page: all_pages,
            active: current == all_pages,
        });
    }

    pager_list
}

/// `getPageSizeOptions`：补入当前页容量并升序去重。
fn normalized_page_size_options(options: Option<&[usize]>, page_size: usize) -> Vec<usize> {
    let default_options = [10usize, 20, 50, 100];
    let base = options.unwrap_or(&default_options);
    let mut values: Vec<usize> = base.to_vec();
    if !values.contains(&page_size) {
        values.push(page_size);
    }
    values.sort_unstable();
    values.dedup();
    values
}

// ======================================================================
// ==                        输入框 View                                ==
// ======================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PaginationInputEvent {
    Change,
    Enter,
    Blur,
}

struct PaginationInputView {
    input: Entity<InputState>,
    handler: Option<PaginationInputHandler>,
    last_foreground: Hsla,
    last_background: Hsla,
    last_caret: Hsla,
    _subscription: Subscription,
}

impl PaginationInputView {
    fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        initial_value: &str,
        editor_style: InputEditorStyle,
        disabled: bool,
        handler: Option<PaginationInputHandler>,
    ) -> Self {
        let initial = initial_value.to_string();
        let snapshot = editor_style.clone();
        let input = cx.new(|cx| {
            let mut state = InputState::new(window, cx);
            state.set_editor_style(editor_style);
            state.set_value(initial, window, cx);
            state.set_disabled(disabled, cx);
            state
        });
        let subscription = cx.subscribe_in(&input, window, |this, input, event: &InputEvent, window, cx| {
            let action = match event {
                InputEvent::Change => PaginationInputEvent::Change,
                InputEvent::PressEnter { .. } => PaginationInputEvent::Enter,
                InputEvent::Blur => PaginationInputEvent::Blur,
                InputEvent::Focus => return,
            };
            let value = input.read(cx).value().to_string();
            let next = if let Some(handler) = this.handler.clone() {
                handler(action, &value, window, cx)
            } else {
                value
            };
            input.update(cx, |state, cx| {
                if state.value().as_ref() != next {
                    state.set_value(next.clone(), window, cx);
                }
            });
            cx.notify();
        });
        Self {
            input,
            handler,
            last_foreground: snapshot.foreground,
            last_background: snapshot.background,
            last_caret: snapshot.caret,
            _subscription: subscription,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn sync(
        &mut self,
        value: String,
        disabled: bool,
        read_only: bool,
        handler: Option<PaginationInputHandler>,
        editor_style: InputEditorStyle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.handler = handler;
        let style_changed = self.last_foreground != editor_style.foreground
            || self.last_background != editor_style.background
            || self.last_caret != editor_style.caret;
        if style_changed {
            self.last_foreground = editor_style.foreground;
            self.last_background = editor_style.background;
            self.last_caret = editor_style.caret;
        }
        let snapshot = editor_style;
        self.input.update(cx, |state, cx| {
            let mut notify = false;
            if style_changed {
                state.set_editor_style(snapshot);
                notify = true;
            }
            if state.value().as_ref() != value {
                state.set_value(value, window, cx);
                notify = true;
            }
            state.set_disabled(disabled, cx);
            state.set_readonly(read_only, cx);
            if notify {
                cx.notify();
            }
        });
    }
}

impl Render for PaginationInputView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        Input::new(&self.input)
    }
}

struct PaginationTooltip {
    text: SharedString,
}

impl Render for PaginationTooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let token = theme::current(cx);
        div()
            .px(px(8.))
            .py(px(6.))
            .rounded(px(6.))
            .text_size(px(token.map.font_size as f32))
            .whitespace_nowrap()
            .bg(token.map.color_bg_spotlight.to_hsla())
            .text_color(token.alias.color_text_light_solid.to_hsla())
            .child(self.text.clone())
    }
}

fn with_tooltip(el: Stateful<Div>, title: Option<SharedString>) -> Stateful<Div> {
    match title {
        Some(text) => el.tooltip(move |_window, cx| -> gpui::AnyView {
            cx.new(|_| PaginationTooltip { text: text.clone() }).into()
        }),
        None => el,
    }
}

// ======================================================================
// ==                        运行时与交互                              ==
// ======================================================================

struct PaginationRuntime {
    instance_id: usize,
    controlled_current: bool,
    controlled_page_size: bool,
    current: usize,
    page_size: usize,
    total: usize,
    all_pages: usize,
    disabled: bool,
    on_change: Option<PaginationChangeCallback>,
    on_show_size_change: Option<PaginationChangeCallback>,
}

fn read_simple_text(instance_id: usize, fallback: usize, cx: &App) -> String {
    cx.try_global::<PaginationGlobalState>()
        .and_then(|global| global.instances.get(&instance_id))
        .and_then(|state| state.simple_text.clone())
        .unwrap_or_else(|| fallback.to_string())
}

fn write_simple_text(instance_id: usize, text: String, cx: &mut App) {
    let global = cx.default_global::<PaginationGlobalState>();
    let state = global.instances.entry(instance_id).or_default();
    state.simple_text = Some(text);
}

fn read_quick_text(instance_id: usize, cx: &App) -> String {
    cx.try_global::<PaginationGlobalState>()
        .and_then(|global| global.instances.get(&instance_id))
        .map(|state| state.quick_text.clone())
        .unwrap_or_default()
}

fn write_quick_text(instance_id: usize, text: String, cx: &mut App) {
    let global = cx.default_global::<PaginationGlobalState>();
    let state = global.instances.entry(instance_id).or_default();
    state.quick_text = text;
}

/// 复刻 rc-pagination `handleChange(page)`，返回新的页码（未发生变化时为 `None`）。
///
/// 支持非整数输入（`1.5` 等会被忽略），并按 `isValid` 规则要求 `total > 0` 且
/// 原始页码不等于当前页码；随后将页码夹紧到 `1..=allPages`。
fn apply_page_change(
    runtime: &PaginationRuntime,
    raw_page: f64,
    window: &mut Window,
    cx: &mut App,
) -> Option<usize> {
    if runtime.disabled || runtime.total == 0 {
        return None;
    }
    if !raw_page.is_finite() || raw_page.fract() != 0.0 {
        return None;
    }
    if raw_page == runtime.current as f64 {
        return None;
    }
    let new_page = if raw_page < 1.0 {
        1
    } else if raw_page > runtime.all_pages as f64 {
        runtime.all_pages
    } else {
        raw_page as usize
    };

    {
        let global = cx.default_global::<PaginationGlobalState>();
        let state = global.instances.entry(runtime.instance_id).or_default();
        if !runtime.controlled_current {
            state.current = Some(new_page);
        }
        state.simple_text = Some(new_page.to_string());
    }

    if let Some(callback) = &runtime.on_change {
        callback(new_page, runtime.page_size, window, cx);
    }
    cx.refresh_windows();
    Some(new_page)
}

/// 复刻 rc-pagination `changePageSize(size)`。
fn apply_page_size_change(
    runtime: &PaginationRuntime,
    size: usize,
    window: &mut Window,
    cx: &mut App,
) {
    if runtime.disabled || size == 0 || size == runtime.page_size {
        return;
    }
    let new_all_pages = calculate_page(size, runtime.total);
    let old_current = runtime.current;
    let next_current = if old_current > new_all_pages && new_all_pages != 0 {
        new_all_pages
    } else {
        old_current
    };

    {
        let global = cx.default_global::<PaginationGlobalState>();
        let state = global.instances.entry(runtime.instance_id).or_default();
        if !runtime.controlled_page_size {
            state.page_size = Some(size);
        }
        if !runtime.controlled_current {
            state.current = Some(next_current);
        }
        state.simple_text = Some(next_current.to_string());
    }

    if let Some(callback) = &runtime.on_show_size_change {
        callback(old_current, size, window, cx);
    }
    if let Some(callback) = &runtime.on_change {
        callback(next_current, size, window, cx);
    }
    cx.refresh_windows();
}

fn make_simple_input_handler(runtime: Rc<PaginationRuntime>) -> PaginationInputHandler {
    Rc::new(move |event, value, window, cx| {
        match event {
            PaginationInputEvent::Change => {
                let previous = read_simple_text(runtime.instance_id, runtime.current, cx);
                let normalized = get_valid_input_value(value, runtime.all_pages, &previous);
                write_simple_text(runtime.instance_id, normalized.clone(), cx);
                normalized
            }
            PaginationInputEvent::Enter | PaginationInputEvent::Blur => {
                let previous = read_simple_text(runtime.instance_id, runtime.current, cx);
                let normalized = get_valid_input_value(value, runtime.all_pages, &previous);
                let page_number = if normalized.is_empty() {
                    0.0
                } else {
                    normalized.parse::<f64>().unwrap_or(0.0)
                };
                match apply_page_change(&runtime, page_number, window, cx) {
                    Some(page) => page.to_string(),
                    None => read_simple_text(runtime.instance_id, runtime.current, cx),
                }
            }
        }
    })
}

fn make_quick_input_handler(runtime: Rc<PaginationRuntime>) -> PaginationInputHandler {
    Rc::new(move |event, value, window, cx| match event {
        PaginationInputEvent::Change => {
            let next = value.to_string();
            write_quick_text(runtime.instance_id, next.clone(), cx);
            next
        }
        PaginationInputEvent::Enter | PaginationInputEvent::Blur => {
            let parsed = parse_quick_number(value);
            write_quick_text(runtime.instance_id, String::new(), cx);
            if let Some(page) = parsed {
                apply_page_change(&runtime, page, window, cx);
            }
            String::new()
        }
    })
}

// ======================================================================
// ==                        渲染辅助                                  ==
// ======================================================================

#[derive(Clone)]
struct PaginationContext {
    token: Arc<GlobalToken>,
    component_token: PaginationToken,
    runtime: Rc<PaginationRuntime>,
    locale: PaginationLocale,
    size: PaginationSize,
    disabled: bool,
    simple: PaginationSimple,
    current: usize,
    page_size: usize,
    total: usize,
}

impl PaginationContext {
    fn item_size(&self) -> f32 {
        if self.size.is_small() {
            self.component_token.item_size_sm as f32
        } else {
            self.component_token.item_size as f32
        }
    }

    fn item_size_sm(&self) -> f32 {
        self.component_token.item_size_sm as f32
    }

    fn margin_end(&self) -> f32 {
        if self.size.is_small() {
            0.
        } else {
            self.token.alias.margin_xs as f32
        }
    }

    fn nav_min_size(&self) -> f32 {
        if self.simple.enabled {
            self.item_size_sm()
        } else {
            self.item_size()
        }
    }

    fn nav_height(&self) -> f32 {
        if self.simple.enabled {
            self.item_size_sm()
        } else {
            self.item_size()
        }
    }

    fn text_color(&self) -> Hsla {
        self.token.map.color_text.to_hsla()
    }

    fn text_disabled(&self) -> Hsla {
        self.token.alias.color_text_disabled.to_hsla()
    }

    fn primary(&self) -> Hsla {
        self.token.map.color_primary.to_hsla()
    }

    fn primary_hover(&self) -> Hsla {
        self.token.map.color_primary_hover.to_hsla()
    }

    fn bg_hover(&self) -> Hsla {
        self.token.alias.color_bg_text_hover.to_hsla()
    }

    fn bg_active(&self) -> Hsla {
        self.token.alias.color_bg_text_active.to_hsla()
    }

    fn border(&self) -> Hsla {
        self.token.map.color_border.to_hsla()
    }

    fn clear_bg(&self) -> Hsla {
        gpui::transparent_black()
    }
}

fn default_icon(icon: impl IntoElement + 'static, size: f32, color: Hsla) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(size))
        .text_color(color)
        .child(icon)
        .into_any_element()
}

fn render_icon_slot(
    slot: Option<PaginationIconSlot>,
    default: impl FnOnce() -> AnyElement,
    size: f32,
    color: Hsla,
) -> AnyElement {
    match slot.and_then(PaginationIconSlot::render) {
        Some(element) => div()
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(size))
            .text_color(color)
            .child(element)
            .into_any_element(),
        None => default(),
    }
}

fn render_nav_button(
    ctx: &PaginationContext,
    key: &'static str,
    disabled: bool,
    icon: AnyElement,
    title: Option<SharedString>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let is_disabled = disabled || ctx.disabled;
    let item_size = ctx.nav_height();
    let min_size = ctx.nav_min_size();
    let radius = ctx.token.seed.border_radius as f32;
    let text_color = if is_disabled {
        ctx.text_disabled()
    } else {
        ctx.text_color()
    };
    let bg_hover = ctx.bg_hover();
    let bg_active = ctx.bg_active();

    let mut el = div()
        .id(SharedString::from(format!(
            "pagination-{}-{key}",
            ctx.runtime.instance_id
        )))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .min_w(px(min_size))
        .h(px(item_size))
        .when(!ctx.size.is_small(), |el| el.mr(px(ctx.margin_end())))
        .rounded(px(radius))
        .text_size(px(ctx.token.map.font_size as f32))
        .text_color(text_color)
        .child(icon);

    if is_disabled {
        el = el.cursor_not_allowed();
    } else {
        el = el
            .cursor_pointer()
            .hover(move |style| style.bg(bg_hover))
            .active(move |style| style.bg(bg_active))
            .on_click(move |_event, window, cx| {
                on_click(window, cx);
            });
    }
    let el = with_tooltip(el, title);
    el.into_any_element()
}

fn render_page_item(ctx: &PaginationContext, page: usize, active: bool, is_disabled: bool) -> AnyElement {
    let ct = &ctx.component_token;
    let item_size = ctx.item_size();
    let radius = ctx.token.seed.border_radius as f32;
    let disabled = ctx.disabled || is_disabled;

    let (bg, border, text) = if disabled {
        if active && !is_disabled {
            (
                ct.item_active_bg_disabled.to_hsla(),
                ctx.border(),
                ct.item_active_color_disabled.to_hsla(),
            )
        } else {
            (ctx.clear_bg(), ctx.clear_bg(), ctx.text_disabled())
        }
    } else if active {
        (
            ct.item_active_bg.to_hsla(),
            ctx.primary(),
            ctx.primary(),
        )
    } else {
        (ct.item_bg.to_hsla(), ctx.clear_bg(), ctx.text_color())
    };

    let bg_hover = ctx.bg_hover();
    let bg_active = ctx.bg_active();
    let primary_hover = ctx.primary_hover();

    let mut el = div()
        .id(SharedString::from(format!(
            "pagination-{}-page-{page}",
            ctx.runtime.instance_id
        )))
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .min_w(px(item_size))
        .h(px(item_size))
        .px(px(ct.padding_inline as f32))
        .when(!ctx.size.is_small(), |el| el.mr(px(ctx.margin_end())))
        .rounded(px(radius))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_size(px(ctx.token.map.font_size as f32))
        .line_height(relative(1.))
        .text_color(text)
        .when(active, |el| {
            el.font_weight(gpui::FontWeight(
                ctx.token.alias.font_weight_strong as f32,
            ))
        })
        .child(SharedString::from(page.to_string()));

    if disabled {
        el = el.cursor_not_allowed();
    } else {
        let runtime = ctx.runtime.clone();
        let style = if active {
            PageHoverStyle::Active {
                border: primary_hover,
                text: primary_hover,
            }
        } else {
            PageHoverStyle::Normal {
                bg: bg_hover,
                active_bg: bg_active,
            }
        };
        el = match style {
            PageHoverStyle::Active { border, text } => el
                .cursor_pointer()
                .hover(move |style| style.border_color(border).text_color(text))
                .on_click(move |_event, window, cx| {
                    apply_page_change(&runtime, page as f64, window, cx);
                }),
            PageHoverStyle::Normal { bg, active_bg } => el
                .cursor_pointer()
                .hover(move |style| style.bg(bg))
                .active(move |style| style.bg(active_bg))
                .on_click(move |event, window, cx| {
                    let _ = event;
                    apply_page_change(&runtime, page as f64, window, cx);
                }),
        };
    }
    let el = with_tooltip(el, Some(SharedString::from(page.to_string())));
    el.into_any_element()
}

enum PageHoverStyle {
    Active { border: Hsla, text: Hsla },
    Normal { bg: Hsla, active_bg: Hsla },
}

fn render_jump_item(
    ctx: &PaginationContext,
    key: &'static str,
    target: usize,
    icon: Option<PaginationIconSlot>,
    title: Option<SharedString>,
) -> AnyElement {
    let item_size = ctx.item_size();
    let radius = ctx.token.seed.border_radius as f32;
    let font_size_sm = ctx.token.map.font_size_sm as f32;
    let disabled = ctx.disabled;
    let group_id = SharedString::from(format!(
        "pagination-{}-{key}-group",
        ctx.runtime.instance_id
    ));
    let ellipsis_id = SharedString::from(format!(
        "pagination-{}-{key}-ellipsis",
        ctx.runtime.instance_id
    ));
    let icon_id = SharedString::from(format!(
        "pagination-{}-{key}-icon",
        ctx.runtime.instance_id
    ));

    let ellipsis = div()
        .id(ellipsis_id)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(font_size_sm))
        .text_color(ctx.text_disabled())
        .opacity(1.)
        .when(!disabled, |el| {
            el.group_hover(group_id.clone(), |style| style.opacity(0.))
        })
        .child(EllipsisOutlined);

    let icon_element = render_icon_slot(
        icon,
        || {
            let icon = if key == "jump-prev" {
                default_icon(
                    DoubleLeftOutlined,
                    font_size_sm,
                    ctx.primary(),
                )
            } else {
                default_icon(
                    DoubleRightOutlined,
                    font_size_sm,
                    ctx.primary(),
                )
            };
            icon
        },
        font_size_sm,
        ctx.primary(),
    );
    let icon_el = div()
        .id(icon_id)
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .bottom_0()
        .flex()
        .items_center()
        .justify_center()
        .opacity(0.)
        .when(!disabled, |el| {
            el.group_hover(group_id.clone(), |style| style.opacity(1.))
        })
        .child(icon_element);

    let runtime = ctx.runtime.clone();
    let mut el = div()
        .id(SharedString::from(format!(
            "pagination-{}-{key}",
            ctx.runtime.instance_id
        )))
        .group(group_id)
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .min_w(px(item_size))
        .h(px(item_size))
        .when(!ctx.size.is_small(), |el| el.mr(px(ctx.margin_end())))
        .rounded(px(radius))
        .cursor_pointer()
        .child(ellipsis)
        .child(icon_el);

    if disabled {
        el = el.cursor_not_allowed();
    } else {
        el = el.on_click(move |_event, window, cx| {
            apply_page_change(&runtime, target as f64, window, cx);
        });
    }
    let el = with_tooltip(el, title);
    el.into_any_element()
}

fn render_total_text(
    ctx: &PaginationContext,
    callback: &PaginationTotalCallback,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let total = ctx.total;
    let start = if total == 0 {
        0
    } else {
        (ctx.current - 1) * ctx.page_size + 1
    };
    let end = (ctx.current * ctx.page_size).min(total);
    let content = callback(total, (start, end), window, cx);
    let item_size = ctx.item_size();
    div()
        .flex()
        .items_center()
        .h(px(item_size))
        .mr(px(ctx.token.alias.margin_xs as f32))
        .text_size(px(ctx.token.map.font_size as f32))
        .text_color(ctx.text_color())
        .child(content)
        .into_any_element()
}

fn render_input_box(
    ctx: &PaginationContext,
    input_view: Entity<PaginationInputView>,
    width: f32,
    height: f32,
) -> AnyElement {
    let ct = &ctx.component_token;
    let radius = ctx.token.seed.border_radius as f32;
    let border = ctx.border();
    let primary_hover = ctx.primary_hover();
    let bg = ct.item_input_bg.to_hsla();
    let disabled = ctx.disabled;
    div()
        .flex()
        .items_center()
        .flex_shrink_0()
        .w(px(width))
        .h(px(height))
        .px(px(ctx.token.alias.padding_xxs as f32))
        .rounded(px(radius))
        .border_1()
        .border_color(if disabled { border } else { border })
        .bg(if disabled {
            ctx.token.alias.color_bg_container_disabled.to_hsla()
        } else {
            bg
        })
        .when(!disabled, |el| {
            el.hover(move |style| style.border_color(primary_hover))
        })
        .child(input_view)
        .into_any_element()
}

fn input_editor_style(ctx: &PaginationContext) -> InputEditorStyle {
    let ct = &ctx.component_token;
    let text = if ctx.disabled {
        ctx.text_disabled()
    } else {
        ctx.text_color()
    };
    let bg = if ctx.disabled {
        ctx.token.alias.color_bg_container_disabled.to_hsla()
    } else {
        ct.item_input_bg.to_hsla()
    };
    InputEditorStyle {
        foreground: text,
        muted_foreground: ctx.token.alias.color_text_placeholder.to_hsla(),
        background: bg,
        border: bg,
        selection: ctx.token.alias.control_item_bg_active.to_hsla(),
        caret: text,
        ..Default::default()
    }
}

fn render_size_changer(
    ctx: &PaginationContext,
    options: Vec<usize>,
    _window: &mut Window,
    _cx: &mut App,
) -> AnyElement {
    let ct = &ctx.component_token;
    let item_size = ctx.item_size();
    let radius = ctx.token.seed.border_radius as f32;
    let border = ctx.border();
    let disabled = ctx.disabled;
    let text_color = if disabled {
        ctx.text_disabled()
    } else {
        ctx.text_color()
    };
    let bg = if disabled {
        ctx.token.alias.color_bg_container_disabled.to_hsla()
    } else {
        ct.item_bg.to_hsla()
    };
    let primary_hover = ctx.primary_hover();
    let icon_size = ctx.token.map.font_size_sm as f32;

    if disabled {
        return div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .child(trigger_box(
                ctx,
                item_size,
                radius,
                border,
                bg,
                text_color,
                primary_hover,
                icon_size,
            ))
            .into_any_element();
    }

    let popover_id = ElementId::named_usize(
        SharedString::from("pagination-size-changer"),
        ctx.runtime.instance_id,
    );
    let current_size = ctx.page_size;
    let locale_items_per_page = ctx.locale.items_per_page.clone();
    let runtime_for_popover = ctx.runtime.clone();
    let token = ctx.token.clone();
    let component_token = ctx.component_token.clone();
    let small = ctx.size.is_small();

    let ctx_for_trigger = ctx.clone();
    let popover = Popover::new(popover_id)
        .anchor(GpuiAnchor::TopLeft)
        .offset(px(4.))
        .trigger_with(move |_is_open, _window, _cx| {
            div()
                .flex()
                .items_center()
                .cursor_pointer()
                .child(trigger_box(
                    &ctx_for_trigger,
                    item_size,
                    radius,
                    border,
                    bg,
                    text_color,
                    primary_hover,
                    icon_size,
                ))
                .into_any_element()
        })
        .content(move |_state, _window, cx| {
            let close_entity = cx.entity();
            let runtime_for_select = runtime_for_popover.clone();
            let panel = div()
                .flex()
                .flex_col()
                .min_w(px(110.))
                .py(px(4.))
                .rounded(px(token.map.border_radius_lg as f32))
                .bg(token.map.color_bg_elevated.to_hsla())
                .border_1()
                .border_color(token.map.color_border_secondary.to_hsla())
                .shadow_sm()
                .text_size(px(token.map.font_size as f32))
                .line_height(relative(token.map.line_height as f32))
                .text_color(token.map.color_text.to_hsla());
            let hover_bg = token.alias.control_item_bg_hover.to_hsla();
            let selected_bg = component_token.item_active_bg.to_hsla();
            let selected_text = token.map.color_primary.to_hsla();
            let strong = token.alias.font_weight_strong as f32;
            let rows = options
                .clone()
                .into_iter()
                .map(move |option| {
                    let selected = option == current_size;
                    let runtime_click = runtime_for_select.clone();
                    let close_click = close_entity.clone();
                    let label = format!("{option} {locale_items_per_page}");
                    let mut row = div()
                        .id(SharedString::from(format!(
                            "pagination-size-option-{}-{option}",
                            runtime_click.instance_id
                        )))
                        .flex()
                        .items_center()
                        .h(px(if small { 28. } else { 32. }))
                        .px(px(12.))
                        .cursor_pointer()
                        .when(selected, |el| {
                            el.bg(selected_bg).text_color(selected_text)
                        })
                        .hover(move |style| style.bg(hover_bg))
                        .child(label)
                        .on_click(move |_event, window, cx| {
                            apply_page_size_change(&runtime_click, option, window, cx);
                            let _ =
                                close_click.update(cx, |state: &mut PopoverState, cx| {
                                    state.dismiss(window, cx)
                                });
                            cx.refresh_windows();
                        });
                    if selected {
                        row = row.font_weight(gpui::FontWeight(strong));
                    }
                    row.into_any_element()
                })
                .collect::<Vec<_>>();
            panel.children(rows)
        });

    div()
        .flex()
        .items_center()
        .flex_shrink_0()
        .child(popover)
        .into_any_element()
}

fn trigger_box(
    ctx: &PaginationContext,
    item_size: f32,
    radius: f32,
    border: Hsla,
    bg: Hsla,
    text_color: Hsla,
    primary_hover: Hsla,
    icon_size: f32,
) -> AnyElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .h(px(item_size))
        .px(px(if ctx.size.is_small() { 7. } else { 11. }))
        .rounded(px(radius))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_size(px(ctx.token.map.font_size as f32))
        .text_color(text_color)
        .hover(move |style| style.border_color(primary_hover))
        .child(SharedString::from(format!(
            "{} {}",
            ctx.page_size, ctx.locale.items_per_page
        )))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(icon_size))
                .text_color(ctx.token.alias.color_icon.to_hsla())
                .child(DownOutlined),
        )
        .into_any_element()
}

// ======================================================================
// ==                         Pagination                              ==
// ======================================================================

/// antd Pagination 分页。用法：
/// ```ignore
/// Pagination::new()
///     .total(500)
///     .current(1)
///     .page_size(10)
///     .show_quick_jumper(true)
///     .on_change(|page, page_size, _window, _cx| {
///         println!("{page}/{page_size}");
///     })
/// ```
#[derive(IntoElement)]
pub struct Pagination {
    current: Option<usize>,
    default_current: usize,
    total: usize,
    page_size: Option<usize>,
    default_page_size: usize,
    page_size_options: Option<Vec<usize>>,
    show_size_changer: Option<bool>,
    total_boundary_show_size_changer: usize,
    show_quick_jumper: bool,
    show_total: Option<PaginationTotalCallback>,
    simple: PaginationSimple,
    size: PaginationSize,
    align: Option<PaginationAlign>,
    disabled: bool,
    hide_on_single_page: bool,
    show_less_items: bool,
    show_title: bool,
    show_prev_next_jumpers: bool,
    locale: PaginationLocale,
    prev_icon: Option<PaginationIconSlot>,
    next_icon: Option<PaginationIconSlot>,
    jump_prev_icon: Option<PaginationIconSlot>,
    jump_next_icon: Option<PaginationIconSlot>,
    on_change: Option<PaginationChangeCallback>,
    on_show_size_change: Option<PaginationChangeCallback>,
    theme: Option<Arc<GlobalToken>>,
    component_token: Option<PaginationToken>,
    style: StyleRefinement,
    instance_key: Option<usize>,
    caller: &'static Location<'static>,
}

impl Default for Pagination {
    fn default() -> Self {
        Self::new()
    }
}

impl Pagination {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            current: None,
            default_current: 1,
            total: 0,
            page_size: None,
            default_page_size: 10,
            page_size_options: None,
            show_size_changer: None,
            total_boundary_show_size_changer: 50,
            show_quick_jumper: false,
            show_total: None,
            simple: PaginationSimple::default(),
            size: PaginationSize::Default,
            align: None,
            disabled: false,
            hide_on_single_page: false,
            show_less_items: false,
            show_title: true,
            show_prev_next_jumpers: true,
            locale: PaginationLocale::default(),
            prev_icon: None,
            next_icon: None,
            jump_prev_icon: None,
            jump_next_icon: None,
            on_change: None,
            on_show_size_change: None,
            theme: None,
            component_token: None,
            style: StyleRefinement::default(),
            instance_key: None,
            caller: Location::caller(),
        }
    }

    /// 总数据条数（对应 antd `total`）。
    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }

    /// 受控当前页码（对应 antd `current`）。
    pub fn current(mut self, current: usize) -> Self {
        self.current = Some(current);
        self
    }

    /// 非受控默认页码（对应 antd `defaultCurrent`，默认 1）。
    pub fn default_current(mut self, current: usize) -> Self {
        self.default_current = current;
        self
    }

    /// 受控每页条数（对应 antd `pageSize`）。
    pub fn page_size(mut self, page_size: usize) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 非受控默认每页条数（对应 antd `defaultPageSize`，默认 10）。
    pub fn default_page_size(mut self, page_size: usize) -> Self {
        self.default_page_size = page_size;
        self
    }

    /// 每页条数选项（对应 antd `pageSizeOptions`）。
    pub fn page_size_options(mut self, options: impl IntoIterator<Item = usize>) -> Self {
        self.page_size_options = Some(options.into_iter().collect());
        self
    }

    /// 是否显示每页条数选择器（对应 antd `showSizeChanger`）。
    ///
    /// 未显式设置时，当 `total > totalBoundaryShowSizeChanger`（默认 50）自动显示。
    pub fn show_size_changer(mut self, show: bool) -> Self {
        self.show_size_changer = Some(show);
        self
    }

    /// 自动显示每页条数选择器的总数阈值（对应 antd `totalBoundaryShowSizeChanger`）。
    pub fn total_boundary_show_size_changer(mut self, boundary: usize) -> Self {
        self.total_boundary_show_size_changer = boundary;
        self
    }

    /// 是否显示快速跳转（对应 antd `showQuickJumper`）。
    pub fn show_quick_jumper(mut self, show: bool) -> Self {
        self.show_quick_jumper = show;
        self
    }

    /// 自定义总数展示（对应 antd `showTotal`）。
    pub fn show_total<F, E>(mut self, render: F) -> Self
    where
        F: Fn(usize, (usize, usize)) -> E + 'static,
        E: IntoElement + 'static,
    {
        self.show_total = Some(Rc::new(move |total, range, _window, _cx| {
            render(total, range).into_any_element()
        }));
        self
    }

    /// 自定义总数展示（可访问 Window / App）。
    pub fn show_total_with<F>(mut self, render: F) -> Self
    where
        F: Fn(usize, (usize, usize), &mut Window, &mut App) -> AnyElement + 'static,
    {
        self.show_total = Some(Rc::new(render));
        self
    }

    /// 简易模式（对应 antd `simple`，支持 `true` 与 `PaginationSimple::read_only()`）。
    pub fn simple(mut self, simple: impl Into<PaginationSimple>) -> Self {
        self.simple = simple.into();
        self
    }

    /// 只读简易模式快捷方法。
    pub fn simple_read_only(mut self, read_only: bool) -> Self {
        self.simple.enabled = true;
        self.simple.read_only = read_only;
        self
    }

    /// 尺寸（对应 antd `size`）。
    pub fn size(mut self, size: PaginationSize) -> Self {
        self.size = size;
        self
    }

    /// 小尺寸快捷方法（`.size(PaginationSize::Small)`）。
    pub fn small(mut self) -> Self {
        self.size = PaginationSize::Small;
        self
    }

    /// 对齐方式（对应 antd `align`）。
    pub fn align(mut self, align: PaginationAlign) -> Self {
        self.align = Some(align);
        self
    }

    /// 禁用状态（对应 antd `disabled`）。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 只有一页时是否隐藏（对应 antd `hideOnSinglePage`）。
    pub fn hide_on_single_page(mut self, hide: bool) -> Self {
        self.hide_on_single_page = hide;
        self
    }

    /// 是否减少展示的页码（对应 antd `showLessItems`）。
    pub fn show_less_items(mut self, show_less: bool) -> Self {
        self.show_less_items = show_less;
        self
    }

    /// 是否显示分页项标题 tooltip（对应 antd `showTitle`）。
    pub fn show_title(mut self, show: bool) -> Self {
        self.show_title = show;
        self
    }

    /// 是否显示向前 / 向后跳转省略项（对应 rc-pagination `showPrevNextJumpers`）。
    pub fn show_prev_next_jumpers(mut self, show: bool) -> Self {
        self.show_prev_next_jumpers = show;
        self
    }

    /// 分页文案（对应 antd `locale`）。
    pub fn locale(mut self, locale: PaginationLocale) -> Self {
        self.locale = locale;
        self
    }

    /// 自定义上一页图标。
    pub fn prev_icon(mut self, icon: impl IntoElement) -> Self {
        self.prev_icon = Some(PaginationIconSlot::element(icon.into_any_element()));
        self
    }

    /// 自定义上一页图标工厂。
    pub fn prev_icon_with<E, F>(mut self, factory: F) -> Self
    where
        E: IntoElement,
        F: Fn() -> E + 'static,
    {
        self.prev_icon = Some(PaginationIconSlot::factory(Rc::new(move || {
            factory().into_any_element()
        })));
        self
    }

    /// 自定义下一页图标。
    pub fn next_icon(mut self, icon: impl IntoElement) -> Self {
        self.next_icon = Some(PaginationIconSlot::element(icon.into_any_element()));
        self
    }

    /// 自定义下一页图标工厂。
    pub fn next_icon_with<E, F>(mut self, factory: F) -> Self
    where
        E: IntoElement,
        F: Fn() -> E + 'static,
    {
        self.next_icon = Some(PaginationIconSlot::factory(Rc::new(move || {
            factory().into_any_element()
        })));
        self
    }

    /// 自定义向前跳转图标。
    pub fn jump_prev_icon(mut self, icon: impl IntoElement) -> Self {
        self.jump_prev_icon = Some(PaginationIconSlot::element(icon.into_any_element()));
        self
    }

    /// 自定义向前跳转图标工厂。
    pub fn jump_prev_icon_with<E, F>(mut self, factory: F) -> Self
    where
        E: IntoElement,
        F: Fn() -> E + 'static,
    {
        self.jump_prev_icon = Some(PaginationIconSlot::factory(Rc::new(move || {
            factory().into_any_element()
        })));
        self
    }

    /// 自定义向后跳转图标。
    pub fn jump_next_icon(mut self, icon: impl IntoElement) -> Self {
        self.jump_next_icon = Some(PaginationIconSlot::element(icon.into_any_element()));
        self
    }

    /// 自定义向后跳转图标工厂。
    pub fn jump_next_icon_with<E, F>(mut self, factory: F) -> Self
    where
        E: IntoElement,
        F: Fn() -> E + 'static,
    {
        self.jump_next_icon = Some(PaginationIconSlot::factory(Rc::new(move || {
            factory().into_any_element()
        })));
        self
    }

    /// 页码或每页条数变化回调（对应 antd `onChange(page, pageSize)`）。
    pub fn on_change(
        mut self,
        callback: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    /// 每页条数变化回调（对应 antd `onShowSizeChange(current, size)`）。
    pub fn on_show_size_change(
        mut self,
        callback: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_show_size_change = Some(Rc::new(callback));
        self
    }

    /// 指定全局主题 token。
    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }

    /// 直接覆盖组件级 Token。
    pub fn component_token(mut self, token: PaginationToken) -> Self {
        self.component_token = Some(token);
        self
    }

    /// 同一调用点创建多个 Pagination 时用于区分实例状态。
    pub fn instance_key(mut self, key: impl Hash) -> Self {
        let mut hasher = std::hash::DefaultHasher::new();
        key.hash(&mut hasher);
        self.instance_key = Some(hasher.finish() as usize);
        self
    }
}

impl Styled for Pagination {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Pagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Pagination {
            current: current_prop,
            default_current,
            total,
            page_size: page_size_prop,
            default_page_size,
            page_size_options,
            show_size_changer,
            total_boundary_show_size_changer,
            show_quick_jumper,
            show_total,
            simple,
            size,
            align,
            disabled,
            hide_on_single_page,
            show_less_items,
            show_title,
            show_prev_next_jumpers,
            locale,
            prev_icon,
            next_icon,
            mut jump_prev_icon,
            mut jump_next_icon,
            on_change,
            on_show_size_change,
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
        let component_token = component_token.unwrap_or_else(|| token.pagination_token(&config));
        let instance_id = pagination_instance_id(caller, instance_key);

        let controlled_current = current_prop.is_some();
        let controlled_page_size = page_size_prop.is_some();

        let (page_size, current) = {
            let global = cx.default_global::<PaginationGlobalState>();
            let state = global.instances.entry(instance_id).or_default();
            let page_size = page_size_prop
                .or(state.page_size)
                .unwrap_or(default_page_size)
                .max(1);
            let all_pages = calculate_page(page_size, total);
            let raw_current = current_prop
                .or(state.current)
                .unwrap_or(default_current);
            let current = clamp_current(raw_current, all_pages);
            if state.last_current != Some(current) {
                state.last_current = Some(current);
                state.simple_text = Some(current.to_string());
            }
            (page_size, current)
        };

        let all_pages = calculate_page(page_size, total);
        let simple_text = read_simple_text(instance_id, current, cx);
        let quick_text = read_quick_text(instance_id, cx);

        // 只有一页时隐藏（对齐 rc-pagination：`hideOnSinglePage && total <= pageSize`）。
        if hide_on_single_page && total <= page_size {
            return div().refine_style(&style).into_any_element();
        }

        let runtime = Rc::new(PaginationRuntime {
            instance_id,
            controlled_current,
            controlled_page_size,
            current,
            page_size,
            total,
            all_pages,
            disabled,
            on_change,
            on_show_size_change,
        });

        let show_size_changer = show_size_changer
            .unwrap_or(total > total_boundary_show_size_changer);
        let should_display_quick_jumper = total > page_size && show_quick_jumper;
        let options = normalized_page_size_options(
            page_size_options.as_deref(),
            page_size,
        );

        let ctx = PaginationContext {
            token: token.clone(),
            component_token: component_token.clone(),
            runtime: runtime.clone(),
            locale: locale.clone(),
            size,
            disabled,
            simple,
            current,
            page_size,
            total,
        };

        let mut children: Vec<AnyElement> = Vec::new();

        // —— 总数文本 ——
        if let Some(show_total) = &show_total {
            children.push(render_total_text(&ctx, show_total, window, cx));
        }

        let has_prev = current > 1;
        let has_next = current < all_pages;
        let prev_disabled = !has_prev || all_pages == 0;
        let next_disabled = !has_next || all_pages == 0;

        let font_size_sm = token.map.font_size_sm as f32;
        let nav_text_color = |is_disabled: bool| {
            if is_disabled || disabled {
                ctx.text_disabled()
            } else {
                ctx.text_color()
            }
        };

        // —— 上一页 ——
        let prev_icon_el = render_icon_slot(
            prev_icon,
            || default_icon(LeftOutlined, font_size_sm, nav_text_color(prev_disabled)),
            font_size_sm,
            nav_text_color(prev_disabled),
        );
        let runtime_prev = runtime.clone();
        let prev_title = if show_title {
            Some(locale.prev_page.clone())
        } else {
            None
        };
        children.push(render_nav_button(
            &ctx,
            "prev",
            prev_disabled,
            prev_icon_el,
            prev_title,
            move |window, cx| {
                apply_page_change(
                    &runtime_prev,
                    runtime_prev.current.saturating_sub(1) as f64,
                    window,
                    cx,
                );
            },
        ));

        // —— 中间：简易模式或页码列表 ——
        if simple.enabled {
            if simple.read_only {
                children.push(
                    div()
                        .flex()
                        .items_center()
                        .h(px(ctx.item_size_sm()))
                        .mr(px(token.alias.margin_xs as f32))
                        .text_size(px(token.map.font_size as f32))
                        .text_color(ctx.text_color())
                        .child(SharedString::from(simple_text))
                        .into_any_element(),
                );
            } else {
                let editor_style = input_editor_style(&ctx);
                let handler = make_simple_input_handler(runtime.clone());
                let input_view = window.use_keyed_state(
                    ElementId::named_usize(
                        SharedString::from("pagination-simple-input"),
                        instance_id,
                    ),
                    cx,
                    |window, cx| {
                        PaginationInputView::new(
                            window,
                            cx,
                            &simple_text,
                            editor_style.clone(),
                            disabled,
                            Some(handler.clone()),
                        )
                    },
                );
                input_view.update(cx, |view, cx| {
                    view.sync(
                        simple_text.clone(),
                        disabled,
                        false,
                        Some(handler.clone()),
                        input_editor_style(&ctx),
                        window,
                        cx,
                    );
                });
                children.push(
                    div()
                        .flex()
                        .items_center()
                        .mr(px(token.alias.margin_xs as f32))
                        .child(render_input_box(
                            &ctx,
                            input_view,
                            44.,
                            ctx.item_size_sm(),
                        ))
                        .into_any_element(),
                );
            }
            children.push(
                div()
                    .flex()
                    .items_center()
                    .h(px(ctx.item_size_sm()))
                    .mx(px(component_token.slash_margin_inline_start as f32))
                    .text_size(px(token.map.font_size as f32))
                    .text_color(ctx.text_color())
                    .child("/")
                    .into_any_element(),
            );
            children.push(
                div()
                    .flex()
                    .items_center()
                    .h(px(ctx.item_size_sm()))
                    .text_size(px(token.map.font_size as f32))
                    .text_color(ctx.text_color())
                    .child(SharedString::from(all_pages.to_string()))
                    .into_any_element(),
            );
        } else {
            let items = build_pager_items(
                current,
                all_pages,
                show_less_items,
                show_prev_next_jumpers,
            );
            for item in items {
                match item {
                    PaginationPagerItem::Page { page, active } => {
                        children.push(render_page_item(&ctx, page, active, false));
                    }
                    PaginationPagerItem::DisabledPage { page } => {
                        children.push(render_page_item(&ctx, page, false, true));
                    }
                    PaginationPagerItem::JumpPrev { target } => {
                        let title = if show_title {
                            Some(if show_less_items {
                                locale.prev_3.clone()
                            } else {
                                locale.prev_5.clone()
                            })
                        } else {
                            None
                        };
                        children.push(render_jump_item(
                            &ctx,
                            "jump-prev",
                            target,
                            jump_prev_icon.take(),
                            title,
                        ));
                    }
                    PaginationPagerItem::JumpNext { target } => {
                        let title = if show_title {
                            Some(if show_less_items {
                                locale.next_3.clone()
                            } else {
                                locale.next_5.clone()
                            })
                        } else {
                            None
                        };
                        children.push(render_jump_item(
                            &ctx,
                            "jump-next",
                            target,
                            jump_next_icon.take(),
                            title,
                        ));
                    }
                }
            }
        }

        // —— 下一页 ——
        let next_icon_el = render_icon_slot(
            next_icon,
            || default_icon(RightOutlined, font_size_sm, nav_text_color(next_disabled)),
            font_size_sm,
            nav_text_color(next_disabled),
        );
        let runtime_next = runtime.clone();
        let next_title = if show_title {
            Some(locale.next_page.clone())
        } else {
            None
        };
        children.push(render_nav_button(
            &ctx,
            "next",
            next_disabled,
            next_icon_el,
            next_title,
            move |window, cx| {
                apply_page_change(
                    &runtime_next,
                    (runtime_next.current + 1) as f64,
                    window,
                    cx,
                );
            },
        ));

        // —— 选项区：每页条数切换 + 快速跳转 ——
        if show_size_changer || should_display_quick_jumper {
            let mut options_children: Vec<AnyElement> = Vec::new();
            if show_size_changer {
                options_children.push(render_size_changer(&ctx, options, window, cx));
            }
            if should_display_quick_jumper {
                let quick_handler = make_quick_input_handler(runtime.clone());
                let editor_style = input_editor_style(&ctx);
                let quick_view = window.use_keyed_state(
                    ElementId::named_usize(
                        SharedString::from("pagination-quick-input"),
                        instance_id,
                    ),
                    cx,
                    |window, cx| {
                        PaginationInputView::new(
                            window,
                            cx,
                            &quick_text,
                            editor_style.clone(),
                            disabled,
                            Some(quick_handler.clone()),
                        )
                    },
                );
                quick_view.update(cx, |view, cx| {
                    view.sync(
                        quick_text.clone(),
                        disabled,
                        false,
                        Some(quick_handler.clone()),
                        input_editor_style(&ctx),
                        window,
                        cx,
                    );
                });
                let input_width = if size.is_small() {
                    component_token.mini_quick_jumper_input_width as f32
                } else {
                    component_token.quick_jumper_input_width as f32
                };
                let input_height = if size.is_small() {
                    ctx.item_size_sm()
                } else {
                    token.map.control_height as f32
                };
                let margin_xs = token.alias.margin_xs as f32;
                let quick_jumper = div()
                    .flex()
                    .items_center()
                    .h(px(if size.is_small() {
                        ctx.item_size_sm()
                    } else {
                        token.map.control_height as f32
                    }))
                    .ml(px(margin_xs))
                    .text_size(px(token.map.font_size as f32))
                    .text_color(if disabled {
                        ctx.text_disabled()
                    } else {
                        ctx.text_color()
                    })
                    .child(locale.jump_to.clone())
                    .child(
                        div()
                            .mx(px(margin_xs))
                            .child(render_input_box(
                                &ctx,
                                quick_view,
                                input_width,
                                input_height,
                            )),
                    )
                    .child(locale.page.clone());
                options_children.push(quick_jumper.into_any_element());
            }
            let options_margin_start = if size.is_small() {
                component_token.mini_options_margin_inline_start as f32
            } else {
                token.alias.margin as f32
            };
            children.push(
                div()
                    .flex()
                    .items_center()
                    .ml(px(options_margin_start))
                    .children(options_children)
                    .into_any_element(),
            );
        }

        let root = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .text_size(px(token.map.font_size as f32))
            .line_height(relative(token.map.line_height as f32))
            .text_color(token.map.color_text.to_hsla())
            .when_some(align, |el, align| match align {
                PaginationAlign::Start => el.justify_start(),
                PaginationAlign::Center => el.justify_center(),
                PaginationAlign::End => el.justify_end(),
            })
            .children(children)
            .refine_style(&style);
        root.into_any_element()
    }
}

// ======================================================================
// ==                            测试                                  ==
// ======================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Algorithm, ComponentTheme, PaginationTokenPatch, ThemeConfig};

    #[test]
    fn calculate_page_matches_rc_pagination() {
        assert_eq!(calculate_page(10, 0), 0);
        assert_eq!(calculate_page(10, 1), 1);
        assert_eq!(calculate_page(10, 10), 1);
        assert_eq!(calculate_page(10, 11), 2);
        assert_eq!(calculate_page(10, 100), 10);
        // page_size 会被钳制为至少 1
        assert_eq!(calculate_page(0, 25), 25);
    }

    #[test]
    fn clamp_current_matches_post_state() {
        assert_eq!(clamp_current(0, 10), 1);
        assert_eq!(clamp_current(5, 0), 1);
        assert_eq!(clamp_current(99, 10), 10);
        assert_eq!(clamp_current(3, 10), 3);
    }

    #[test]
    fn pager_items_small_all_pages() {
        assert_eq!(
            build_pager_items(1, 0, false, true),
            vec![PaginationPagerItem::DisabledPage { page: 1 }]
        );
        assert_eq!(
            build_pager_items(1, 3, false, true),
            vec![
                PaginationPagerItem::Page { page: 1, active: true },
                PaginationPagerItem::Page { page: 2, active: false },
                PaginationPagerItem::Page { page: 3, active: false },
            ]
        );
    }

    #[test]
    fn pager_items_basic_and_jumps() {
        // current=1, allPages=20, buffer=2 => 1..=5 + jump-next + 20
        let items = build_pager_items(1, 20, false, true);
        assert_eq!(
            items,
            vec![
                PaginationPagerItem::Page { page: 1, active: true },
                PaginationPagerItem::Page { page: 2, active: false },
                PaginationPagerItem::Page { page: 3, active: false },
                PaginationPagerItem::Page { page: 4, active: false },
                PaginationPagerItem::Page { page: 5, active: false },
                PaginationPagerItem::JumpNext { target: 6 },
                PaginationPagerItem::Page { page: 20, active: false },
            ]
        );

        // current=10: jump-prev + 8..=12 + jump-next
        let items = build_pager_items(10, 20, false, true);
        assert_eq!(
            items,
            vec![
                PaginationPagerItem::Page { page: 1, active: false },
                PaginationPagerItem::JumpPrev { target: 5 },
                PaginationPagerItem::Page { page: 8, active: false },
                PaginationPagerItem::Page { page: 9, active: false },
                PaginationPagerItem::Page { page: 10, active: true },
                PaginationPagerItem::Page { page: 11, active: false },
                PaginationPagerItem::Page { page: 12, active: false },
                PaginationPagerItem::JumpNext { target: 15 },
                PaginationPagerItem::Page { page: 20, active: false },
            ]
        );

        // current=20: 1 + jump-prev + 16..=20
        let items = build_pager_items(20, 20, false, true);
        assert_eq!(
            items,
            vec![
                PaginationPagerItem::Page { page: 1, active: false },
                PaginationPagerItem::JumpPrev { target: 15 },
                PaginationPagerItem::Page { page: 16, active: false },
                PaginationPagerItem::Page { page: 17, active: false },
                PaginationPagerItem::Page { page: 18, active: false },
                PaginationPagerItem::Page { page: 19, active: false },
                PaginationPagerItem::Page { page: 20, active: true },
            ]
        );
    }

    #[test]
    fn pager_items_show_less_items_and_custom_titles() {
        // showLessItems: buffer=1, jump step=3
        let items = build_pager_items(10, 20, true, true);
        assert_eq!(
            items,
            vec![
                PaginationPagerItem::Page { page: 1, active: false },
                PaginationPagerItem::JumpPrev { target: 7 },
                PaginationPagerItem::Page { page: 9, active: false },
                PaginationPagerItem::Page { page: 10, active: true },
                PaginationPagerItem::Page { page: 11, active: false },
                PaginationPagerItem::JumpNext { target: 13 },
                PaginationPagerItem::Page { page: 20, active: false },
            ]
        );

        // showPrevNextJumpers=false 时不插入省略项
        let items = build_pager_items(10, 20, false, false);
        assert!(!items
            .iter()
            .any(|item| matches!(item, PaginationPagerItem::JumpPrev { .. } | PaginationPagerItem::JumpNext { .. })));
    }

    #[test]
    fn valid_input_value_clamps_and_normalizes() {
        assert_eq!(get_valid_input_value("", 10, "3"), "");
        assert_eq!(get_valid_input_value("12", 10, "3"), "10");
        assert_eq!(get_valid_input_value("002", 10, "3"), "2");
        assert_eq!(get_valid_input_value("1.5", 10, "3"), "1.5");
        assert_eq!(get_valid_input_value("abc", 10, "3"), "3");
        assert_eq!(get_valid_input_value("0", 10, "3"), "0");
    }

    #[test]
    fn quick_number_parsing() {
        assert_eq!(parse_quick_number(""), None);
        assert_eq!(parse_quick_number("abc"), None);
        assert_eq!(parse_quick_number("3"), Some(3.0));
        assert_eq!(parse_quick_number(" 4 "), Some(4.0));
    }

    #[test]
    fn page_size_options_include_current_and_sort() {
        assert_eq!(
            normalized_page_size_options(None, 10),
            vec![10, 20, 50, 100]
        );
        assert_eq!(
            normalized_page_size_options(None, 30),
            vec![10, 20, 30, 50, 100]
        );
        assert_eq!(
            normalized_page_size_options(Some(&[50, 10, 50]), 20),
            vec![10, 20, 50]
        );
    }

    #[test]
    fn simple_conversions() {
        assert_eq!(PaginationSimple::from(true), PaginationSimple::on());
        let ro: PaginationSimple = true.into();
        assert!(!ro.read_only);
        let read_only = PaginationSimple::read_only();
        assert!(read_only.enabled && read_only.read_only);
    }

    #[test]
    fn size_and_align_string_conversions() {
        assert_eq!("small".parse::<PaginationSize>(), Ok(PaginationSize::Small));
        assert_eq!(PaginationSize::Small.to_string(), "small");
        assert_eq!("mini".parse::<PaginationSize>(), Ok(PaginationSize::Small));
        assert!("large".parse::<PaginationSize>().is_err());
        assert_eq!("center".parse::<PaginationAlign>(), Ok(PaginationAlign::Center));
        assert_eq!(PaginationAlign::End.to_string(), "end");
    }

    #[test]
    fn pagination_token_derive_defaults() {
        let global = GlobalToken::resolve(&ThemeConfig::default());
        let token = PaginationToken::derive(&global);
        assert_eq!(token.item_bg, global.map.color_bg_container);
        assert_eq!(token.item_size, global.map.control_height);
        assert_eq!(token.item_size_sm, global.map.control_height_sm);
        assert_eq!(token.item_active_bg, global.map.color_bg_container);
        assert_eq!(token.item_link_bg, global.map.color_bg_container);
        assert_eq!(token.item_input_bg, global.map.color_bg_container);
        assert_eq!(
            token.item_active_bg_disabled,
            global.alias.control_item_bg_active_disabled
        );
        assert_eq!(
            token.item_active_color_disabled,
            global.alias.color_text_disabled
        );
        assert_eq!(token.mini_options_size_changer_top, 0.);
        assert_eq!(token.padding_inline, global.alias.margin_xxs * 1.5);
        assert_eq!(token.ellipsis_letter_spacing, global.alias.margin_xxs / 2.);
        assert_eq!(token.slash_margin_inline_start, global.alias.margin_sm);
        assert_eq!(token.slash_margin_inline_end, global.alias.margin_sm);
        assert_eq!(
            token.mini_options_margin_inline_start,
            global.alias.margin_xxs / 2.
        );
        assert_eq!(token.quick_jumper_input_width, global.map.control_height_lg * 1.25);
        assert_eq!(
            token.mini_quick_jumper_input_width,
            global.map.control_height_lg * 1.1
        );
    }

    #[test]
    fn pagination_token_patch_and_serde() {
        let global = GlobalToken::resolve(&ThemeConfig::default());
        let mut config = ThemeConfig::default();
        let patch: PaginationTokenPatch = serde_json::from_str(
            r##"{"itemSize":40,"itemBg":"#fafafa","paddingInline":10}"##,
        )
        .unwrap();
        assert_eq!(patch.item_size, Some(40.));
        assert_eq!(patch.padding_inline, Some(10.));
        config.components.insert(
            "Pagination".to_string(),
            ComponentTheme {
                pagination: Some(patch.clone()),
                ..Default::default()
            },
        );
        let token = global.pagination_token(&config);
        assert_eq!(token.item_size, 40.);
        assert_eq!(token.padding_inline, 10.);
        // 未覆盖字段保留派生值
        assert_eq!(token.item_size_sm, global.map.control_height_sm);

        let serialized = serde_json::to_string(&patch).unwrap();
        assert!(serialized.contains("\"itemSize\":40.0"));
        let roundtrip: PaginationTokenPatch = serde_json::from_str(&serialized).unwrap();
        assert_eq!(roundtrip, patch);
    }

    #[test]
    fn pagination_token_inherit_compact_algorithm() {
        let config = ThemeConfig {
            algorithm: vec![Algorithm::Compact],
            ..Default::default()
        };
        let global = GlobalToken::resolve(&config);
        let token = global.pagination_token(&config);
        // compact 会缩短控件高度，组件 token 跟随
        assert_eq!(token.item_size, global.map.control_height);
        assert!(token.item_size <= 32.);
        assert_eq!(token.item_size_sm, global.map.control_height_sm);
    }

    #[test]
    fn locale_default_is_zh_cn() {
        let locale = PaginationLocale::default();
        assert_eq!(locale.items_per_page.as_ref(), "条/页");
        assert_eq!(locale.jump_to.as_ref(), "跳至");
        assert_eq!(locale.page.as_ref(), "页");
        assert_eq!(locale.prev_page.as_ref(), "上一页");
        assert_eq!(locale.next_page.as_ref(), "下一页");
    }
}
