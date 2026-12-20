//! 组件级 Token：对齐 antd 各组件的 Component Token（本期只有 Button）。
//!
//! 默认值派生逻辑复刻 antd `components/button/style/token.ts` 的 `prepareComponentToken`。

use serde::{Deserialize, Serialize};

use super::color::Rgba;
use super::global::GlobalToken;
use super::token::{token_struct, SeedToken};
use super::types::{Padding, Shadow, ShadowList};

token_struct! {
    /// Button 的 Component Token。
    pub struct ButtonToken => ButtonTokenPatch {
        pub content_font_size: f64 = 14.,
        pub content_font_size_sm: f64 = 14.,
        pub content_font_size_lg: f64 = 16.,
        pub content_line_height: f64 = 22. / 14.,
        pub content_line_height_sm: f64 = 22. / 14.,
        pub content_line_height_lg: f64 = 24. / 16.,
        pub font_weight: f64 = 400.,
        pub icon_gap: f64 = 8.,
        pub default_shadow: ShadowList = ShadowList::default(),
        pub primary_shadow: ShadowList = ShadowList::default(),
        pub danger_shadow: ShadowList = ShadowList::default(),
        pub primary_color: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        pub danger_color: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        pub default_color: Rgba = Rgba::from_bytes(0, 0, 0, 0xe0),
        pub default_bg: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        pub default_border_color: Rgba = Rgba::from_bytes(0xd9, 0xd9, 0xd9, 0xff),
        pub default_hover_bg: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        pub default_hover_color: Rgba = Rgba::from_bytes(0x40, 0x96, 0xff, 0xff),
        pub default_hover_border_color: Rgba = Rgba::from_bytes(0x40, 0x96, 0xff, 0xff),
        pub default_active_bg: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        pub default_active_color: Rgba = Rgba::from_bytes(0x09, 0x58, 0xd9, 0xff),
        pub default_active_border_color: Rgba = Rgba::from_bytes(0x09, 0x58, 0xd9, 0xff),
        pub border_color_disabled: Rgba = Rgba::from_bytes(0xd9, 0xd9, 0xd9, 0xff),
        pub default_bg_disabled: Rgba = Rgba::from_bytes(0, 0, 0, 0x0a),
        pub dashed_bg_disabled: Rgba = Rgba::from_bytes(0, 0, 0, 0x0a),
        pub default_ghost_color: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        pub ghost_bg: Rgba = Rgba::new(0., 0., 0., 0.),
        pub default_ghost_border_color: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        pub solid_text_color: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        pub text_text_color: Rgba = Rgba::from_bytes(0, 0, 0, 0xe0),
        pub text_text_hover_color: Rgba = Rgba::from_bytes(0, 0, 0, 0xe0),
        pub text_text_active_color: Rgba = Rgba::from_bytes(0, 0, 0, 0xe0),
        pub text_hover_bg: Rgba = Rgba::from_bytes(0, 0, 0, 0x0a),
        pub link_hover_bg: Rgba = Rgba::new(0., 0., 0., 0.),
        pub padding_inline: f64 = 15.,
        pub padding_inline_sm: f64 = 7.,
        pub padding_inline_lg: f64 = 15.,
        pub padding_block: f64 = 0.,
        pub padding_block_sm: f64 = 0.,
        pub padding_block_lg: f64 = 0.,
    }
}

token_struct! {
    /// FloatButton 的 Component Token（≈ antd `FloatButtonToken`）。
    pub struct FloatButtonToken => FloatButtonTokenPatch {
        pub float_button_size: f64 = 40.,
        pub float_button_icon_size: f64 = 18.,
        pub float_button_inset_block_end: f64 = 48.,
        pub float_button_inset_inline_end: f64 = 24.,
    }
}

impl FloatButtonToken {
    /// antd `components/float-button/style` 的派生。
    pub fn derive(global: &GlobalToken) -> Self {
        let map = &global.map;
        let alias = &global.alias;
        let mut token = Self::default();
        token.float_button_size = map.control_height_lg;
        token.float_button_icon_size = alias.font_size_icon * 1.5;
        token.float_button_inset_block_end = alias.margin_xxl;
        token.float_button_inset_inline_end = alias.margin_lg;
        token
    }
}


