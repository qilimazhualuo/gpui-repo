//! antd 风格 Breadcrumb 面包屑组件。
//!
//! 对齐 antd `Breadcrumb`：`items` / 旧版 `routes`、文本与自定义元素标题、
//! 图标 + 标题、`href`、`path` 路径拼接与 `params` 参数替换、自定义分隔符、
//! `type: separator` 分隔符项、带下拉菜单的条目、逐项 `onClick`、组件级 Token 覆盖。

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::panic::Location;
use std::rc::Rc;
use std::sync::Arc;

use antd_icons::DownOutlined;
use gpui::base::{Popover, PopoverState, StyledExt as _};
use gpui::{
    div, px, relative, Anchor as GpuiAnchor, AnyElement, App, ClickEvent, ElementId, Entity,
    InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, StyleRefinement, Window,
};

use crate::theme::{self, BreadcrumbToken, GlobalToken};

type BreadcrumbClickCallback = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type BreadcrumbSeparatorFactory = Rc<dyn Fn() -> AnyElement + 'static>;
type BreadcrumbDropdownIconFactory = Rc<dyn Fn() -> AnyElement + 'static>;

// ======================================================================
// ==                          类型定义                                ==
// ======================================================================

/// 面包屑标题内容：文本（支持 `:param` 插值）或自定义元素。
pub enum BreadcrumbTitle {
    Text(SharedString),
    Element(AnyElement),
}

impl BreadcrumbTitle {
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self::Text(text.into())
    }

    pub fn element(element: impl IntoElement) -> Self {
        Self::Element(element.into_any_element())
    }

    #[cfg(test)]
    fn as_text(&self) -> Option<&str> {
        match self {
            BreadcrumbTitle::Text(text) => Some(text.as_ref()),
            BreadcrumbTitle::Element(_) => None,
        }
    }
}

/// 分隔符（对齐 antd `separator`，支持文本与自定义元素工厂）。
#[derive(Clone)]
pub enum BreadcrumbSeparator {
    Text(SharedString),
    /// 分隔符会在每两个条目之间重复渲染，因此保存为可重复调用的工厂。
    Element(BreadcrumbSeparatorFactory),
}

impl BreadcrumbSeparator {
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self::Text(text.into())
    }

    pub fn element<E, F>(factory: F) -> Self
    where
        E: IntoElement,
        F: Fn() -> E + 'static,
    {
        Self::Element(Rc::new(move || factory().into_any_element()))
    }

    fn render(&self) -> Option<AnyElement> {
        match self {
            BreadcrumbSeparator::Text(text) => {
                if text.is_empty() {
                    None
                } else {
                    Some(div().child(text.clone()).into_any_element())
                }
            }
            BreadcrumbSeparator::Element(factory) => Some(factory()),
        }
    }
}

impl From<&str> for BreadcrumbSeparator {
    fn from(value: &str) -> Self {
        Self::text(value)
    }
}

impl From<String> for BreadcrumbSeparator {
    fn from(value: String) -> Self {
        Self::text(value)
    }
}

impl From<SharedString> for BreadcrumbSeparator {
    fn from(value: SharedString) -> Self {
        Self::text(value)
    }
}

/// 面包屑下拉菜单项。
pub struct BreadcrumbMenuItem {
    key: SharedString,
    label: BreadcrumbTitle,
    href: Option<SharedString>,
    disabled: bool,
    on_click: Option<BreadcrumbClickCallback>,
}

impl BreadcrumbMenuItem {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: BreadcrumbTitle::Text(label.into()),
            href: None,
            disabled: false,
            on_click: None,
        }
    }

    /// 使用自定义元素作为菜单项标签。
    pub fn element(key: impl Into<SharedString>, label: impl IntoElement) -> Self {
        Self {
            key: key.into(),
            label: BreadcrumbTitle::Element(label.into_any_element()),
            href: None,
            disabled: false,
            on_click: None,
        }
    }

    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = key.into();
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = BreadcrumbTitle::Text(label.into());
        self
    }

    pub fn label_element(mut self, label: impl IntoElement) -> Self {
        self.label = BreadcrumbTitle::Element(label.into_any_element());
        self
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        callback: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(callback));
        self
    }
}

/// 面包屑下拉菜单（对齐 antd `item.menu.items`）。
pub struct BreadcrumbMenu {
    items: Vec<BreadcrumbMenuItem>,
}

