//! Token 数据结构：Seed / Map / Alias 三层（对齐 antd `SeedToken`/`MapToken`/`AliasToken`）。
//!
//! 字段全量收录，Rust snake_case，serde camelCase 与 antd JSON 同名互通。
//! Map/Alias 的派生逻辑在 [`super::derive`]，Default 也在那里实现。

use serde::{Deserialize, Serialize};

use super::color::Rgba;
use super::types::{CubicBezier, Decoration, LineType, Seconds, ShadowList};

/// antd 中允许为空的种子色（`colorLink`/`colorTextBase`/`colorBgBase`）：
/// 空表示由主题算法取默认值（亮色 `#fff`/`#000`，暗色 `#000`/`#fff`）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SeedColor {
    #[default]
    Auto,
    Value(Rgba),
}

impl SeedColor {
    pub fn resolve(self, auto: Rgba) -> Rgba {
        match self {
            SeedColor::Auto => auto,
            SeedColor::Value(v) => v,
        }
    }
}

impl Serialize for SeedColor {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            SeedColor::Auto => serializer.serialize_str(""),
            SeedColor::Value(v) => serializer.serialize_str(&v.to_css()),
        }
    }
}

impl<'de> Deserialize<'de> for SeedColor {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        if s.trim().is_empty() {
            Ok(SeedColor::Auto)
        } else {
            Rgba::parse(&s).map(SeedColor::Value).map_err(serde::de::Error::custom)
        }
    }
}

/// 预设色板（`blue1..10` 等）+ 预设色 hover/active（`blueHover` 等）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PresetPalette {
    /// 10 阶色板，下标 0..9 对应 `blue1..blue10`。
    pub colors: [Rgba; 10],
    pub hover: Rgba,
    pub active: Rgba,
}

macro_rules! palettes {
    ($($name:ident),* $(,)?) => {
        /// 13 组预设色板。
        #[derive(Debug, Clone, PartialEq, Default)]
        pub struct Palettes {
            $(pub $name: PresetPalette,)*
        }
        impl Palettes {
            #[allow(unused_mut)]
            pub fn set(&mut self, name: &str, palette: PresetPalette) {
                match name {
                    $(stringify!($name) => self.$name = palette,)*
                    _ => {}
                }
            }
        }
    };
}

palettes!(blue, purple, cyan, green, magenta, pink, red, orange, yellow, volcano, geekblue, gold, lime);

