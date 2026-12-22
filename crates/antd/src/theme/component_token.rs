//! 组件级 Token：对齐 antd 各组件的 Component Token（本期只有 Button）。
//!
//! 默认值派生逻辑复刻 antd `components/button/style/token.ts` 的 `prepareComponentToken`。

use serde::{Deserialize, Serialize};

use super::color::Rgba;
use super::global::GlobalToken;
use super::token::{token_struct, SeedToken};
use super::types::{Padding, Seconds, Shadow, ShadowList};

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

token_struct! {
    /// Anchor 的 Component Token（对齐 antd `components/anchor/style`）。
    pub struct AnchorToken => AnchorTokenPatch {
        /// 链接纵向内间距（px）。
        pub link_padding_block: f64 = 4.,
        /// 链接横向内间距 / 缩进（px）。
        pub link_padding_inline_start: f64 = 16.,
    }
}

impl AnchorToken {
    /// antd `prepareComponentToken` 默认值派生。
    pub fn derive(global: &GlobalToken) -> Self {
        Self {
            link_padding_block: global.alias.padding_xxs,
            link_padding_inline_start: global.alias.padding,
        }
    }
}

token_struct! {
    /// Breadcrumb 的 Component Token（对齐 antd `components/breadcrumb/style`）。
    pub struct BreadcrumbToken => BreadcrumbTokenPatch {
        /// 面包屑项文字颜色。
        pub item_color: Rgba = Rgba::from_bytes(0, 0, 0, 0x73),
        /// 图标大小（px）。
        pub icon_font_size: f64 = 14.,
        /// 链接文字颜色。
        pub link_color: Rgba = Rgba::from_bytes(0, 0, 0, 0x73),
        /// 链接悬浮文字颜色。
        pub link_hover_color: Rgba = Rgba::from_bytes(0, 0, 0, 0xe0),
        /// 最后一项文字颜色。
        pub last_item_color: Rgba = Rgba::from_bytes(0, 0, 0, 0xe0),
        /// 分隔符外间距（px）。
        pub separator_margin: f64 = 8.,
        /// 分隔符颜色。
        pub separator_color: Rgba = Rgba::from_bytes(0, 0, 0, 0x73),
    }
}

impl BreadcrumbToken {
    /// antd `prepareComponentToken` 默认值派生。
    pub fn derive(global: &GlobalToken) -> Self {
        Self {
            item_color: global.alias.color_text_description,
            icon_font_size: global.map.font_size,
            link_color: global.alias.color_text_description,
            link_hover_color: global.map.color_text,
            last_item_color: global.map.color_text,
            separator_margin: global.alias.margin_xs,
            separator_color: global.alias.color_text_description,
        }
    }
}

token_struct! {
    /// Splitter 的 Component Token（对齐 antd `components/splitter/style`）。
    pub struct SplitterToken => SplitterTokenPatch {
        /// 拖拽标识元素大小（deprecated，取 resizeSpinnerSize）。
        pub resize_spinner_size: f64 = 20.,
        /// 拖拽标识元素大小。
        pub split_bar_draggable_size: f64 = 20.,
        /// 拖拽元素显示大小。
        pub split_bar_size: f64 = 2.,
        /// 拖拽触发区域大小。
        pub split_trigger_size: f64 = 6.,
    }
}

impl SplitterToken {
    /// antd `prepareComponentToken` 默认值派生。
    pub fn derive(_global: &GlobalToken) -> Self {
        Self::default()
    }
}

impl SplitterTokenPatch {
    /// 应用 patch 并处理 `splitBarDraggableSize ?? resizeSpinnerSize` 联动。
    pub fn apply_to(&self, target: &mut SplitterToken) {
        if let Some(v) = &self.resize_spinner_size {
            target.resize_spinner_size = *v;
        }
        if let Some(v) = &self.split_bar_size {
            target.split_bar_size = *v;
        }
        if let Some(v) = &self.split_trigger_size {
            target.split_trigger_size = *v;
        }
        if let Some(v) = &self.split_bar_draggable_size {
            target.split_bar_draggable_size = *v;
        } else {
            target.split_bar_draggable_size = target.resize_spinner_size;
        }
    }
}


