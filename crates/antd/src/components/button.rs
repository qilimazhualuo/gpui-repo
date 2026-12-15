//! antd 风格 Button（builder API，gpui 实现）。

use std::hash::{Hash, Hasher};
use std::panic::Location;
use std::sync::Arc;

use gpui::prelude::*;
use gpui::{div, px, App, ClickEvent, SharedString, Window};

use crate::theme::{self, ButtonToken, GlobalToken, Rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Default,
    Primary,
    Dashed,
    Text,
    Link,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    Large,
    #[default]
    Middle,
    Small,
}

/// antd Button。用法：
/// ```ignore
/// Button::new("主要按钮").primary().on_click(...)
/// ```
#[derive(IntoElement)]
pub struct Button {
    label: SharedString,
    variant: ButtonVariant,
    danger: bool,
    ghost: bool,
    block: bool,
    size: ButtonSize,
    disabled: bool,
    loading: bool,
    theme: Option<Arc<GlobalToken>>,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    /// 构造调用点，用于生成跨帧稳定的元素 ID（点击配对依赖它）。
    caller: &'static Location<'static>,
}

impl Button {
    #[track_caller]
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: ButtonVariant::Default,
            danger: false,
            ghost: false,
            block: false,
            size: ButtonSize::Middle,
            disabled: false,
            loading: false,
            theme: None,
            on_click: None,
            caller: Location::caller(),
        }
    }

    /// 由调用点 + 文案推导的稳定元素 ID。
    fn element_id(&self) -> (&'static str, usize) {
        let mut hasher = std::hash::DefaultHasher::new();
        self.caller.file().hash(&mut hasher);
        self.caller.line().hash(&mut hasher);
        self.caller.column().hash(&mut hasher);
        self.label.hash(&mut hasher);
        ("antd-button", hasher.finish() as usize)
    }

    pub fn primary(mut self) -> Self {
        self.variant = ButtonVariant::Primary;
        self
    }
    pub fn dashed(mut self) -> Self {
        self.variant = ButtonVariant::Dashed;
        self
    }
    pub fn text(mut self) -> Self {
        self.variant = ButtonVariant::Text;
        self
    }
    pub fn link(mut self) -> Self {
        self.variant = ButtonVariant::Link;
        self
    }
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
    pub fn ghost(mut self) -> Self {
        self.ghost = true;
        self
    }
    pub fn block(mut self) -> Self {
        self.block = true;
        self
    }
    pub fn large(mut self) -> Self {
        self.size = ButtonSize::Large;
        self
    }
    pub fn small(mut self) -> Self {
        self.size = ButtonSize::Small;
        self
    }
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
    pub fn loading(mut self) -> Self {
        self.loading = true;
        self
    }
    pub fn set_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn set_loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
    /// 显式主题句柄（优先级高于环境栈/全局）。
    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }
    pub fn on_click(
        mut self,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

/// 单个状态的样式解算结果。
#[derive(Debug, Clone)]
struct Style {
    bg: Rgba,
    text: Rgba,
    border: Rgba,
    dashed: bool,
    shadow: theme::ShadowList,
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let token = self
            .theme
            .clone()
            .unwrap_or_else(|| theme::current(cx));
        let config = cx
            .try_global::<theme::AntTheme>()
            .map(|t| t.config.clone())
            .unwrap_or_default();
        let btn: ButtonToken = token.button_token(&config);
        let (map, alias) = (&token.map, &token.alias);

        let (height, font_size, padding_inline, radius) = match self.size {
            ButtonSize::Large => (
                map.control_height_lg,
                btn.content_font_size_lg,
                btn.padding_inline_lg,
                token.seed.border_radius,
            ),
            ButtonSize::Middle => (
                map.control_height,
                btn.content_font_size,
                btn.padding_inline,
                token.seed.border_radius,
            ),
            ButtonSize::Small => (
                map.control_height_sm,
                btn.content_font_size_sm,
                btn.padding_inline_sm,
                map.border_radius_sm,
            ),
        };

        // —— 基础（default variant）——
        let mut base = Style {
            bg: if self.ghost {
                btn.ghost_bg
            } else {
                btn.default_bg
            },
            text: if self.ghost {
                btn.default_ghost_color
            } else {
                btn.default_color
            },
            border: if self.ghost {
                btn.default_ghost_border_color
            } else {
                btn.default_border_color
            },
            dashed: self.variant == ButtonVariant::Dashed,
            shadow: btn.default_shadow.clone(),
        };
        let mut hover = Style {
            bg: btn.default_hover_bg,
            text: btn.default_hover_color,
            border: btn.default_hover_border_color,
            dashed: base.dashed,
            shadow: btn.default_shadow.clone(),
        };
        let mut active = Style {
            bg: btn.default_active_bg,
            text: btn.default_active_color,
            border: btn.default_active_border_color,
            dashed: base.dashed,
            shadow: btn.default_shadow.clone(),
        };

        match self.variant {
            ButtonVariant::Primary => {
                let (bg, bg_hover, bg_active) = if self.danger {
                    (map.color_error, map.color_error_hover, map.color_error_active)
                } else {
                    (
                        map.color_primary,
                        map.color_primary_hover,
                        map.color_primary_active,
                    )
                };
                base = Style {
                    bg,
                    text: if self.danger {
                        btn.danger_color
                    } else {
                        btn.primary_color
                    },
                    border: bg,
                    dashed: false,
                    shadow: if self.danger {
                        btn.danger_shadow.clone()
                    } else {
                        btn.primary_shadow.clone()
                    },
                };
                hover = Style {
                    bg: bg_hover,
                    text: base.text,
                    border: bg_hover,
                    dashed: false,
                    shadow: base.shadow.clone(),
                };
                active = Style {
                    bg: bg_active,
                    text: base.text,
                    border: bg_active,
                    dashed: false,
                    shadow: base.shadow.clone(),
                };
            }
            ButtonVariant::Default | ButtonVariant::Dashed => {
                if self.danger {
                    base.text = map.color_error_text;
                    base.border = map.color_error_border;
                    hover.text = map.color_error_hover;
                    hover.border = map.color_error_border_hover;
                    active.text = map.color_error_active;
                    active.border = map.color_error_active;
                }
            }
            ButtonVariant::Text => {
                base = Style {
                    bg: Rgba::new(0., 0., 0., 0.),
                    text: if self.danger {
                        map.color_error_text
                    } else {
                        btn.text_text_color
                    },
                    border: Rgba::new(0., 0., 0., 0.),
                    dashed: false,
                    shadow: theme::ShadowList::default(),
                };
                hover = Style {
                    bg: alias.color_bg_text_hover,
                    text: if self.danger {
                        map.color_error_hover
                    } else {
                        btn.text_text_hover_color
                    },
                    border: Rgba::new(0., 0., 0., 0.),
                    dashed: false,
                    shadow: theme::ShadowList::default(),
                };
                active = Style {
                    bg: alias.color_bg_text_active,
                    text: if self.danger {
                        map.color_error_active
                    } else {
                        btn.text_text_active_color
                    },
                    border: Rgba::new(0., 0., 0., 0.),
                    dashed: false,
                    shadow: theme::ShadowList::default(),
                };
            }
            ButtonVariant::Link => {
                base = Style {
                    bg: Rgba::new(0., 0., 0., 0.),
                    text: if self.danger {
                        map.color_error_text
                    } else {
                        map.color_link
                    },
                    border: Rgba::new(0., 0., 0., 0.),
                    dashed: false,
                    shadow: theme::ShadowList::default(),
                };
                hover = Style {
                    bg: Rgba::new(0., 0., 0., 0.),
                    text: if self.danger {
                        map.color_error_hover
                    } else {
                        map.color_link_hover
                    },
                    border: Rgba::new(0., 0., 0., 0.),
                    dashed: false,
                    shadow: theme::ShadowList::default(),
                };
                active = Style {
                    bg: Rgba::new(0., 0., 0., 0.),
                    text: if self.danger {
                        map.color_error_active
                    } else {
                        map.color_link_active
                    },
                    border: Rgba::new(0., 0., 0., 0.),
                    dashed: false,
                    shadow: theme::ShadowList::default(),
                };
            }
        }

        // —— 禁用态覆盖 ——
        if self.disabled {
            base = Style {
                bg: match self.variant {
                    ButtonVariant::Primary => map.color_fill,
                    ButtonVariant::Text | ButtonVariant::Link => Rgba::new(0., 0., 0., 0.),
                    _ if self.variant == ButtonVariant::Dashed => btn.dashed_bg_disabled,
                    _ => btn.default_bg_disabled,
                },
                text: alias.color_text_disabled,
                border: btn.border_color_disabled,
                dashed: base.dashed,
                shadow: theme::ShadowList::default(),
            };
            hover = base.clone();
            active = base.clone();
        }

        let opacity = if self.loading {
            alias.opacity_loading
        } else {
            1.0
        };

        // —— 构建元素 ——
        let element_id = self.element_id();
        let inner = div()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(btn.icon_gap as f32))
            .when(self.loading, |el| el.child(spinner(font_size, base.text)))
            .child(
                div()
                    .text_size(px(font_size as f32))
                    .text_color(base.text.to_hsla())
                    .font_weight(gpui::FontWeight(btn.font_weight as f32))
                    .whitespace_nowrap()
                    .child(self.label.clone()),
            );

        let el = div()
            .id(element_id)
            .flex()
            .items_center()
            .justify_center()
            .when(self.block, |el| el.w_full())
            .when(!self.block, |el| el.px(px(padding_inline as f32)))
            .h(px(height as f32))
            .rounded(px(radius as f32))
            .bg(base.bg.to_hsla())
            .text_color(base.text.to_hsla())
            .border_1()
            .border_color(base.border.to_hsla())
            .map(|el| {
                if base.dashed {
                    el.border_dashed()
                } else {
                    el
                }
            })
            .map(|el| {
                if base.shadow.0.is_empty() {
                    el
                } else {
                    el.shadow(base.shadow.to_gpui_shadows())
                }
            })
            .opacity(opacity as f32)
            .when(!self.disabled, |el| {
                el.cursor_pointer()
                    .hover(move |s| {
                        s.bg(hover.bg.to_hsla())
                            .text_color(hover.text.to_hsla())
                            .border_color(hover.border.to_hsla())
                    })
                    .active(move |s| {
                        s.bg(active.bg.to_hsla())
                            .text_color(active.text.to_hsla())
                            .border_color(active.border.to_hsla())
                    })
            })
            .when(self.disabled, |el| el.cursor_default())
            .child(inner);

        let el = match self.on_click {
            Some(callback) if !self.disabled && !self.loading => {
                // 回调后强制刷新：普通闭包不会像 entity listener 一样自动 notify。
                el.on_click(move |event, window, cx| {
                    callback(event, window, cx);
                    window.refresh();
                })
            }
            _ => el,
        };
        el
    }
}

/// 简易加载指示器（静态圆环）。
fn spinner(font_size: f64, color: Rgba) -> impl IntoElement {
    let size = (font_size * 1.0).max(12.);
    div()
        .size(px(size as f32))
        .rounded_full()
        .border_2()
        .border_color(color.set_a(0.35).to_hsla())
        .border_dashed()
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
                offset: gpui::point(gpui::px(s.x as f32), gpui::px(s.y as f32)),
                blur_radius: gpui::px(s.blur as f32),
                spread_radius: gpui::px(s.spread as f32),
                inset: s.inset,
            })
            .collect()
    }
}
