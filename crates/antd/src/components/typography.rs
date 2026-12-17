//! antd 风格 Typography 排版组件（简化壳子）：直接渲染文本，Title 提供更大更粗的字号。

use std::hash::{Hash, Hasher};
use std::panic::Location;
use std::sync::Arc;

use gpui::prelude::*;
use gpui::{
    div, px, relative, AnyElement, App, ClickEvent, Div, FontWeight, IntoElement, ParentElement,
    Pixels, RenderOnce, SharedString, Styled, StyledText, Window,
};

use crate::theme::{self, GlobalToken, Rgba};

/// 文本语义类型（对齐 antd Typography `type`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TypographyType {
    #[default]
    Default,
    Secondary,
    Success,
    Warning,
    Danger,
}

impl TypographyType {
    fn color(self, token: &GlobalToken) -> Rgba {
        match self {
            TypographyType::Default => token.map.color_text,
            TypographyType::Secondary => token.alias.color_text_description,
            TypographyType::Success => token.map.color_success_text,
            TypographyType::Warning => token.map.color_warning_text,
            TypographyType::Danger => token.map.color_error_text,
        }
    }
}

/// 各文本组件共享的基础样式。
#[derive(Default)]
struct TextStyle {
    ty: TypographyType,
    strong: bool,
    italic: bool,
    underline: bool,
    delete: bool,
    code: bool,
    keyboard: bool,
    mark: bool,
    disabled: bool,
}

impl TextStyle {
    fn color(&self, token: &GlobalToken, default: Rgba) -> Rgba {
        if self.disabled {
            token.alias.color_text_disabled
        } else if self.ty == TypographyType::Default {
            default
        } else {
            self.ty.color(token)
        }
    }
}

macro_rules! impl_text_builders {
    ($ty:ident) => {
        impl $ty {
            pub fn type_(mut self, ty: TypographyType) -> Self {
                self.style.ty = ty;
                self
            }
            pub fn secondary(mut self) -> Self {
                self.style.ty = TypographyType::Secondary;
                self
            }
            pub fn success(mut self) -> Self {
                self.style.ty = TypographyType::Success;
                self
            }
            pub fn warning(mut self) -> Self {
                self.style.ty = TypographyType::Warning;
                self
            }
            pub fn danger(mut self) -> Self {
                self.style.ty = TypographyType::Danger;
                self
            }
            pub fn strong(mut self) -> Self {
                self.style.strong = true;
                self
            }
            pub fn italic(mut self) -> Self {
                self.style.italic = true;
                self
            }
            pub fn underline(mut self) -> Self {
                self.style.underline = true;
                self
            }
            pub fn delete(mut self) -> Self {
                self.style.delete = true;
                self
            }
            pub fn code(mut self) -> Self {
                self.style.code = true;
                self
            }
            pub fn keyboard(mut self) -> Self {
                self.style.keyboard = true;
                self
            }
            pub fn mark(mut self) -> Self {
                self.style.mark = true;
                self
            }
            pub fn disabled(mut self) -> Self {
                self.style.disabled = true;
                self
            }
            pub fn set_disabled(mut self, disabled: bool) -> Self {
                self.style.disabled = disabled;
                self
            }
            pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
                self.theme = Some(theme);
                self
            }
        }
    };
}

/// 渲染单个文本节点，应用共享文本样式。
fn render_text(
    text: SharedString,
    font_size: f64,
    line_height: f64,
    default_color: Rgba,
    default_weight: FontWeight,
    style: &TextStyle,
    token: &GlobalToken,
) -> Div {
    let color = style.color(token, default_color);
    let font_size = if style.code {
        font_size * 0.85
    } else if style.keyboard {
        font_size * 0.9
    } else {
        font_size
    };
    let weight = if style.strong {
        FontWeight(token.alias.font_weight_strong as f32)
    } else {
        default_weight
    };

    let mut el = div()
        .min_w_0()
        .text_color(color.to_hsla())
        .text_size(px(font_size as f32))
        .line_height(relative(line_height as f32))
        .font_weight(weight);

    if style.italic {
        el = el.italic();
    }
    if style.underline {
        el = el.underline();
    }
    if style.delete {
        el = el.line_through();
    }
    if style.disabled {
        el = el.cursor_not_allowed();
    }
    if style.mark {
        el = el.bg(token.map.color_warning_bg.to_hsla());
    }
    if style.code || style.keyboard {
        el = el.font_family(token.seed.font_family_code.clone());
    }
    el.child(StyledText::new(text))
}