impl BreadcrumbMenu {
    pub fn new(items: impl IntoIterator<Item = BreadcrumbMenuItem>) -> Self {
        Self {
            items: items.into_iter().collect(),
        }
    }

    pub fn item(mut self, item: BreadcrumbMenuItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbMenuItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl From<Vec<BreadcrumbMenuItem>> for BreadcrumbMenu {
    fn from(items: Vec<BreadcrumbMenuItem>) -> Self {
        Self { items }
    }
}

impl<const N: usize> From<[BreadcrumbMenuItem; N]> for BreadcrumbMenu {
    fn from(items: [BreadcrumbMenuItem; N]) -> Self {
        Self {
            items: Vec::from(items),
        }
    }
}

/// 面包屑条目类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BreadcrumbItemType {
    #[default]
    Item,
    Separator,
}

/// 面包屑条目（对齐 antd `BreadcrumbItemType` / `BreadcrumbSeparatorType`）。
pub struct BreadcrumbItem {
    key: Option<SharedString>,
    item_type: BreadcrumbItemType,
    title: BreadcrumbTitle,
    icon: Option<AnyElement>,
    href: Option<SharedString>,
    path: Option<SharedString>,
    separator: Option<BreadcrumbTitle>,
    menu: Option<BreadcrumbMenu>,
    on_click: Option<BreadcrumbClickCallback>,
}

impl BreadcrumbItem {
    /// 创建文本标题条目。
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            key: None,
            item_type: BreadcrumbItemType::Item,
            title: BreadcrumbTitle::Text(title.into()),
            icon: None,
            href: None,
            path: None,
            separator: None,
            menu: None,
            on_click: None,
        }
    }

    /// 使用自定义元素作为标题（对应 antd `title: ReactNode`）。
    pub fn element(title: impl IntoElement) -> Self {
        Self {
            key: None,
            item_type: BreadcrumbItemType::Item,
            title: BreadcrumbTitle::Element(title.into_any_element()),
            icon: None,
            href: None,
            path: None,
            separator: None,
            menu: None,
            on_click: None,
        }
    }

    /// 创建分隔符类型条目（对应 antd `{ type: 'separator' }`）。
    pub fn separator() -> Self {
        Self {
            key: None,
            item_type: BreadcrumbItemType::Separator,
            title: BreadcrumbTitle::Text(SharedString::default()),
            icon: None,
            href: None,
            path: None,
            separator: None,
            menu: None,
            on_click: None,
        }
    }

    /// 创建带文本内容的分隔符类型条目。
    pub fn separator_text(text: impl Into<SharedString>) -> Self {
        Self::separator().separator_content(text)
    }

    /// 创建带自定义元素内容的分隔符类型条目。
    pub fn separator_element(element: impl IntoElement) -> Self {
        Self::separator().separator_element_inner(element)
    }

    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// 设置文本标题。
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = BreadcrumbTitle::Text(title.into());
        self
    }

    /// 设置自定义元素标题。
    pub fn title_element(mut self, title: impl IntoElement) -> Self {
        self.title = BreadcrumbTitle::Element(title.into_any_element());
        self
    }

    /// 设置标题图标（渲染在标题内容左侧，字号跟随 `iconFontSize` Token）。
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// 设置直接链接（对应 antd `href`）。
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// 设置路径片段（对应 antd `path`，会与前置 `path` 拼接为 `#/a/b`）。
    pub fn path(mut self, path: impl Into<SharedString>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// 旧版 antd `breadcrumbName` 别名，等价于 [`Self::title`]。
    pub fn breadcrumb_name(self, name: impl Into<SharedString>) -> Self {
        self.title(name)
    }

    /// 为分隔符类型条目设置文本内容。
    pub fn separator_content(mut self, separator: impl Into<SharedString>) -> Self {
        self.separator = Some(BreadcrumbTitle::Text(separator.into()));
        self
    }

    /// 为分隔符类型条目设置自定义元素内容。
    pub fn separator_element_inner(mut self, separator: impl IntoElement) -> Self {
        self.separator = Some(BreadcrumbTitle::Element(separator.into_any_element()));
        self
    }

    /// 设置下拉菜单（对应 antd `menu`）。
    pub fn menu(mut self, menu: impl Into<BreadcrumbMenu>) -> Self {
        self.menu = Some(menu.into());
        self
    }

    /// 添加单个下拉菜单项。
    pub fn menu_item(mut self, item: BreadcrumbMenuItem) -> Self {
        match &mut self.menu {
            Some(menu) => menu.items.push(item),
            None => self.menu = Some(BreadcrumbMenu::new([item])),
        }
        self
    }

    /// 点击回调（对应 antd `onClick`）。
    pub fn on_click(
        mut self,
        callback: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(callback));
        self
    }
}