token_struct! {
    /// Typography 的 Component Token（对齐 antd `componentToken`）。
    pub struct TypographyToken => TypographyTokenPatch {
        /// 标题上间距（单位：em，相对标题字号）。
        pub title_margin_top: f64 = 1.2,
        /// 标题下间距（单位：em，相对标题字号）。
        pub title_margin_bottom: f64 = 0.5,
    }
}

impl TypographyToken {
    /// antd `prepareComponentToken` 默认值。
    pub fn derive(_global: &GlobalToken) -> Self {
        Self::default()
    }
}

token_struct! {
    /// Divider 的 Component Token（对齐 antd `components/divider/style`）。
    pub struct DividerToken => DividerTokenPatch {
        /// 文本横向内间距（单位：em）。
        pub text_padding_inline: f64 = 1.,
        /// 标题与短边之间的距离比例（0～1）。
        pub orientation_margin: f64 = 0.05,
        /// 垂直分割线的横向外间距（单位：px）。
        pub vertical_margin_inline: f64 = 8.,
    }
}

token_struct! {
    /// Layout 的 Component Token（对齐 antd `components/layout/style`）。
    pub struct LayoutToken => LayoutTokenPatch {
        /// 主体背景色。
        pub body_bg: Rgba = Rgba::from_bytes(0xf5, 0xf5, 0xf5, 0xff),
        /// Header 背景色。
        pub header_bg: Rgba = Rgba::from_bytes(0x00, 0x15, 0x29, 0xff),
        /// Header 高度（px）。
        pub header_height: f64 = 64.,
        /// Header 内边距（CSS padding 简写，如 `"0 50px"`）。
        pub header_padding: Padding = Padding::xy(0., 50.),
        /// Header 文字颜色。
        pub header_color: Rgba = Rgba::from_bytes(0, 0, 0, 0xe0),
        /// Footer 背景色。
        pub footer_bg: Rgba = Rgba::from_bytes(0xf5, 0xf5, 0xf5, 0xff),
        /// Footer 内边距（CSS padding 简写，如 `"24px 50px"`）。
        pub footer_padding: Padding = Padding::xy(24., 50.),
        /// 深色 Sider 背景色。
        pub sider_bg: Rgba = Rgba::from_bytes(0x00, 0x15, 0x29, 0xff),
        /// 深色 Sider 触发器背景色。
        pub trigger_bg: Rgba = Rgba::from_bytes(0x00, 0x21, 0x40, 0xff),
        /// Sider 触发器文字 / 图标颜色。
        pub trigger_color: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        /// Sider 触发器高度（px）。
        pub trigger_height: f64 = 48.,
        /// 收起宽度为 0 时的触发器宽度（px）。
        pub zero_trigger_width: f64 = 40.,
        /// 收起宽度为 0 时的触发器高度（px）。
        pub zero_trigger_height: f64 = 40.,
        /// 亮色 Sider 背景色。
        pub light_sider_bg: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        /// 亮色 Sider 触发器背景色。
        pub light_trigger_bg: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        /// 亮色 Sider 触发器文字 / 图标颜色。
        pub light_trigger_color: Rgba = Rgba::from_bytes(0, 0, 0, 0xe0),
    }
}

impl LayoutToken {
    /// antd `prepareComponentToken` 默认值派生。
    pub fn derive(global: &GlobalToken) -> Self {
        let map = &global.map;
        let alias = &global.alias;
        let padding_inline = map.control_height_lg * 1.25;
        Self {
            body_bg: map.color_bg_layout,
            header_bg: Rgba::from_bytes(0x00, 0x15, 0x29, 0xff),
            header_height: map.control_height * 2.,
            header_padding: Padding::xy(0., padding_inline),
            header_color: map.color_text,
            footer_bg: map.color_bg_layout,
            footer_padding: Padding::xy(map.control_height_sm, padding_inline),
            sider_bg: Rgba::from_bytes(0x00, 0x15, 0x29, 0xff),
            trigger_bg: Rgba::from_bytes(0x00, 0x21, 0x40, 0xff),
            trigger_color: alias.color_text_light_solid,
            trigger_height: map.control_height_lg + alias.margin_xxs * 2.,
            zero_trigger_width: map.control_height_lg,
            zero_trigger_height: map.control_height_lg,
            light_sider_bg: map.color_bg_container,
            light_trigger_bg: map.color_bg_container,
            light_trigger_color: map.color_text,
        }
    }
}

