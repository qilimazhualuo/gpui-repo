//! Ant Design Icons for GPUI.
//!
//! 移植自 `@ant-design/icons` / `@ant-design/icons-svg` 4.6.0（MIT License），
//! 命名与用法对齐 antd：
//!
//! ```ignore
//! use antd_icons::{SearchOutlined, SmileTwoTone};
//! use gpui::prelude::*;
//!
//! // 直接作为组件渲染（默认 1em、继承文字颜色）
//! SearchOutlined
//! // 链式配置尺寸/颜色/旋转/loading 旋转动画
//! SearchOutlined::new().size(px(16.)).text_color(rgb(0x1677ff))
//! SmileTwoTone::new().spin(true)
//! ```
//!
//! 图标默认宽高为 1em、颜色继承当前文字颜色，与 antd 的 `width="1em" height="1em" fill="currentColor"` 一致。
//! `TwoTone` 图标的主/次色在 GPUI 单色 SVG 渲染下投影为同色系（次要区域 35% 透明度）。

mod generated;
mod icon;

pub use icon::{Icon, IconTheme};
pub use generated::*;