// ======================================================================
// ==                       路径 / 参数工具                            ==
// ======================================================================

fn sorted_param_keys(params: &HashMap<SharedString, SharedString>) -> Vec<&SharedString> {
    let mut keys: Vec<&SharedString> = params.keys().collect();
    keys.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.as_ref().cmp(b.as_ref())));
    keys
}

/// 对齐 antd `getBreadcrumbName`：将文本中的 `:key` 替换为 params 中的值。
fn interpolate_params(
    text: &str,
    params: &HashMap<SharedString, SharedString>,
) -> SharedString {
    if params.is_empty() || !text.contains(':') {
        return SharedString::from(text.to_string());
    }
    let mut result = text.to_string();
    for key in sorted_param_keys(params) {
        let value = &params[key];
        let pattern = format!(":{key}");
        result = result.replace(&pattern, value.as_ref());
    }
    SharedString::from(result)
}

/// 对齐 antd `getPath`：去掉前导 `/` 并替换 `:key` 参数。
fn get_path(params: &HashMap<SharedString, SharedString>, path: &str) -> String {
    let mut merged = path.trim_start_matches('/').to_string();
    for key in sorted_param_keys(params) {
        let value = &params[key];
        let pattern = format!(":{key}");
        merged = merged.replace(&pattern, value.as_ref());
    }
    merged
}

fn render_breadcrumb_title(
    title: BreadcrumbTitle,
    icon: Option<AnyElement>,
    params: &HashMap<SharedString, SharedString>,
    icon_font_size: f32,
    icon_gap: f32,
) -> AnyElement {
    let mut content = div().flex().items_center();
    if let Some(icon) = icon {
        content = content.child(
            div()
                .flex()
                .items_center()
                .mr(px(icon_gap))
                .text_size(px(icon_font_size))
                .child(icon),
        );
    }
    match title {
        BreadcrumbTitle::Text(text) => content
            .child(interpolate_params(text.as_ref(), params))
            .into_any_element(),
        BreadcrumbTitle::Element(element) => content.child(element).into_any_element(),
    }
}

fn breadcrumb_instance_id(caller: &'static Location<'static>, key: Option<usize>) -> usize {
    let mut hasher = std::hash::DefaultHasher::new();
    caller.file().hash(&mut hasher);
    caller.line().hash(&mut hasher);
    caller.column().hash(&mut hasher);
    key.hash(&mut hasher);
    hasher.finish() as usize
}

// ======================================================================
// ==                       Breadcrumb 组件                            ==
// ======================================================================

#[derive(Clone)]
struct BreadcrumbRenderContext {
    token: Arc<GlobalToken>,
    component_token: BreadcrumbToken,
    params: HashMap<SharedString, SharedString>,
    dropdown_icon: Option<BreadcrumbDropdownIconFactory>,
    instance_id: usize,
}

/// antd Breadcrumb 面包屑。用法：
/// ```ignore
/// Breadcrumb::new().items([
///     BreadcrumbItem::new("Home"),
///     BreadcrumbItem::new("Application Center").href("#/app"),
///     BreadcrumbItem::new("Application"),
/// ])
///
/// Breadcrumb::new()
///     .separator(">")
///     .items([
///         BreadcrumbItem::new("Users").path("users"),
///         BreadcrumbItem::new(":id").path(":id"),
///     ])
///     .params([("id", "1")])
/// ```
#[derive(IntoElement)]
pub struct Breadcrumb {
    items: Vec<BreadcrumbItem>,
    separator: BreadcrumbSeparator,
    params: HashMap<SharedString, SharedString>,
    dropdown_icon: Option<BreadcrumbDropdownIconFactory>,
    theme: Option<Arc<GlobalToken>>,
    component_token: Option<BreadcrumbToken>,
    style: StyleRefinement,
    instance_key: Option<usize>,
    caller: &'static Location<'static>,
}

impl Default for Breadcrumb {
    fn default() -> Self {
        Self::new()
    }
}