// ---------------------------------------------------------------------------
// Typography 包装器
// ---------------------------------------------------------------------------

/// 排版容器（对齐 antd `<Typography>`），统一文字颜色与行高。
#[derive(Default, IntoElement)]
pub struct Typography {
    children: Vec<AnyElement>,
    theme: Option<Arc<GlobalToken>>,
}

impl Typography {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(|c| c.into_any_element()));
        self
    }

    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }
}

impl RenderOnce for Typography {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let token = self.theme.unwrap_or_else(|| theme::current(cx));
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .text_color(token.map.color_text.to_hsla())
            .line_height(relative(token.map.line_height as f32))
            .children(self.children)
    }
}

// ---------------------------------------------------------------------------
// Title / Paragraph / Text / Link
// ---------------------------------------------------------------------------

/// 标题（对齐 antd `Typography.Title`），`level` 1–5 依次缩小，默认加粗。
#[derive(IntoElement)]
pub struct Title {
    text: SharedString,
    level: u8,
    style: TextStyle,
    margin_top: Option<Pixels>,
    margin_bottom: Option<Pixels>,
    theme: Option<Arc<GlobalToken>>,
}

impl Title {
    #[track_caller]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            level: 1,
            style: TextStyle::default(),
            margin_top: None,
            margin_bottom: None,
            theme: None,
        }
    }

    /// 重要程度 1–5（越界时夹到 1..=5）。
    pub fn level(mut self, level: u8) -> Self {
        self.level = level.clamp(1, 5);
        self
    }

    pub fn m_0(mut self) -> Self {
        self.margin_top = Some(px(0.));
        self.margin_bottom = Some(px(0.));
        self
    }

    pub fn margin_top(mut self, top: impl Into<Pixels>) -> Self {
        self.margin_top = Some(top.into());
        self
    }

    pub fn margin_bottom(mut self, bottom: impl Into<Pixels>) -> Self {
        self.margin_bottom = Some(bottom.into());
        self
    }
}
impl_text_builders!(Title);

impl RenderOnce for Title {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let token = self.theme.unwrap_or_else(|| theme::current(cx));
        let config = cx
            .try_global::<theme::AntTheme>()
            .map(|t| t.config.clone())
            .unwrap_or_default();
        let typo = token.typography_token(&config);
        let (font_size, line_height) = match self.level {
            1 => (token.map.font_size_heading1, token.map.line_height_heading1),
            2 => (token.map.font_size_heading2, token.map.line_height_heading2),
            3 => (token.map.font_size_heading3, token.map.line_height_heading3),
            4 => (token.map.font_size_heading4, token.map.line_height_heading4),
            _ => (token.map.font_size_heading5, token.map.line_height_heading5),
        };
        let style = TextStyle {
            strong: true,
            ..self.style
        };
        let text = render_text(
            self.text,
            font_size,
            line_height,
            token.alias.color_text_heading,
            FontWeight(token.alias.font_weight_strong as f32),
            &style,
            &token,
        );
        div()
            .mt(self
                .margin_top
                .unwrap_or_else(|| px((font_size * typo.title_margin_top) as f32)))
            .mb(self
                .margin_bottom
                .unwrap_or_else(|| px((font_size * typo.title_margin_bottom) as f32)))
            .child(text)
    }
}

/// 段落（对齐 antd `Typography.Paragraph`），默认下边距 1em，可混排子元素。
#[derive(IntoElement)]
pub struct Paragraph {
    text: SharedString,
    children: Vec<AnyElement>,
    style: TextStyle,
    theme: Option<Arc<GlobalToken>>,
}

impl Paragraph {
    #[track_caller]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            children: Vec::new(),
            style: TextStyle::default(),
            theme: None,
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(|c| c.into_any_element()));
        self
    }
}
impl_text_builders!(Paragraph);

impl RenderOnce for Paragraph {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let token = self.theme.unwrap_or_else(|| theme::current(cx));
        let font_size = token.map.font_size;
        let text = render_text(
            self.text,
            font_size,
            token.map.line_height,
            token.map.color_text,
            FontWeight::NORMAL,
            &self.style,
            &token,
        );
        let mut row = div()
            .flex()
            .flex_wrap()
            .items_baseline()
            .min_w_0()
            .mb(px(font_size as f32));
        if !self.children.is_empty() {
            row = row.child(text).children(self.children);
        } else {
            row = row.child(text);
        }
        row
    }
}

/// 文本（对齐 antd `Typography.Text`）。
#[derive(IntoElement)]
pub struct Text {
    text: SharedString,
    style: TextStyle,
    theme: Option<Arc<GlobalToken>>,
}