/// 生成 `Struct` + `StructPatch`（Option 字段覆盖）+ `apply`。
macro_rules! token_struct {
    (
        $(#[$meta:meta])*
        pub struct $name:ident => $patch:ident {
            $(
                $(#[$fmeta:meta])*
                pub $field:ident: $ty:ty = $default:expr
            ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase", default)]
        pub struct $name {
            $(
                $(#[$fmeta])*
                pub $field: $ty
            ),*
        }
        #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $patch {
            $(
                $(#[$fmeta])*
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $field: Option<$ty>
            ),*
        }
        impl Default for $name {
            fn default() -> Self {
                Self {
                    $($field: $default),*
                }
            }
        }
        impl $patch {
            pub fn apply(&self, target: &mut $name) {
                $(
                    if let Some(v) = &self.$field {
                        target.$field = v.clone();
                    }
                )*
            }
            pub fn is_empty(&self) -> bool {
                true $(&& self.$field.is_none())*
            }
        }
    };
}
pub(crate) use token_struct;

// ======================================================================
// ==                          Seed Token                              ==
// ======================================================================

token_struct! {
    /// 种子：所有设计意图的起源（≈ antd `SeedToken`）。
    pub struct SeedToken => SeedTokenPatch {
        // 预设色
        pub blue: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff),
        pub purple: Rgba = Rgba::from_bytes(0x72, 0x2e, 0xd1, 0xff),
        pub cyan: Rgba = Rgba::from_bytes(0x13, 0xc2, 0xc2, 0xff),
        pub green: Rgba = Rgba::from_bytes(0x52, 0xc4, 0x1a, 0xff),
        pub magenta: Rgba = Rgba::from_bytes(0xeb, 0x2f, 0x96, 0xff),
        pub pink: Rgba = Rgba::from_bytes(0xeb, 0x2f, 0x96, 0xff),
        pub red: Rgba = Rgba::from_bytes(0xf5, 0x22, 0x2d, 0xff),
        pub orange: Rgba = Rgba::from_bytes(0xfa, 0x8c, 0x16, 0xff),
        pub yellow: Rgba = Rgba::from_bytes(0xfa, 0xdb, 0x14, 0xff),
        pub volcano: Rgba = Rgba::from_bytes(0xfa, 0x54, 0x1c, 0xff),
        pub geekblue: Rgba = Rgba::from_bytes(0x2f, 0x54, 0xeb, 0xff),
        pub gold: Rgba = Rgba::from_bytes(0xfa, 0xad, 0x14, 0xff),
        pub lime: Rgba = Rgba::from_bytes(0xa0, 0xd9, 0x11, 0xff),
        // 颜色
        pub color_primary: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff),
        pub color_success: Rgba = Rgba::from_bytes(0x52, 0xc4, 0x1a, 0xff),
        pub color_warning: Rgba = Rgba::from_bytes(0xfa, 0xad, 0x14, 0xff),
        pub color_error: Rgba = Rgba::from_bytes(0xff, 0x4d, 0x4f, 0xff),
        pub color_info: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff),
        pub color_link: SeedColor = SeedColor::Auto,
        pub color_text_base: SeedColor = SeedColor::Auto,
        pub color_bg_base: SeedColor = SeedColor::Auto,
        // 字体
        pub font_family: String = "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, 'Noto Sans', sans-serif, 'Apple Color Emoji', 'Segoe UI Emoji', 'Segoe UI Symbol', 'Noto Color Emoji'".to_string(),
        pub font_family_code: String = "'SFMono-Regular', Consolas, 'Liberation Mono', Menlo, Courier, monospace".to_string(),
        pub font_size: f64 = 14.,
        // 线
        pub line_width: f64 = 1.,
        pub line_type: LineType = LineType::Solid,
        // 动效
        pub motion: bool = true,
        pub motion_unit: f64 = 0.1,
        pub motion_base: f64 = 0.,
        pub motion_ease_out_circ: CubicBezier = CubicBezier::new(0.08, 0.82, 0.17, 1.),
        pub motion_ease_in_out_circ: CubicBezier = CubicBezier::new(0.78, 0.14, 0.15, 0.86),
        pub motion_ease_out: CubicBezier = CubicBezier::new(0.215, 0.61, 0.355, 1.),
        pub motion_ease_in_out: CubicBezier = CubicBezier::new(0.645, 0.045, 0.355, 1.),
        pub motion_ease_out_back: CubicBezier = CubicBezier::new(0.12, 0.4, 0.29, 1.46),
        pub motion_ease_in_back: CubicBezier = CubicBezier::new(0.71, -0.46, 0.88, 0.6),
        pub motion_ease_in_quint: CubicBezier = CubicBezier::new(0.755, 0.05, 0.855, 0.06),
        pub motion_ease_out_quint: CubicBezier = CubicBezier::new(0.23, 1., 0.32, 1.),
        // 圆角
        pub border_radius: f64 = 6.,
        // 尺寸
        pub size_unit: f64 = 4.,
        pub size_step: f64 = 4.,
        pub size_popup_arrow: f64 = 16.,
        // 控件
        pub control_height: f64 = 32.,
        // 层级
        pub z_index_base: u32 = 0,
        pub z_index_popup_base: u32 = 1000,
        // 其他
        pub opacity_image: f64 = 1.,
        pub wireframe: bool = false,
        pub focus_outline: bool = true,
    }
}

// ======================================================================
// ==                           Map Token                               ==
// ======================================================================

token_struct! {
    /// 梯度：由 Seed 经算法派生（≈ antd `MapToken`）。
    ///
    /// 注意：`control_height` / `font_size` 是**有效值**（compact 算法会重算），
    /// 组件消费请读这里而不是 seed。
    pub struct MapToken => MapTokenPatch {
        // —— 有效种子值（算法可重算）——
        pub control_height: f64 = 32.,
        pub font_size: f64 = 14.,
        // —— 中性色（genNeutralColorPalettes）——
        pub color_bg_base: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        pub color_text_base: Rgba = Rgba::from_bytes(0, 0, 0, 0xff),
        pub color_shadow: Rgba = Rgba::from_bytes(0, 0, 0, 0xff),
        pub color_text: Rgba = Rgba::from_bytes(0, 0, 0, 0xe0),
        pub color_text_secondary: Rgba = Rgba::from_bytes(0, 0, 0, 0xa6),
        pub color_text_tertiary: Rgba = Rgba::from_bytes(0, 0, 0, 0x73),
        pub color_text_quaternary: Rgba = Rgba::from_bytes(0, 0, 0, 0x40),
        pub color_fill: Rgba = Rgba::from_bytes(0, 0, 0, 0x26),
        pub color_fill_secondary: Rgba = Rgba::from_bytes(0, 0, 0, 0x0f),
        pub color_fill_tertiary: Rgba = Rgba::from_bytes(0, 0, 0, 0x0a),
        pub color_fill_quaternary: Rgba = Rgba::from_bytes(0, 0, 0, 0x05),
        pub color_bg_solid: Rgba = Rgba::from_bytes(0, 0, 0, 0xff),
        pub color_bg_solid_hover: Rgba = Rgba::from_bytes(0, 0, 0, 0xbf),
        pub color_bg_solid_active: Rgba = Rgba::from_bytes(0, 0, 0, 0xf2),
        pub color_bg_layout: Rgba = Rgba::from_bytes(0xf5, 0xf5, 0xf5, 0xff),
        pub color_bg_container: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        pub color_bg_elevated: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        pub color_bg_spotlight: Rgba = Rgba::from_bytes(0, 0, 0, 0xd9),
        pub color_bg_blur: Rgba = Rgba::new(0., 0., 0., 0.),
        pub color_border: Rgba = Rgba::from_bytes(0xd9, 0xd9, 0xd9, 0xff),
        pub color_border_disabled: Rgba = Rgba::from_bytes(0xd9, 0xd9, 0xd9, 0xff),
        pub color_border_secondary: Rgba = Rgba::from_bytes(0xf0, 0xf0, 0xf0, 0xff),
        pub color_bg_mask: Rgba = Rgba::from_bytes(0, 0, 0, 0x73),
        pub color_white: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        // —— 状态色梯度（genColorMapToken）——
        pub color_primary: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff),
        pub color_primary_bg: Rgba = Rgba::from_bytes(0xe6, 0xf4, 0xff, 0xff),
        pub color_primary_bg_hover: Rgba = Rgba::from_bytes(0xba, 0xe0, 0xff, 0xff),
        pub color_primary_border: Rgba = Rgba::from_bytes(0x91, 0xca, 0xff, 0xff),
        pub color_primary_border_hover: Rgba = Rgba::from_bytes(0x69, 0xb1, 0xff, 0xff),
        pub color_primary_hover: Rgba = Rgba::from_bytes(0x40, 0x96, 0xff, 0xff),
        pub color_primary_active: Rgba = Rgba::from_bytes(0x09, 0x58, 0xd9, 0xff),
        pub color_primary_text_hover: Rgba = Rgba::from_bytes(0x40, 0x96, 0xff, 0xff),
        pub color_primary_text: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff),
        pub color_primary_text_active: Rgba = Rgba::from_bytes(0x09, 0x58, 0xd9, 0xff),
        pub color_success: Rgba = Rgba::from_bytes(0x52, 0xc4, 0x1a, 0xff),
        pub color_success_bg: Rgba = Rgba::from_bytes(0xf6, 0xff, 0xed, 0xff),
        pub color_success_bg_hover: Rgba = Rgba::from_bytes(0xd9, 0xf7, 0xbe, 0xff),
        pub color_success_border: Rgba = Rgba::from_bytes(0xb7, 0xeb, 0x8f, 0xff),
        pub color_success_border_hover: Rgba = Rgba::from_bytes(0x95, 0xde, 0x64, 0xff),
        pub color_success_hover: Rgba = Rgba::from_bytes(0x95, 0xde, 0x64, 0xff),
        pub color_success_active: Rgba = Rgba::from_bytes(0x38, 0x9e, 0x0d, 0xff),
        pub color_success_text_hover: Rgba = Rgba::from_bytes(0x73, 0xd1, 0x3d, 0xff),
        pub color_success_text: Rgba = Rgba::from_bytes(0x52, 0xc4, 0x1a, 0xff),
        pub color_success_text_active: Rgba = Rgba::from_bytes(0x38, 0x9e, 0x0d, 0xff),
        pub color_warning: Rgba = Rgba::from_bytes(0xfa, 0xad, 0x14, 0xff),
        pub color_warning_bg: Rgba = Rgba::from_bytes(0xff, 0xfb, 0xe6, 0xff),
        pub color_warning_bg_hover: Rgba = Rgba::from_bytes(0xff, 0xf1, 0xb8, 0xff),
        pub color_warning_border: Rgba = Rgba::from_bytes(0xff, 0xe5, 0x8f, 0xff),
        pub color_warning_border_hover: Rgba = Rgba::from_bytes(0xff, 0xd6, 0x66, 0xff),
        pub color_warning_hover: Rgba = Rgba::from_bytes(0xff, 0xd6, 0x66, 0xff),
        pub color_warning_active: Rgba = Rgba::from_bytes(0xd4, 0x88, 0x06, 0xff),
        pub color_warning_text_hover: Rgba = Rgba::from_bytes(0xff, 0xc5, 0x3d, 0xff),
        pub color_warning_text: Rgba = Rgba::from_bytes(0xfa, 0xad, 0x14, 0xff),
        pub color_warning_text_active: Rgba = Rgba::from_bytes(0xd4, 0x88, 0x06, 0xff),
        pub color_error: Rgba = Rgba::from_bytes(0xff, 0x4d, 0x4f, 0xff),
        pub color_error_bg: Rgba = Rgba::from_bytes(0xff, 0xf2, 0xf0, 0xff),
        pub color_error_bg_hover: Rgba = Rgba::from_bytes(0xff, 0xf1, 0xf0, 0xff),
        pub color_error_bg_filled_hover: Rgba = Rgba::from_bytes(0xff, 0xdf, 0xdc, 0xff),
        pub color_error_bg_active: Rgba = Rgba::from_bytes(0xff, 0xcc, 0xc7, 0xff),
        pub color_error_border: Rgba = Rgba::from_bytes(0xff, 0xcc, 0xc7, 0xff),
        pub color_error_border_hover: Rgba = Rgba::from_bytes(0xff, 0xa3, 0x9e, 0xff),
        pub color_error_hover: Rgba = Rgba::from_bytes(0xff, 0x78, 0x75, 0xff),
        pub color_error_active: Rgba = Rgba::from_bytes(0xd9, 0x36, 0x3e, 0xff),
        pub color_error_text_hover: Rgba = Rgba::from_bytes(0xff, 0x78, 0x75, 0xff),
        pub color_error_text: Rgba = Rgba::from_bytes(0xff, 0x4d, 0x4f, 0xff),
        pub color_error_text_active: Rgba = Rgba::from_bytes(0xd9, 0x36, 0x3e, 0xff),
        pub color_info: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff),
        pub color_info_bg: Rgba = Rgba::from_bytes(0xe6, 0xf4, 0xff, 0xff),
        pub color_info_bg_hover: Rgba = Rgba::from_bytes(0xba, 0xe0, 0xff, 0xff),
        pub color_info_border: Rgba = Rgba::from_bytes(0x91, 0xca, 0xff, 0xff),
        pub color_info_border_hover: Rgba = Rgba::from_bytes(0x69, 0xb1, 0xff, 0xff),
        pub color_info_hover: Rgba = Rgba::from_bytes(0x69, 0xb1, 0xff, 0xff),
        pub color_info_active: Rgba = Rgba::from_bytes(0x09, 0x58, 0xd9, 0xff),
        pub color_info_text_hover: Rgba = Rgba::from_bytes(0x40, 0x96, 0xff, 0xff),
        pub color_info_text: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff),
        pub color_info_text_active: Rgba = Rgba::from_bytes(0x09, 0x58, 0xd9, 0xff),
        pub color_link: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff),
        pub color_link_hover: Rgba = Rgba::from_bytes(0x69, 0xb1, 0xff, 0xff),
        pub color_link_active: Rgba = Rgba::from_bytes(0x09, 0x58, 0xd9, 0xff),
        // —— 预设色板（blue1..10 / blueHover / blueActive ...）——
        #[serde(skip)]
        pub palettes: Palettes = Palettes::default(),
        // —— 字体梯度（genFontMapToken）——
        pub font_size_sm: f64 = 12.,
        pub font_size_lg: f64 = 16.,
        pub font_size_xl: f64 = 20.,
        pub font_size_heading1: f64 = 38.,
        pub font_size_heading2: f64 = 30.,
        pub font_size_heading3: f64 = 24.,
        pub font_size_heading4: f64 = 20.,
        pub font_size_heading5: f64 = 16.,
        pub line_height: f64 = 22. / 14.,
        pub line_height_sm: f64 = 20. / 12.,
        pub line_height_lg: f64 = 24. / 16.,
        pub line_height_heading1: f64 = 46. / 38.,
        pub line_height_heading2: f64 = 38. / 30.,
        pub line_height_heading3: f64 = 32. / 24.,
        pub line_height_heading4: f64 = 28. / 20.,
        pub line_height_heading5: f64 = 24. / 16.,
        pub font_height: f64 = 22.,
        pub font_height_sm: f64 = 20.,
        pub font_height_lg: f64 = 24.,
        // —— 尺寸梯度（genSizeMapToken）——
        pub size_xxs: f64 = 4.,
        pub size_xs: f64 = 8.,
        pub size_sm: f64 = 12.,
        pub size: f64 = 16.,
        pub size_ms: f64 = 16.,
        pub size_md: f64 = 20.,
        pub size_lg: f64 = 24.,
        pub size_xl: f64 = 32.,
        pub size_xxl: f64 = 48.,
        // —— 控件高度（genControlHeight）——
        pub control_height_xs: f64 = 16.,
        pub control_height_sm: f64 = 24.,
        pub control_height_lg: f64 = 40.,
        // —— 动效/线（genCommonMapToken）——
        pub motion_duration_fast: Seconds = Seconds(0.1),
        pub motion_duration_mid: Seconds = Seconds(0.2),
        pub motion_duration_slow: Seconds = Seconds(0.3),
        pub line_width_bold: f64 = 2.,
        // —— 圆角梯度（genRadius）——
        pub border_radius_xs: f64 = 2.,
        pub border_radius_sm: f64 = 4.,
        pub border_radius_lg: f64 = 8.,
        pub border_radius_outer: f64 = 4.,
    }
}