impl Breadcrumb {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            separator: BreadcrumbSeparator::text("/"),
            params: HashMap::new(),
            dropdown_icon: None,
            theme: None,
            component_token: None,
            style: StyleRefinement::default(),
            instance_key: None,
            caller: Location::caller(),
        }
    }

    /// 添加单个条目。
    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }

    /// `item` 别名，便于链式写法。
    pub fn child(self, item: BreadcrumbItem) -> Self {
        self.item(item)
    }

    /// 批量设置条目（对应 antd `items`）。
    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// 旧版 antd `routes` 别名，等价于 [`Self::items`]。
    pub fn routes(self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items(items)
    }

    /// 使用条目列表创建 Breadcrumb。
    #[track_caller]
    pub fn with_items(items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        Self::new().items(items)
    }

    /// 设置全局分隔符文本（默认 `/`）。
    pub fn separator(mut self, separator: impl Into<SharedString>) -> Self {
        self.separator = BreadcrumbSeparator::text(separator);
        self
    }

    /// 设置全局分隔符类型。
    pub fn separator_kind(mut self, separator: impl Into<BreadcrumbSeparator>) -> Self {
        self.separator = separator.into();
        self
    }

    /// 使用自定义元素工厂作为全局分隔符。
    pub fn separator_with<E, F>(mut self, separator: F) -> Self
    where
        E: IntoElement,
        F: Fn() -> E + 'static,
    {
        self.separator = BreadcrumbSeparator::element(separator);
        self
    }

    /// 设置路径参数（对应 antd `params`）。
    pub fn params<K, V>(mut self, params: impl IntoIterator<Item = (K, V)>) -> Self
    where
        K: Into<SharedString>,
        V: Into<SharedString>,
    {
        self.params
            .extend(params.into_iter().map(|(k, v)| (k.into(), v.into())));
        self
    }

    /// 设置单个路径参数。
    pub fn param(mut self, key: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        self.params.insert(key.into(), value.into());
        self
    }

    /// 自定义下拉菜单箭头图标工厂（默认 `DownOutlined`）。
    pub fn dropdown_icon_with<E, F>(mut self, icon: F) -> Self
    where
        E: IntoElement,
        F: Fn() -> E + 'static,
    {
        self.dropdown_icon = Some(Rc::new(move || icon().into_any_element()));
        self
    }

    /// 指定全局主题 token。
    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }

    /// 直接覆盖组件级 Token。
    pub fn component_token(mut self, token: BreadcrumbToken) -> Self {
        self.component_token = Some(token);
        self
    }

    /// 同一调用点创建多个 Breadcrumb 时用于区分下拉菜单状态 id。
    pub fn instance_key(mut self, key: impl Hash) -> Self {
        let mut hasher = std::hash::DefaultHasher::new();
        key.hash(&mut hasher);
        self.instance_key = Some(hasher.finish() as usize);
        self
    }
}