impl Text {
    #[track_caller]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            style: TextStyle::default(),
            theme: None,
        }
    }
}
impl_text_builders!(Text);

impl RenderOnce for Text {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let token = self.theme.unwrap_or_else(|| theme::current(cx));
        render_text(
            self.text,
            token.map.font_size,
            token.map.line_height,
            token.map.color_text,
            FontWeight::NORMAL,
            &self.style,
            &token,
        )
    }
}

/// 链接（对齐 antd `Typography.Link`）。
#[derive(IntoElement)]
pub struct Link {
    text: SharedString,
    href: Option<SharedString>,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    style: TextStyle,
    caller: &'static Location<'static>,
    theme: Option<Arc<GlobalToken>>,
}

impl Link {
    #[track_caller]
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            href: None,
            on_click: None,
            style: TextStyle::default(),
            caller: Location::caller(),
            theme: None,
        }
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn on_click(
        mut self,
        callback: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(callback));
        self
    }
}
impl_text_builders!(Link);

impl RenderOnce for Link {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let token = self.theme.unwrap_or_else(|| theme::current(cx));
        let font_size = token.map.font_size;
        let disabled = self.style.disabled;
        let color = if disabled {
            token.alias.color_text_disabled
        } else {
            token.map.color_link
        };
        let hover_color = token.map.color_link_hover.to_hsla();

        let mut hasher = std::hash::DefaultHasher::new();
        self.text.hash(&mut hasher);
        self.caller.line().hash(&mut hasher);
        self.caller.column().hash(&mut hasher);
        let id = format!("antd-typo-link-{:x}", hasher.finish());

        let href = self.href;
        let on_click = self.on_click;
        let mut el = div()
            .id(id)
            .min_w_0()
            .text_size(px(font_size as f32))
            .line_height(relative(token.map.line_height as f32))
            .text_color(color.to_hsla())
            .child(StyledText::new(self.text));

        if self.style.strong {
            el = el.font_weight(FontWeight(token.alias.font_weight_strong as f32));
        }
        if self.style.italic {
            el = el.italic();
        }
        if self.style.underline {
            el = el.underline();
        }
        if self.style.delete {
            el = el.line_through();
        }
        if disabled {
            el = el.cursor_not_allowed();
        } else {
            el = el
                .cursor_pointer()
                .hover(move |s| s.text_color(hover_color))
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    if let Some(cb) = &on_click {
                        cb(event, window, cx);
                    }
                    if let Some(href) = &href {
                        cx.open_url(href.as_ref());
                    }
                });
        }
        el
    }
}

/// 引用块（对齐 Typography 内 `blockquote` 重置样式）。
#[derive(IntoElement)]
pub struct Blockquote {
    text: SharedString,
    theme: Option<Arc<GlobalToken>>,
}

impl Blockquote {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            theme: None,
        }
    }

    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }
}

impl RenderOnce for Blockquote {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let token = self.theme.unwrap_or_else(|| theme::current(cx));
        let font_size = token.map.font_size;
        let border = Rgba::from_bytes(100, 100, 100, 51);
        div()
            .my(px(font_size as f32))
            .pl(px((font_size * 0.6) as f32))
            .border_l(px(4.))
            .border_color(border.to_hsla())
            .opacity(0.85)
            .text_color(token.map.color_text.to_hsla())
            .text_size(px(font_size as f32))
            .line_height(relative(token.map.line_height as f32))
            .child(StyledText::new(self.text))
    }
}

/// 预格式化文本块（对齐 Typography 内 `pre` 重置样式）。
#[derive(IntoElement)]
pub struct Pre {
    text: SharedString,
    theme: Option<Arc<GlobalToken>>,
}

impl Pre {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            theme: None,
        }
    }

    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }
}

impl RenderOnce for Pre {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let token = self.theme.unwrap_or_else(|| theme::current(cx));
        let font_size = token.map.font_size;
        let bg = Rgba::from_bytes(150, 150, 150, 26);
        let border = Rgba::from_bytes(100, 100, 100, 51);
        div()
            .my(px(font_size as f32))
            .px(px((font_size * 0.6) as f32))
            .py(px((font_size * 0.4) as f32))
            .bg(bg.to_hsla())
            .border_1()
            .border_color(border.to_hsla())
            .rounded(px(3.))
            .font_family(token.seed.font_family_code.clone())
            .text_color(token.map.color_text.to_hsla())
            .text_size(px(font_size as f32))
            .line_height(relative(token.map.line_height as f32))
            .child(StyledText::new(self.text))
    }
}