// ======================================================================
// ==                          Alias Token                              ==
// ======================================================================

token_struct! {
    /// 别名：Map 的语义重命名/特殊处理（≈ antd `AliasToken`）。
    pub struct AliasToken => AliasTokenPatch {
        // —— 背景 ——
        pub color_fill_content: Rgba = Rgba::from_bytes(0, 0, 0, 0x0f),
        pub color_fill_content_hover: Rgba = Rgba::from_bytes(0, 0, 0, 0x26),
        pub color_fill_alter: Rgba = Rgba::from_bytes(0, 0, 0, 0x05),
        pub color_bg_container_disabled: Rgba = Rgba::from_bytes(0, 0, 0, 0x0a),
        pub color_bg_text_hover: Rgba = Rgba::from_bytes(0, 0, 0, 0x0f),
        pub color_bg_text_active: Rgba = Rgba::from_bytes(0, 0, 0, 0x26),
        // —— 边框 ——
        pub color_border_bg: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        pub color_split: Rgba = Rgba::new(0.02, 0.02, 0.02, 0.06),
        // —— 文本 ——
        pub color_text_placeholder: Rgba = Rgba::from_bytes(0, 0, 0, 0x40),
        pub color_text_disabled: Rgba = Rgba::from_bytes(0, 0, 0, 0x40),
        pub color_text_heading: Rgba = Rgba::from_bytes(0, 0, 0, 0xe0),
        pub color_text_label: Rgba = Rgba::from_bytes(0, 0, 0, 0xa6),
        pub color_text_description: Rgba = Rgba::from_bytes(0, 0, 0, 0x73),
        pub color_text_light_solid: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        pub color_highlight: Rgba = Rgba::from_bytes(0xff, 0x4d, 0x4f, 0xff),
        pub color_icon: Rgba = Rgba::from_bytes(0, 0, 0, 0x73),
        pub color_icon_hover: Rgba = Rgba::from_bytes(0, 0, 0, 0xe0),
        // —— 轮廓 ——
        pub control_outline: Rgba = Rgba::new(0.02, 0.57, 1., 0.1),
        pub color_warning_outline: Rgba = Rgba::new(1., 0.84, 0.02, 0.1),
        pub color_error_outline: Rgba = Rgba::new(1., 0.15, 0.02, 0.06),
        pub color_error_affix: Rgba = Rgba::from_bytes(0xff, 0x4d, 0x4f, 0xff),
        pub color_warning_affix: Rgba = Rgba::from_bytes(0xfa, 0xad, 0x14, 0xff),
        // —— 字体 ——
        pub font_size_icon: f64 = 12.,
        pub font_weight_strong: f64 = 600.,
        // —— 控件 ——
        pub control_outline_width: f64 = 2.,
        pub control_interactive_size: f64 = 16.,
        pub control_item_bg_hover: Rgba = Rgba::from_bytes(0, 0, 0, 0x0a),
        pub control_item_bg_active: Rgba = Rgba::from_bytes(0xe6, 0xf4, 0xff, 0xff),
        pub control_item_bg_active_hover: Rgba = Rgba::from_bytes(0xba, 0xe0, 0xff, 0xff),
        pub control_item_bg_active_disabled: Rgba = Rgba::from_bytes(0, 0, 0, 0x26),
        pub control_tmp_outline: Rgba = Rgba::from_bytes(0, 0, 0, 0x05),
        // —— 线 ——
        pub line_width_focus: f64 = 3.,
        // —— 间距 ——
        pub padding_xxs: f64 = 4.,
        pub padding_xs: f64 = 8.,
        pub padding_sm: f64 = 12.,
        pub padding: f64 = 16.,
        pub padding_md: f64 = 20.,
        pub padding_lg: f64 = 24.,
        pub padding_xl: f64 = 32.,
        pub padding_content_horizontal_lg: f64 = 24.,
        pub padding_content_horizontal: f64 = 16.,
        pub padding_content_horizontal_sm: f64 = 16.,
        pub padding_content_vertical_lg: f64 = 16.,
        pub padding_content_vertical: f64 = 12.,
        pub padding_content_vertical_sm: f64 = 8.,
        pub margin_xxs: f64 = 4.,
        pub margin_xs: f64 = 8.,
        pub margin_sm: f64 = 12.,
        pub margin: f64 = 16.,
        pub margin_md: f64 = 20.,
        pub margin_lg: f64 = 24.,
        pub margin_xl: f64 = 32.,
        pub margin_xxl: f64 = 48.,
        // —— 其他 ——
        pub opacity_loading: f64 = 0.65,
        pub control_padding_horizontal: f64 = 12.,
        pub control_padding_horizontal_sm: f64 = 8.,
        pub link_decoration: Decoration = Decoration::None,
        pub link_hover_decoration: Decoration = Decoration::None,
        pub link_focus_decoration: Decoration = Decoration::None,
        // —— 阴影 ——
        pub box_shadow: ShadowList = ShadowList::default(),
        pub box_shadow_secondary: ShadowList = ShadowList::default(),
        pub box_shadow_tertiary: ShadowList = ShadowList::default(),
        pub box_shadow_popover_arrow: ShadowList = ShadowList::default(),
        pub box_shadow_card: ShadowList = ShadowList::default(),
        pub box_shadow_drawer_right: ShadowList = ShadowList::default(),
        pub box_shadow_drawer_left: ShadowList = ShadowList::default(),
        pub box_shadow_drawer_up: ShadowList = ShadowList::default(),
        pub box_shadow_drawer_down: ShadowList = ShadowList::default(),
        pub box_shadow_tabs_overflow_left: ShadowList = ShadowList::default(),
        pub box_shadow_tabs_overflow_right: ShadowList = ShadowList::default(),
        pub box_shadow_tabs_overflow_top: ShadowList = ShadowList::default(),
        pub box_shadow_tabs_overflow_bottom: ShadowList = ShadowList::default(),
        pub drop_shadow_popover: String = String::new(),
        // —— 断点 ——
        pub screen_xs: f64 = 480.,
        pub screen_xs_min: f64 = 480.,
        pub screen_xs_max: f64 = 575.,
        pub screen_sm: f64 = 576.,
        pub screen_sm_min: f64 = 576.,
        pub screen_sm_max: f64 = 767.,
        pub screen_md: f64 = 768.,
        pub screen_md_min: f64 = 768.,
        pub screen_md_max: f64 = 991.,
        pub screen_lg: f64 = 992.,
        pub screen_lg_min: f64 = 992.,
        pub screen_lg_max: f64 = 1199.,
        pub screen_xl: f64 = 1200.,
        pub screen_xl_min: f64 = 1200.,
        pub screen_xl_max: f64 = 1599.,
        pub screen_xxl: f64 = 1600.,
        pub screen_xxl_min: f64 = 1600.,
        pub screen_xxl_max: f64 = 1919.,
        pub screen_xxxl: f64 = 1920.,
        pub screen_xxxl_min: f64 = 1920.,
    }
}