impl Styled for Breadcrumb {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

fn render_separator(
    separator: Option<BreadcrumbTitle>,
    fallback: &BreadcrumbSeparator,
    ctx: &BreadcrumbRenderContext,
) -> Option<AnyElement> {
    let t = &ctx.token;
    let sep = ctx.component_token.separator_color.to_hsla();
    let margin = ctx.component_token.separator_margin as f32;

    let content = match separator {
        Some(content) => match content {
            BreadcrumbTitle::Text(text) => {
                if text.is_empty() {
                    None
                } else {
                    Some(div().child(text).into_any_element())
                }
            }
            BreadcrumbTitle::Element(element) => Some(element),
        },
        None => fallback.render(),
    }?;

    Some(
        div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .mx(px(margin))
            .text_size(px(t.map.font_size as f32))
            .line_height(relative(t.map.line_height as f32))
            .text_color(sep)
            .child(content)
            .into_any_element(),
    )
}

fn render_menu_panel(
    menu: BreadcrumbMenu,
    item_index: usize,
    ctx: &BreadcrumbRenderContext,
    state: Entity<PopoverState>,
) -> AnyElement {
    let t = ctx.token.clone();
    let component_token = ctx.component_token.clone();
    let params = ctx.params.clone();
    let instance_id = ctx.instance_id;

    let panel = div()
        .flex()
        .flex_col()
        .min_w(px(128.))
        .py(px(4.))
        .rounded(px(t.map.border_radius_lg as f32))
        .bg(t.map.color_bg_elevated.to_hsla())
        .border_1()
        .border_color(t.map.color_border_secondary.to_hsla())
        .shadow_sm()
        .text_size(px(t.map.font_size as f32))
        .line_height(relative(t.map.line_height as f32))
        .text_color(t.map.color_text.to_hsla());

    let rows = menu
        .items
        .into_iter()
        .enumerate()
        .map(move |(menu_index, menu_item)| {
            let BreadcrumbMenuItem {
                key,
                label,
                href: _href,
                disabled,
                on_click,
            } = menu_item;
            let label = render_breadcrumb_title(
                label,
                None,
                &params,
                component_token.icon_font_size as f32,
                t.alias.margin_xxs as f32,
            );
            let hover_bg = t.map.color_fill_tertiary.to_hsla();
            let text_color = if disabled {
                t.alias.color_text_disabled.to_hsla()
            } else {
                t.map.color_text.to_hsla()
            };
            let mut row = div()
                .id(SharedString::from(format!(
                    "breadcrumb-menu-{}-{}-{}-{}",
                    instance_id, item_index, menu_index, key
                )))
                .flex()
                .items_center()
                .px(px(12.))
                .py(px(6.))
                .text_color(text_color)
                .child(label);
            if disabled {
                row = row.cursor_default();
            } else {
                row = row.cursor_pointer().hover(move |style| style.bg(hover_bg));
                let state_for_click = state.clone();
                row = row.on_click(move |event, window, cx| {
                    if let Some(callback) = &on_click {
                        callback(event, window, cx);
                    }
                    let _ = state_for_click.update(cx, |state, cx| state.dismiss(window, cx));
                    cx.refresh_windows();
                });
            }
            row
        });

    panel.children(rows).into_any_element()
}

impl RenderOnce for Breadcrumb {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Breadcrumb {
            items,
            separator,
            params,
            dropdown_icon,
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
        let component_token = component_token.unwrap_or_else(|| token.breadcrumb_token(&config));
        let instance_id = breadcrumb_instance_id(caller, instance_key);

        let ctx = BreadcrumbRenderContext {
            token: token.clone(),
            component_token: component_token.clone(),
            params,
            dropdown_icon,
            instance_id,
        };

        let total = items.len();
        let mut paths: Vec<String> = Vec::new();
        let mut rendered: Vec<AnyElement> = Vec::new();