token_struct! {
    /// Dropdown 的 Component Token（对齐 antd `components/dropdown/style`）。
    pub struct DropdownToken => DropdownTokenPatch {
        /// 下拉菜单纵向内边距（px，对应 antd `paddingBlock`）。
        pub padding_block: f64 = 5.,
        /// 下拉菜单 z-index（对应 antd `zIndexPopup`）。
        pub z_index_popup: f64 = 1050.,
    }
}

impl DropdownToken {
    /// antd `prepareComponentToken` 默认值派生。
    pub fn derive(global: &GlobalToken) -> Self {
        Self {
            padding_block: 5.,
            z_index_popup: global.seed.z_index_popup_base as f64 + 50.,
        }
    }
}

token_struct! {
    /// Menu 的 Component Token（对齐 antd `components/menu/style`）。
    pub struct MenuToken => MenuTokenPatch {
        /// 弹出菜单层级。
        pub z_index_popup: f64 = 1050.,
        /// 弹出子菜单最小宽度（px）。
        pub dropdown_width: f64 = 160.,
        /// 菜单项文字颜色。
        pub item_color: Rgba = Rgba::from_bytes(0, 0, 0, 0xe0),
        /// 菜单背景色。
        pub item_bg: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        /// 展开的子菜单背景色。
        pub sub_menu_item_bg: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        /// 菜单项悬浮文字颜色。
        pub item_hover_color: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff),
        /// 菜单项悬浮背景色。
        pub item_hover_bg: Rgba = Rgba::from_bytes(0, 0, 0, 0x0a),
        /// 菜单项激活背景色。
        pub item_active_bg: Rgba = Rgba::from_bytes(0xe6, 0xf4, 0xff, 0xff),
        /// 菜单项选中文字颜色。
        pub item_selected_color: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff),
        /// 菜单项选中背景色。
        pub item_selected_bg: Rgba = Rgba::from_bytes(0xe6, 0xf4, 0xff, 0xff),
        /// 禁用且选中菜单项的背景色。
        pub item_active_bg_disabled: Rgba = Rgba::from_bytes(0, 0, 0, 0x26),
        /// 禁用且选中菜单项的文字颜色。
        pub item_active_color_disabled: Rgba = Rgba::from_bytes(0, 0, 0, 0x40),
        /// 菜单项高度（px）。
        pub item_height: f64 = 40.,
        /// 菜单项横向外边距（px）。
        pub item_margin_inline: f64 = 4.,
        /// 菜单项纵向外边距（px）。
        pub item_margin_block: f64 = 4.,
        /// 菜单项圆角（px）。
        pub item_border_radius: f64 = 8.,
        /// 弹出子菜单项圆角（px）。
        pub sub_menu_item_border_radius: f64 = 4.,
        /// 水平菜单项圆角（px）。
        pub horizontal_item_border_radius: f64 = 0.,
        /// 水平菜单选中文字颜色。
        pub horizontal_item_selected_color: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff),
        /// 水平菜单选中背景色。
        pub horizontal_item_selected_bg: Rgba = Rgba::new(0., 0., 0., 0.),
        /// 水平菜单悬浮背景色。
        pub horizontal_item_hover_bg: Rgba = Rgba::new(0., 0., 0., 0.),
        /// 水平菜单行高（px）。
        pub horizontal_line_height: f64 = 46.,
        /// 水平菜单项内边距。
        pub horizontal_item_padding: Padding = Padding::xy(0., 20.),
        /// 水平菜单项外边距。
        pub horizontal_item_margin: Padding = Padding::xy(0., 0.),
        /// 水平菜单项高度（px）。
        pub horizontal_item_height: f64 = 46.,
        /// 图标大小（px）。
        pub icon_size: f64 = 14.,
        /// 图标与文字间距（px）。
        pub icon_margin_inline_end: f64 = 8.,
        /// 折叠时图标大小（px）。
        pub collapsed_icon_size: f64 = 16.,
        /// 折叠时菜单宽度（px）。
        pub collapsed_width: f64 = 80.,
        /// 折叠时图标与文字间距（px）。
        pub collapsed_margin_inline_end: f64 = 12.,
        /// 分组标题颜色。
        pub group_title_color: Rgba = Rgba::from_bytes(0, 0, 0, 0x73),
        /// 分组标题字号（px）。
        pub group_title_font_size: f64 = 14.,
        /// 分组标题行高（相对字号倍数）。
        pub group_title_line_height: f64 = 22. / 14.,
        /// 分组标题内边距。
        pub group_title_padding: Padding = Padding::xy(8., 16.),
        /// 菜单项横向内边距（px）。
        pub item_padding_inline: f64 = 16.,
        /// 子菜单项横向内边距（px）。
        pub sub_menu_item_padding_inline: f64 = 20.,
        /// 内嵌菜单每级缩进（px）。
        pub inline_indent: f64 = 24.,
        /// 展开 / 收起动效时长。
        pub motion_duration: Seconds = Seconds(0.2),
        /// 弹出菜单背景色。
        pub popup_bg: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        /// 水平菜单活动指示条宽度（px）。
        pub active_bar_width: f64 = 2.,
        /// 水平菜单活动指示条边框宽度（px）。
        pub active_bar_border_width: f64 = 1.,
        /// 水平菜单活动指示条颜色。
        pub active_bar_color: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff),
        /// 暗色主题菜单项文字颜色。
        pub dark_item_color: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        /// 暗色主题菜单背景色。
        pub dark_item_bg: Rgba = Rgba::from_bytes(0x00, 0x15, 0x29, 0xff),
        /// 暗色主题展开子菜单背景色。
        pub dark_sub_menu_item_bg: Rgba = Rgba::from_bytes(0x00, 0x0c, 0x17, 0xff),
        /// 暗色主题菜单项悬浮文字颜色。
        pub dark_item_hover_color: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        /// 暗色主题菜单项悬浮背景色。
        pub dark_item_hover_bg: Rgba = Rgba::new(0., 0., 0., 0.),
        /// 暗色主题菜单项选中文字颜色。
        pub dark_item_selected_color: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        /// 暗色主题菜单项选中背景色。
        pub dark_item_selected_bg: Rgba = Rgba::from_bytes(0x16, 0x77, 0xff, 0xff),
        /// 暗色主题弹出菜单背景色。
        pub dark_popup_bg: Rgba = Rgba::from_bytes(0x00, 0x15, 0x29, 0xff),
        /// 暗色主题分组标题颜色。
        pub dark_group_title_color: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xa6),
    }
}

