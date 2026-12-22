//! antd Design Token 体系（Seed → Map → Alias → Component）。

pub mod algorithm;
pub mod color;
pub mod component_token;
pub mod derive;
pub mod global;
pub mod palette;
pub mod provider;
pub mod token;
pub mod types;

pub use algorithm::Algorithm;
pub use color::Rgba;
pub use component_token::{
    AnchorToken, AnchorTokenPatch, BreadcrumbToken, BreadcrumbTokenPatch, ButtonToken,
    ButtonTokenPatch, DividerToken, DividerTokenPatch, DropdownToken, DropdownTokenPatch,
    FloatButtonToken, FloatButtonTokenPatch, LayoutToken, LayoutTokenPatch, MenuToken,
    MenuTokenPatch, PaginationToken, PaginationTokenPatch, SplitterToken, SplitterTokenPatch,
    TypographyToken, TypographyTokenPatch,
};
pub use global::{ComponentAlgorithm, ComponentTheme, GlobalToken, ThemeConfig};
pub use provider::{current, resolve, scoped, AntTheme};
pub use token::{
    AliasToken, AliasTokenPatch, MapToken, MapTokenPatch, Palettes, PresetPalette, SeedColor,
    SeedToken, SeedTokenPatch, TokenPatch,
};
pub use types::{CubicBezier, Decoration, LineType, Padding, Seconds, Shadow, ShadowList};