        for (index, item) in items.into_iter().enumerate() {
            let merged_path = item
                .path
                .as_ref()
                .map(|path| get_path(&ctx.params, path.as_ref()));
            if let Some(merged) = &merged_path {
                paths.push(merged.clone());
            }

            if item.item_type == BreadcrumbItemType::Separator {
                if let Some(el) =
                    render_separator(item.separator, &BreadcrumbSeparator::text("/"), &ctx)
                {
                    rendered.push(el);
                }
                continue;
            }

            let BreadcrumbItem {
                key: _key,
                item_type: _,
                title,
                icon,
                href,
                path: _,
                separator: _,
                menu,
                on_click,
            } = item;

            let is_last = index + 1 == total;
            let resolved_href = if !paths.is_empty() && merged_path.is_some() {
                Some(SharedString::from(format!("#/{}", paths.join("/"))))
            } else {
                href
            };

            let t = &ctx.token;
            let component_token = &ctx.component_token;
            let font_size = t.map.font_size as f32;
            let line_height = t.map.line_height as f32;
            let link_color = component_token.link_color.to_hsla();
            let link_hover_color = component_token.link_hover_color.to_hsla();
            let hover_bg = t.alias.color_bg_text_hover.to_hsla();
            let item_color = if is_last {
                component_token.last_item_color.to_hsla()
            } else {
                component_token.item_color.to_hsla()
            };
            let border_radius = t.map.border_radius_sm as f32;
            let padding_x = t.alias.padding_xxs as f32;
            let margin_x = -(t.alias.margin_xxs as f32);
            let font_height = t.map.font_height as f32;
            let icon_size = component_token.icon_font_size as f32;
            let icon_gap = t.alias.margin_xxs as f32;

            let has_href = resolved_href.is_some();
            let has_menu = menu.is_some();
            let is_link = has_href || has_menu;

            let title_content =
                render_breadcrumb_title(title, icon, &ctx.params, icon_size, icon_gap);
            let mut crumb = div().flex().items_center();

            if let Some(menu) = menu {
                let dropdown_icon = ctx
                    .dropdown_icon
                    .clone()
                    .unwrap_or_else(|| Rc::new(|| DownOutlined.into_any_element()));
                let popover_id = ElementId::named_usize(
                    SharedString::from(format!("breadcrumb-menu-{}", ctx.instance_id)),
                    index,
                );
                let dropdown = div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .ml(px(icon_gap))
                    .text_size(px(t.alias.font_size_icon as f32))
                    .child(dropdown_icon());
                let trigger_title = title_content;
                let popover = Popover::new(popover_id)
                    .anchor(GpuiAnchor::TopLeft)
                    .offset(px(4.))
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .trigger_with(move |is_open, _window, _cx| {
                        let color = if is_open {
                            link_hover_color
                        } else {
                            link_color
                        };
                        div()
                            .flex()
                            .items_center()
                            .h(px(font_height))
                            .px(px(padding_x))
                            .mx(px(margin_x))
                            .rounded(px(border_radius))
                            .cursor_pointer()
                            .text_size(px(font_size))
                            .line_height(relative(line_height))
                            .text_color(color)
                            .hover(move |style| {
                                style.text_color(link_hover_color).bg(hover_bg)
                            })
                            .child(trigger_title)
                            .child(dropdown)
                            .into_any_element()
                    });
                let ctx_for_menu = ctx.clone();
                let popover = popover.content(move |_state, _window, cx| {
                    let entity = cx.entity();
                    render_menu_panel(menu, index, &ctx_for_menu, entity)
                });
                crumb = crumb.child(popover);
            } else {
                let mut link_el = div()
                    .id(SharedString::from(format!(
                        "breadcrumb-item-{}-{}",
                        ctx.instance_id, index
                    )))
                    .flex()
                    .items_center()
                    .text_size(px(font_size))
                    .line_height(relative(line_height))
                    .text_color(if is_link { link_color } else { item_color });

                if is_link {
                    link_el = link_el
                        .h(px(font_height))
                        .px(px(padding_x))
                        .mx(px(margin_x))
                        .rounded(px(border_radius))
                        .hover(move |style| style.text_color(link_hover_color).bg(hover_bg));
                }
                if let Some(callback) = on_click {
                    link_el = link_el.cursor_pointer().on_click(move |event, window, cx| {
                        callback(event, window, cx);
                    });
                } else if is_link {
                    link_el = link_el.cursor_pointer();
                }
                link_el = link_el.child(title_content);
                crumb = crumb.child(link_el);
            }

            if !is_last {
                if let Some(sep_el) = render_separator(None, &separator, &ctx) {
                    crumb = crumb.child(sep_el);
                }
            }

            rendered.push(crumb.into_any_element());
        }