impl MenuToken {
    /// antd `prepareComponentToken` 默认值派生。
    pub fn derive(global: &GlobalToken) -> Self {
        let map = &global.map;
        let alias = &global.alias;
        let seed = &global.seed;
        let transparent = Rgba::new(0., 0., 0., 0.);
        Self {
            z_index_popup: seed.z_index_popup_base as f64 + 50.,
            dropdown_width: 160.,
            item_color: map.color_text,
            item_bg: map.color_bg_container,
            sub_menu_item_bg: map.color_bg_container,
            item_hover_color: map.color_primary,
            item_hover_bg: alias.control_item_bg_hover,
            item_active_bg: alias.control_item_bg_active,
            item_selected_color: map.color_primary,
            item_selected_bg: alias.control_item_bg_active,
            item_active_bg_disabled: alias.control_item_bg_active_disabled,
            item_active_color_disabled: alias.color_text_disabled,
            item_height: 40.,
            item_margin_inline: alias.margin_xxs,
            item_margin_block: 4.,
            item_border_radius: map.border_radius_lg,
            sub_menu_item_border_radius: map.border_radius_sm,
            horizontal_item_border_radius: 0.,
            horizontal_item_selected_color: map.color_primary,
            horizontal_item_selected_bg: transparent,
            horizontal_item_hover_bg: transparent,
            horizontal_line_height: 46.,
            horizontal_item_padding: Padding::xy(0., 20.),
            horizontal_item_margin: Padding::xy(0., 0.),
            horizontal_item_height: 46.,
            icon_size: map.font_size,
            icon_margin_inline_end: alias.margin_xs,
            collapsed_icon_size: 16.,
            collapsed_width: 80.,
            collapsed_margin_inline_end: 12.,
            group_title_color: alias.color_text_description,
            group_title_font_size: map.font_size,
            group_title_line_height: map.line_height,
            group_title_padding: Padding::xy(8., 16.),
            item_padding_inline: 16.,
            sub_menu_item_padding_inline: 20.,
            inline_indent: 24.,
            motion_duration: map.motion_duration_mid,
            popup_bg: map.color_bg_elevated,
            active_bar_width: map.line_width_bold,
            active_bar_border_width: seed.line_width,
            active_bar_color: map.color_primary,
            dark_item_color: alias.color_text_light_solid,
            dark_item_bg: Rgba::from_bytes(0x00, 0x15, 0x29, 0xff),
            dark_sub_menu_item_bg: Rgba::from_bytes(0x00, 0x0c, 0x17, 0xff),
            dark_item_hover_color: alias.color_text_light_solid,
            dark_item_hover_bg: transparent,
            dark_item_selected_color: alias.color_text_light_solid,
            dark_item_selected_bg: map.color_primary,
            dark_popup_bg: Rgba::from_bytes(0x00, 0x15, 0x29, 0xff),
            dark_group_title_color: alias.color_text_description,
        }
    }
}

