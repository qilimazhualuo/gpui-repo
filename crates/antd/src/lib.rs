//! antd 风格的 UI 组件库，基于 gpui-kit / gpui-rsx 实现。

pub mod components;
pub mod theme;

pub use antd_icons as icons;
pub use components::*;
pub use theme::{GlobalToken, ThemeConfig};