impl DividerToken {
    /// antd `prepareComponentToken` 默认值派生。
    pub fn derive(global: &GlobalToken) -> Self {
        let mut token = Self::default();
        token.vertical_margin_inline = global.alias.margin_xs;
        token
    }
}

impl ButtonToken {
    /// antd `prepareComponentToken`：由全局 token 派生 Button 默认 token。
    pub fn derive(global: &GlobalToken) -> Self {
        let map = &global.map;
        let alias = &global.alias;
        let seed: &SeedToken = &global.seed;

        let content_font_size = map.font_size;
        let content_font_size_sm = map.font_size;
        let content_font_size_lg = map.font_size_lg;
        let line_height = (content_font_size + 8.) / content_font_size;
        let line_height_sm = (content_font_size_sm + 8.) / content_font_size_sm;
        let line_height_lg = (content_font_size_lg + 8.) / content_font_size_lg;

        // isBright(colorBgSolid) ? '#000' : '#fff'
        let solid = map.color_bg_solid;
        let bright = (solid.r * 0.299 + solid.g * 0.587 + solid.b * 0.114) > 0.5;
        let solid_text_color = if bright {
            Rgba::parse("#000").unwrap()
        } else {
            Rgba::parse("#fff").unwrap()
        };

        let shadow_of = |color: Rgba| {
            ShadowList(vec![Shadow {
                x: 0.,
                y: alias.control_outline_width,
                blur: 0.,
                spread: 0.,
                color,
                inset: false,
            }])
        };

        let mut token = Self::default();
        token.content_font_size = content_font_size;
        token.content_font_size_sm = content_font_size_sm;
        token.content_font_size_lg = content_font_size_lg;
        token.content_line_height = line_height;
        token.content_line_height_sm = line_height_sm;
        token.content_line_height_lg = line_height_lg;
        token.font_weight = 400.;
        token.icon_gap = alias.margin_xs;
        token.default_shadow = shadow_of(alias.control_tmp_outline);
        token.primary_shadow = shadow_of(alias.control_outline);
        token.danger_shadow = shadow_of(alias.color_error_outline);
        token.primary_color = alias.color_text_light_solid;
        token.danger_color = alias.color_text_light_solid;
        token.border_color_disabled = map.color_border_disabled;
        token.default_ghost_color = map.color_bg_container;
        token.ghost_bg = Rgba::new(0., 0., 0., 0.);
        token.default_ghost_border_color = map.color_bg_container;
        token.padding_inline = alias.padding_content_horizontal - seed.line_width;
        token.padding_inline_lg = alias.padding_content_horizontal - seed.line_width;
        token.padding_inline_sm = 8. - seed.line_width;
        token.link_hover_bg = Rgba::new(0., 0., 0., 0.);
        token.text_text_color = map.color_text;
        token.text_text_hover_color = map.color_text;
        token.text_text_active_color = map.color_text;
        token.text_hover_bg = map.color_fill_tertiary;
        token.default_color = map.color_text;
        token.default_bg = map.color_bg_container;
        token.default_border_color = map.color_border;
        token.default_hover_bg = map.color_bg_container;
        token.default_hover_color = map.color_primary_hover;
        token.default_hover_border_color = map.color_primary_hover;
        token.default_active_bg = map.color_bg_container;
        token.default_active_color = map.color_primary_active;
        token.default_active_border_color = map.color_primary_active;
        token.solid_text_color = solid_text_color;
        token.padding_block = ((map.control_height - content_font_size * line_height) / 2.
            - seed.line_width)
            .max(0.);
        token.padding_block_sm = ((map.control_height_sm - content_font_size_sm * line_height_sm)
            / 2.
            - seed.line_width)
            .max(0.);
        token.padding_block_lg = ((map.control_height_lg - content_font_size_lg * line_height_lg)
            / 2.
            - seed.line_width)
            .max(0.);
        token.default_bg_disabled = alias.color_bg_container_disabled;
        token.dashed_bg_disabled = alias.color_bg_container_disabled;
        token
    }
}
