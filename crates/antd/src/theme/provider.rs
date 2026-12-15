//! 主题的 gpui 集成：全局主题、局部主题（ThemeScope）、投影到 gpui-base。

use std::cell::RefCell;
use std::sync::Arc;

use gpui::{App, Global};

use super::color::Rgba;
use super::global::{GlobalToken, ThemeConfig};
use super::types::ShadowList;

/// 安装在 gpui 全局的主题（含配置与解析结果）。
pub struct AntTheme {
    pub config: ThemeConfig,
    pub token: Arc<GlobalToken>,
}

impl Global for AntTheme {}

impl AntTheme {
    /// 安装默认（亮色）主题。
    pub fn init(cx: &mut App) {
        Self::update(cx, ThemeConfig::default());
    }

    /// 切换全局主题：重新解析并投影到 gpui-base。
    pub fn update(cx: &mut App, config: ThemeConfig) {
        let token = Arc::new(GlobalToken::resolve(&config));
        cx.set_global(AntTheme {
            config,
            token: token.clone(),
        });
        apply_to_base(cx, &token);
    }

    /// 全局主题 token。
    pub fn token(cx: &App) -> Arc<GlobalToken> {
        cx.global::<AntTheme>().token.clone()
    }
}

thread_local! {
    /// 局部主题环境栈（构建期压栈，组件构建时取栈顶）。
    static SCOPE: RefCell<Vec<Arc<GlobalToken>>> = const { RefCell::new(Vec::new()) };
}

/// 在局部主题下构建子树（对应 antd 嵌套 `ConfigProvider`）。
///
/// 注意：子树必须在闭包内**延迟构建**，builder 链自底向上求值，
/// eager 构建的子组件拿不到作用域主题。
pub fn scoped<R>(token: Arc<GlobalToken>, f: impl FnOnce() -> R) -> R {
    SCOPE.with(|s| s.borrow_mut().push(token));
    let out = f();
    SCOPE.with(|s| {
        s.borrow_mut().pop();
    });
    out
}

/// 当前生效主题：显式句柄 > 环境栈顶 > 全局。
pub fn current(cx: &App) -> Arc<GlobalToken> {
    if let Some(token) = SCOPE.with(|s| s.borrow().last().cloned()) {
        return token;
    }
    cx.try_global::<AntTheme>()
        .map(|t| t.token.clone())
        .unwrap_or_else(|| Arc::new(GlobalToken::resolve(&ThemeConfig::default())))
}

/// 解析一个主题配置（不安装，用于局部主题等）。
pub fn resolve(config: &ThemeConfig) -> Arc<GlobalToken> {
    Arc::new(GlobalToken::resolve(config))
}

fn shadow_to_gpui(shadows: &ShadowList) -> Vec<gpui::BoxShadow> {
    shadows
        .0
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

fn text_style(size: f64, line_height: f64, weight: gpui::FontWeight) -> gpui::base::TextStyleToken {
    let mut style = gpui::base::TextStyleToken::default();
    style.size = gpui::px(size as f32);
    style.line_height = gpui::px((size * line_height) as f32);
    style.weight = weight;
    style
}

/// 投影到 gpui-base `SemanticThemeTokens`（有损桥接，见方案 4.1）。
pub fn apply_to_base(cx: &mut App, token: &GlobalToken) {
    let (map, alias) = (&token.map, &token.alias);
    let base = gpui::base::Theme::global_mut(cx);
    let c = Rgba::to_hsla;

    // 颜色
    base.tokens.colors.background = c(map.color_bg_layout);
    base.tokens.colors.foreground = c(map.color_text);
    base.tokens.colors.surface = c(map.color_bg_container);
    base.tokens.colors.surface_foreground = c(map.color_text);
    base.tokens.colors.primary = c(map.color_primary);
    base.tokens.colors.primary_foreground = c(alias.color_text_light_solid);
    base.tokens.colors.secondary = c(map.color_fill_secondary);
    base.tokens.colors.secondary_foreground = c(map.color_text_secondary);
    base.tokens.colors.muted = c(map.color_fill_tertiary);
    base.tokens.colors.muted_foreground = c(map.color_text_tertiary);
    base.tokens.colors.accent = c(map.color_primary_bg);
    base.tokens.colors.accent_foreground = c(map.color_primary_text);
    base.tokens.colors.destructive = c(map.color_error);
    base.tokens.colors.destructive_foreground = c(alias.color_text_light_solid);
    base.tokens.colors.border = c(map.color_border);
    base.tokens.colors.input = c(map.color_border);
    base.tokens.colors.ring = c(alias.control_outline);
    base.tokens.colors.selection = map.color_primary_bg.set_a(0.3).to_hsla();

    // 圆角（近似映射）
    base.tokens.radius.none = gpui::px(0.);
    base.tokens.radius.sm = gpui::px(map.border_radius_sm as f32);
    base.tokens.radius.md = gpui::px(map.border_radius_lg as f32 / 2. + token.seed.border_radius as f32 / 2.);
    base.tokens.radius.lg = gpui::px(map.border_radius_lg as f32);
    base.tokens.radius.xl = gpui::px((map.border_radius_lg + map.border_radius_outer) as f32);
    base.tokens.radius.full = gpui::px(9999.);

    // 间距
    base.tokens.spacing.xxs = gpui::px(alias.padding_xxs as f32);
    base.tokens.spacing.xs = gpui::px(alias.padding_xs as f32);
    base.tokens.spacing.sm = gpui::px(alias.padding_sm as f32);
    base.tokens.spacing.md = gpui::px(alias.padding as f32);
    base.tokens.spacing.lg = gpui::px(alias.padding_lg as f32);
    base.tokens.spacing.xl = gpui::px(alias.padding_xl as f32);
    base.tokens.spacing.xxl = gpui::px(alias.margin_xxl as f32);

    // 字体
    base.tokens.typography.sans = token.seed.font_family.clone().into();
    base.tokens.typography.mono = token.seed.font_family_code.clone().into();
    base.tokens.typography.xs = text_style(map.font_size_sm, map.line_height_sm, gpui::FontWeight::NORMAL);
    base.tokens.typography.sm = text_style(map.font_size, map.line_height, gpui::FontWeight::NORMAL);
    base.tokens.typography.md = text_style(map.font_size_lg, map.line_height_lg, gpui::FontWeight::NORMAL);
    base.tokens.typography.lg = text_style(map.font_size_xl, map.line_height_heading4, gpui::FontWeight::NORMAL);
    base.tokens.typography.xl = text_style(map.font_size_heading5, map.line_height_heading5, gpui::FontWeight::NORMAL);
    base.tokens.typography.mono_md = text_style(map.font_size_sm, map.line_height_sm, gpui::FontWeight::NORMAL);

    // 阴影
    base.tokens.shadow.sm = shadow_to_gpui(&alias.box_shadow_tertiary);
    base.tokens.shadow.md = shadow_to_gpui(&alias.box_shadow_secondary);
    base.tokens.shadow.lg = shadow_to_gpui(&alias.box_shadow);
}