token_struct! {
    /// Pagination 的 Component Token（对齐 antd `components/pagination/style`）。
    pub struct PaginationToken => PaginationTokenPatch {
        /// 页码项背景色。
        pub item_bg: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        /// 页码项尺寸（px）。
        pub item_size: f64 = 32.,
        /// 小号页码项尺寸（px）。
        pub item_size_sm: f64 = 24.,
        /// 激活页码项背景色。
        pub item_active_bg: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        /// 上 / 下一页等链接项背景色。
        pub item_link_bg: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        /// 激活且禁用页码项文字颜色。
        pub item_active_color_disabled: Rgba = Rgba::from_bytes(0, 0, 0, 0x40),
        /// 激活且禁用页码项背景色。
        pub item_active_bg_disabled: Rgba = Rgba::from_bytes(0, 0, 0, 0x26),
        /// 输入框背景色。
        pub item_input_bg: Rgba = Rgba::from_bytes(0xff, 0xff, 0xff, 0xff),
        /// 小号尺寸下每页数量选择器顶部偏移（px）。
        pub mini_options_size_changer_top: f64 = 0.,
        /// 页码项横向内边距（antd `paginationItemPaddingInline`）。
        pub padding_inline: f64 = 6.,
        /// 省略号项字间距（antd `paginationEllipsisLetterSpacing`）。
        pub ellipsis_letter_spacing: f64 = 2.,
        /// 省略号项文本缩进（antd `paginationEllipsisTextIndent`，单位 em）。
        pub ellipsis_text_indent: f64 = 0.13,
        /// 简易模式斜杠左侧间距（antd `paginationSlashMarginInlineStart`）。
        pub slash_margin_inline_start: f64 = 12.,
        /// 简易模式斜杠右侧间距（antd `paginationSlashMarginInlineEnd`）。
        pub slash_margin_inline_end: f64 = 12.,
        /// 小号选项区左侧间距（antd `paginationMiniOptionsMarginInlineStart`）。
        pub mini_options_margin_inline_start: f64 = 2.,
        /// 快速跳转输入框宽度（px）。
        pub quick_jumper_input_width: f64 = 50.,
        /// 小号快速跳转输入框宽度（px）。
        pub mini_quick_jumper_input_width: f64 = 44.,
    }
}

impl PaginationToken {
    /// antd `prepareComponentToken` / `prepareToken` 默认值派生。
    pub fn derive(global: &GlobalToken) -> Self {
        let map = &global.map;
        let alias = &global.alias;
        Self {
            item_bg: map.color_bg_container,
            item_size: map.control_height,
            item_size_sm: map.control_height_sm,
            item_active_bg: map.color_bg_container,
            item_link_bg: map.color_bg_container,
            item_active_color_disabled: alias.color_text_disabled,
            item_active_bg_disabled: alias.control_item_bg_active_disabled,
            item_input_bg: map.color_bg_container,
            mini_options_size_changer_top: 0.,
            padding_inline: alias.margin_xxs * 1.5,
            ellipsis_letter_spacing: alias.margin_xxs / 2.,
            ellipsis_text_indent: 0.13,
            slash_margin_inline_start: alias.margin_sm,
            slash_margin_inline_end: alias.margin_sm,
            mini_options_margin_inline_start: alias.margin_xxs / 2.,
            quick_jumper_input_width: map.control_height_lg * 1.25,
            mini_quick_jumper_input_width: map.control_height_lg * 1.1,
        }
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