/// 平铺的 token 覆盖（对应 antd `theme.token`，三层合并为一个 JSON 对象）。
///
/// 注：seed 与 map 同名的 key（`colorPrimary`/`fontSize`/`controlHeight` 等）
/// 在 antd 中只作为算法输入，不覆盖输出（`formatToken` 会从 override 删除 seed key），
/// 合并时见 [`MapTokenPatch::apply_derived`]。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenPatch {
    #[serde(flatten, default)]
    pub seed: SeedTokenPatch,
    #[serde(flatten, default)]
    pub map: MapTokenPatch,
    #[serde(flatten, default)]
    pub alias: AliasTokenPatch,
}

impl TokenPatch {
    pub fn is_empty(&self) -> bool {
        self.seed.is_empty() && self.map.is_empty() && self.alias.is_empty()
    }
}

impl MapTokenPatch {
    /// 应用 map 覆盖，但跳过 seed 同名 key（antd `formatToken` 语义）。
    pub fn apply_derived(&self, target: &mut MapToken) {
        let mut patch = self.clone();
        patch.color_primary = None;
        patch.color_success = None;
        patch.color_warning = None;
        patch.color_error = None;
        patch.color_info = None;
        patch.color_link = None;
        patch.color_bg_base = None;
        patch.color_text_base = None;
        patch.font_size = None;
        patch.control_height = None;
        patch.apply(target);
    }
}