        div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .text_size(px(token.map.font_size as f32))
            .line_height(relative(token.map.line_height as f32))
            .text_color(component_token.item_color.to_hsla())
            .children(rendered)
            .refine_style(&style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{ComponentTheme, ThemeConfig};

    fn params(pairs: &[(&str, &str)]) -> HashMap<SharedString, SharedString> {
        pairs
            .iter()
            .map(|(k, v)| {
                (
                    SharedString::from(k.to_string()),
                    SharedString::from(v.to_string()),
                )
            })
            .collect()
    }

    #[test]
    fn interpolate_params_replaces_all_occurrences() {
        let p = params(&[("id", "42"), ("user_id", "7")]);
        assert_eq!(
            interpolate_params("Users/:user_id/:id/:missing", &p).as_ref(),
            "Users/7/42/:missing"
        );
        assert_eq!(interpolate_params("plain", &p).as_ref(), "plain");
        assert_eq!(
            interpolate_params("Users/:id", &HashMap::new()).as_ref(),
            "Users/:id"
        );
    }

    #[test]
    fn get_path_strips_leading_slash_and_interpolates() {
        let p = params(&[("id", "1")]);
        assert_eq!(get_path(&p, "/users/:id"), "users/1");
        assert_eq!(get_path(&p, "users/:id/posts"), "users/1/posts");
        assert_eq!(get_path(&HashMap::new(), "/a/b"), "a/b");
    }

    #[test]
    fn separator_defaults_and_empty_text() {
        let sep = BreadcrumbSeparator::text("/");
        assert!(sep.render().is_some());
        let empty = BreadcrumbSeparator::text("");
        assert!(empty.render().is_none());
        let default = Breadcrumb::new();
        assert!(matches!(
            default.separator,
            BreadcrumbSeparator::Text(ref text) if text.as_ref() == "/"
        ));
    }

    #[test]
    fn item_builders_store_type_and_metadata() {
        let item = BreadcrumbItem::new("Application Center")
            .key("app")
            .href("#/app")
            .path("app")
            .icon(DownOutlined)
            .on_click(|_, _, _| {});
        assert_eq!(item.item_type, BreadcrumbItemType::Item);
        assert_eq!(item.key.as_deref(), Some("app"));
        assert_eq!(item.href.as_deref(), Some("#/app"));
        assert_eq!(item.path.as_deref(), Some("app"));
        assert!(item.icon.is_some());
        assert!(item.on_click.is_some());

        let sep = BreadcrumbItem::separator_text(":");
        assert_eq!(sep.item_type, BreadcrumbItemType::Separator);
        assert_eq!(
            sep.separator.as_ref().and_then(BreadcrumbTitle::as_text),
            Some(":")
        );

        let plain_sep = BreadcrumbItem::separator();
        assert_eq!(plain_sep.item_type, BreadcrumbItemType::Separator);
        assert!(plain_sep.separator.is_none());
    }

    #[test]
    fn breadcrumb_builders_and_defaults() {
        let breadcrumb = Breadcrumb::new()
            .separator(">")
            .items([
                BreadcrumbItem::new("Home"),
                BreadcrumbItem::new("Users").href("#/users"),
            ])
            .param("id", "1")
            .param("name", "antd");
        assert_eq!(breadcrumb.items.len(), 2);
        assert_eq!(breadcrumb.params.len(), 2);
        assert!(matches!(
            breadcrumb.separator,
            BreadcrumbSeparator::Text(ref text) if text.as_ref() == ">"
        ));

        let with_routes = Breadcrumb::new().routes([BreadcrumbItem::new("Home")]);
        assert_eq!(with_routes.items.len(), 1);
    }

    #[test]
    fn breadcrumb_token_derives_antd_defaults() {
        let config = ThemeConfig::default();
        let token = GlobalToken::resolve(&config);
        let breadcrumb = token.breadcrumb_token(&config);
        assert_eq!(breadcrumb.item_color, token.alias.color_text_description);
        assert_eq!(breadcrumb.last_item_color, token.map.color_text);
        assert_eq!(breadcrumb.icon_font_size, 14.);
        assert_eq!(breadcrumb.link_color, token.alias.color_text_description);
        assert_eq!(breadcrumb.link_hover_color, token.map.color_text);
        assert_eq!(
            breadcrumb.separator_color,
            token.alias.color_text_description
        );
        assert_eq!(breadcrumb.separator_margin, 8.);
    }

    #[test]
    fn breadcrumb_token_patch_and_serde() {
        let mut config = ThemeConfig::default();
        config.components.insert(
            "Breadcrumb".to_string(),
            ComponentTheme {
                breadcrumb: Some(crate::theme::BreadcrumbTokenPatch {
                    item_color: Some(crate::theme::Rgba::parse("#b02121").unwrap()),
                    last_item_color: Some(crate::theme::Rgba::parse("#0f3a88").unwrap()),
                    icon_font_size: Some(28.),
                    link_color: Some(crate::theme::Rgba::parse("#979a42").unwrap()),
                    link_hover_color: Some(crate::theme::Rgba::parse("#9450c0").unwrap()),
                    separator_color: Some(crate::theme::Rgba::parse("#b41b60").unwrap()),
                    separator_margin: Some(22.),
                }),
                ..Default::default()
            },
        );
        let token = GlobalToken::resolve(&config);
        let breadcrumb = token.breadcrumb_token(&config);
        assert_eq!(breadcrumb.item_color.to_hex(), "#b02121");
        assert_eq!(breadcrumb.last_item_color.to_hex(), "#0f3a88");
        assert_eq!(breadcrumb.icon_font_size, 28.);
        assert_eq!(breadcrumb.link_color.to_hex(), "#979a42");
        assert_eq!(breadcrumb.link_hover_color.to_hex(), "#9450c0");
        assert_eq!(breadcrumb.separator_color.to_hex(), "#b41b60");
        assert_eq!(breadcrumb.separator_margin, 22.);

        let json = serde_json::to_value(&breadcrumb).unwrap();
        assert_eq!(json["itemColor"], "#b02121");
        assert_eq!(json["iconFontSize"], 28.0);
        assert_eq!(json["separatorMargin"], 22.0);
    }
}
