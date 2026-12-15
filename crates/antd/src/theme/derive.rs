//! Token 派生逻辑：复刻 antd `components/theme/themes/**` 的各个 gen* 函数。

use super::color::{get_alpha_color, AlphaArg, Rgba};
use super::palette::{generate, generate_dark, map_dark_palette, map_light_palette};
use super::token::{AliasToken, MapToken, Palettes, PresetPalette, SeedToken};
use super::types::{Seconds, Shadow, ShadowList};

fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

// ======================================================================
// ==                    genFontSizes / genFontMapToken                 ==
// ======================================================================

/// antd `genFontSizes`：返回 10 组 (size, line_height)。
fn gen_font_sizes(base: f64) -> [(f64, f64); 10] {
    let mut out = [(0., 0.); 10];
    for (index, item) in out.iter_mut().enumerate() {
        let i = index as f64 - 1.;
        let base_size = base * std::f64::consts::E.powf(i / 5.);
        let int_size = if index > 1 {
            base_size.floor()
        } else {
            base_size.ceil()
        };
        // 转偶数
        let size = (int_size / 2.).floor() * 2.;
        *item = (size, (size + 8.) / size);
    }
    out[1].0 = base;
    out[1].1 = (base + 8.) / base;
    out
}

/// antd `genFontMapToken`。
fn gen_font_map(map: &mut MapToken, font_size: f64) {
    let pairs = gen_font_sizes(font_size);
    let size = |i: usize| pairs[i].0;
    let lh = |i: usize| pairs[i].1;

    map.font_size_sm = size(0);
    map.font_size = size(1);
    map.font_size_lg = size(2);
    map.font_size_xl = size(3);
    map.font_size_heading1 = size(6);
    map.font_size_heading2 = size(5);
    map.font_size_heading3 = size(4);
    map.font_size_heading4 = size(3);
    map.font_size_heading5 = size(2);

    map.line_height = lh(1);
    map.line_height_sm = lh(0);
    map.line_height_lg = lh(2);
    map.line_height_heading1 = lh(6);
    map.line_height_heading2 = lh(5);
    map.line_height_heading3 = lh(4);
    map.line_height_heading4 = lh(3);
    map.line_height_heading5 = lh(2);

    map.font_height = js_round(map.line_height * map.font_size);
    map.font_height_sm = js_round(map.line_height_sm * map.font_size_sm);
    map.font_height_lg = js_round(map.line_height_lg * map.font_size_lg);
}

// ======================================================================
// ==                    genSizeMapToken / genControlHeight             ==
// ======================================================================

/// antd `genSizeMapToken`。
fn gen_size_map(map: &mut MapToken, seed: &SeedToken) {
    let (unit, step) = (seed.size_unit, seed.size_step);
    map.size_xxl = unit * (step + 8.);
    map.size_xl = unit * (step + 4.);
    map.size_lg = unit * (step + 2.);
    map.size_md = unit * (step + 1.);
    map.size_ms = unit * step;
    map.size = unit * step;
    map.size_sm = unit * (step - 1.);
    map.size_xs = unit * (step - 2.);
    map.size_xxs = unit * (step - 3.);
}

/// antd `compact/genCompactSizeMapToken`。
fn gen_compact_size_map(map: &mut MapToken, seed: &SeedToken) {
    let (unit, step) = (seed.size_unit, seed.size_step);
    let compact = step - 2.;
    map.size_xxl = unit * (compact + 10.);
    map.size_xl = unit * (compact + 6.);
    map.size_lg = unit * (compact + 2.);
    map.size_md = unit * (compact + 2.);
    map.size_ms = unit * (compact + 1.);
    map.size = unit * compact;
    map.size_sm = unit * compact;
    map.size_xs = unit * (compact - 1.);
    map.size_xxs = unit * (compact - 1.);
}

/// antd `genControlHeight`（并设置有效 control_height）。
fn gen_control_height(map: &mut MapToken, control_height: f64) {
    map.control_height = control_height;
    map.control_height_sm = control_height * 0.75;
    map.control_height_xs = control_height * 0.5;
    map.control_height_lg = control_height * 1.25;
}

// ======================================================================
// ==                    genRadius / genCommonMapToken                  ==
// ======================================================================

/// antd `genRadius`。
fn gen_radius(map: &mut MapToken, radius_base: f64) {
    let mut radius_lg = radius_base;
    let mut radius_sm = radius_base;
    let mut radius_xs = radius_base;
    let mut radius_outer = radius_base;

    if (5. ..6.).contains(&radius_base) {
        radius_lg = radius_base + 1.;
    } else if (6. ..16.).contains(&radius_base) {
        radius_lg = radius_base + 2.;
    } else if radius_base >= 16. {
        radius_lg = 16.;
    }

    if (5. ..7.).contains(&radius_base) {
        radius_sm = 4.;
    } else if (7. ..8.).contains(&radius_base) {
        radius_sm = 5.;
    } else if (8. ..14.).contains(&radius_base) {
        radius_sm = 6.;
    } else if (14. ..16.).contains(&radius_base) {
        radius_sm = 7.;
    } else if radius_base >= 16. {
        radius_sm = 8.;
    }

    if (2. ..6.).contains(&radius_base) {
        radius_xs = 1.;
    } else if radius_base >= 6. {
        radius_xs = 2.;
    }

    if (4. ..8.).contains(&radius_base) {
        radius_outer = 4.;
    } else if radius_base >= 8. {
        radius_outer = 6.;
    }

    map.border_radius_xs = radius_xs;
    map.border_radius_sm = radius_sm;
    map.border_radius_lg = radius_lg;
    map.border_radius_outer = radius_outer;
}

/// antd `genCommonMapToken`。
fn gen_common_map(map: &mut MapToken, seed: &SeedToken) {
    let (motion_unit, motion_base) = (seed.motion_unit, seed.motion_base);
    // motion === false 时全部动效时长归零
    let scale = if seed.motion { 1. } else { 0. };
    map.motion_duration_fast = Seconds((motion_base + motion_unit) * scale);
    map.motion_duration_mid = Seconds((motion_base + motion_unit * 2.) * scale);
    map.motion_duration_slow = Seconds((motion_base + motion_unit * 3.) * scale);
    map.line_width_bold = seed.line_width + 1.;
    gen_radius(map, seed.border_radius);
}

// ======================================================================
// ==                  中性色 / 状态色 / 色板派生                        ==
// ======================================================================

/// antd `generateNeutralColorPalettes`（亮/暗两套）。
fn gen_neutral(map: &mut MapToken, seed: &SeedToken, dark: bool) {
    let bg_base = seed.color_bg_base.resolve(if dark {
        Rgba::parse("#000").unwrap()
    } else {
        Rgba::parse("#fff").unwrap()
    });
    let text_base = seed.color_text_base.resolve(if dark {
        Rgba::parse("#fff").unwrap()
    } else {
        Rgba::parse("#000").unwrap()
    });
    let color_shadow = if dark {
        Rgba::parse("rgba(255, 255, 255, 0.2)").unwrap()
    } else {
        Rgba::parse("#000").unwrap()
    };

    let alpha = |a: f64| get_alpha_color(text_base, AlphaArg::Alpha(a));
    let solid = |amount: f64| if dark { bg_base.lighten(amount) } else { bg_base.darken(amount) };

    map.color_bg_base = bg_base;
    map.color_text_base = text_base;
    map.color_shadow = color_shadow;

    if dark {
        map.color_text = alpha(0.85);
        map.color_text_secondary = alpha(0.65);
        map.color_text_tertiary = alpha(0.45);
        map.color_text_quaternary = alpha(0.25);
        map.color_fill = alpha(0.18);
        map.color_fill_secondary = alpha(0.12);
        map.color_fill_tertiary = alpha(0.08);
        map.color_fill_quaternary = alpha(0.04);
        map.color_bg_solid = alpha(0.95);
        map.color_bg_solid_hover = alpha(1.);
        map.color_bg_solid_active = alpha(0.9);
        map.color_bg_elevated = solid(12.);
        map.color_bg_container = solid(8.);
        map.color_bg_layout = solid(0.);
        map.color_bg_spotlight = solid(26.);
        map.color_bg_blur = alpha(0.04);
        map.color_border = solid(26.);
        map.color_border_disabled = solid(26.);
        map.color_border_secondary = solid(19.);
    } else {
        map.color_text = alpha(0.88);
        map.color_text_secondary = alpha(0.65);
        map.color_text_tertiary = alpha(0.45);
        map.color_text_quaternary = alpha(0.25);
        map.color_fill = alpha(0.15);
        map.color_fill_secondary = alpha(0.06);
        map.color_fill_tertiary = alpha(0.04);
        map.color_fill_quaternary = alpha(0.02);
        map.color_bg_solid = alpha(1.);
        map.color_bg_solid_hover = alpha(0.75);
        map.color_bg_solid_active = alpha(0.95);
        map.color_bg_layout = solid(4.);
        map.color_bg_container = solid(0.);
        map.color_bg_elevated = solid(0.);
        map.color_bg_spotlight = alpha(0.85);
        map.color_bg_blur = Rgba::parse("transparent").unwrap();
        map.color_border = solid(15.);
        map.color_border_disabled = solid(15.);
        map.color_border_secondary = solid(6.);
    }
}

/// 预设色板（`blue1..10` + `blueHover`/`blueActive` 等）。
fn gen_palettes(seed: &SeedToken, dark: bool) -> Palettes {
    let mut palettes = Palettes::default();
    for (name, base) in preset_bases(seed) {
        let raw = if dark {
            generate_dark(base, None)
        } else {
            generate(base)
        };
        let mapped = if dark {
            map_dark_palette(&raw)
        } else {
            map_light_palette(&raw)
        };
        // genColorMapToken: hover = palette[5], active = palette[7]（1-based）
        // dark 额外覆盖: hover = palette[7], active = palette[5]
        let (hover, active) = if dark {
            (mapped[6], mapped[4])
        } else {
            (mapped[4], mapped[6])
        };
        palettes.set(
            name,
            PresetPalette {
                colors: raw,
                hover,
                active,
            },
        );
    }
    palettes
}

/// antd `genColorMapToken`（亮/暗共用，palette 生成器不同）。
fn gen_color_map(map: &mut MapToken, seed: &SeedToken, dark: bool) {
    let mapped = |base: Rgba| {
        let raw = if dark {
            generate_dark(base, None)
        } else {
            generate(base)
        };
        if dark {
            map_dark_palette(&raw)
        } else {
            map_light_palette(&raw)
        }
    };

    let primary = mapped(seed.color_primary);
    let success = mapped(seed.color_success);
    let warning = mapped(seed.color_warning);
    let error = mapped(seed.color_error);
    let info = mapped(seed.color_info);
    let link = mapped(seed.color_link.resolve(seed.color_info));

    // 状态色梯度（下标 1..10，这里 0-based）
    // primary
    map.color_primary = primary[5];
    map.color_primary_bg = primary[0];
    map.color_primary_bg_hover = primary[1];
    map.color_primary_border = primary[2];
    map.color_primary_border_hover = primary[3];
    map.color_primary_hover = primary[4];
    map.color_primary_active = primary[6];
    map.color_primary_text_hover = primary[7];
    map.color_primary_text = primary[8];
    map.color_primary_text_active = primary[9];

    // success（hover = [4]）
    map.color_success = success[5];
    map.color_success_bg = success[0];
    map.color_success_bg_hover = success[1];
    map.color_success_border = success[2];
    map.color_success_border_hover = success[3];
    map.color_success_hover = success[3];
    map.color_success_active = success[6];
    map.color_success_text_hover = success[7];
    map.color_success_text = success[8];
    map.color_success_text_active = success[9];

    // warning（hover = [4]）
    map.color_warning = warning[5];
    map.color_warning_bg = warning[0];
    map.color_warning_bg_hover = warning[1];
    map.color_warning_border = warning[2];
    map.color_warning_border_hover = warning[3];
    map.color_warning_hover = warning[3];
    map.color_warning_active = warning[6];
    map.color_warning_text_hover = warning[7];
    map.color_warning_text = warning[8];
    map.color_warning_text_active = warning[9];

    // error（hover = [5]，多 bg_filled_hover / bg_active）
    map.color_error = error[5];
    map.color_error_bg = error[0];
    map.color_error_bg_hover = error[1];
    map.color_error_bg_filled_hover = error[0].mix(error[2], 50.);
    map.color_error_bg_active = error[2];
    map.color_error_border = error[2];
    map.color_error_border_hover = error[3];
    map.color_error_hover = error[4];
    map.color_error_active = error[6];
    map.color_error_text_hover = error[7];
    map.color_error_text = error[8];
    map.color_error_text_active = error[9];

    // info（hover = [4]）
    map.color_info = info[5];
    map.color_info_bg = info[0];
    map.color_info_bg_hover = info[1];
    map.color_info_border = info[2];
    map.color_info_border_hover = info[3];
    map.color_info_hover = info[3];
    map.color_info_active = info[6];
    map.color_info_text_hover = info[7];
    map.color_info_text = info[8];
    map.color_info_text_active = info[9];

    // link
    map.color_link = link[5];
    map.color_link_hover = link[3];
    map.color_link_active = link[6];

    map.color_bg_mask = Rgba::parse("rgba(0, 0, 0, 0.45)").unwrap();
    map.color_white = Rgba::parse("#fff").unwrap();
}

fn preset_bases(seed: &SeedToken) -> [(&'static str, Rgba); 13] {
    [
        ("blue", seed.blue),
        ("purple", seed.purple),
        ("cyan", seed.cyan),
        ("green", seed.green),
        ("magenta", seed.magenta),
        ("pink", seed.pink),
        ("red", seed.red),
        ("orange", seed.orange),
        ("yellow", seed.yellow),
        ("volcano", seed.volcano),
        ("geekblue", seed.geekblue),
        ("gold", seed.gold),
        ("lime", seed.lime),
    ]
}

// ======================================================================
// ==                          MapToken 派生                            ==
// ======================================================================

impl MapToken {
    /// 默认算法（亮色）。
    pub fn derive(seed: &SeedToken) -> Self {
        let mut map = MapToken::default();
        gen_color_map(&mut map, seed, false);
        gen_neutral(&mut map, seed, false);
        gen_font_map(&mut map, seed.font_size);
        gen_size_map(&mut map, seed);
        gen_control_height(&mut map, seed.control_height);
        gen_common_map(&mut map, seed);
        map.palettes = gen_palettes(seed, false);
        map
    }

    /// 暗色算法：基于前一个结果（或默认算法）二次加工。
    pub fn derive_dark(seed: &SeedToken, prev: Option<&MapToken>) -> Self {
        let mut map = prev.cloned().unwrap_or_else(|| Self::derive(seed));
        gen_color_map(&mut map, seed, true);
        gen_neutral(&mut map, seed, true);
        map.palettes = gen_palettes(seed, true);
        // Customize selected item background color
        map.color_primary_bg = map.color_primary_border;
        map.color_primary_bg_hover = map.color_primary_border_hover;
        map
    }

    /// 紧凑算法：只压尺寸/字号/控件高度，不动颜色。
    pub fn derive_compact(seed: &SeedToken, prev: Option<&MapToken>) -> Self {
        let mut map = prev.cloned().unwrap_or_else(|| Self::derive(seed));
        gen_compact_size_map(&mut map, seed);
        let base_font = map.font_size_sm;
        gen_font_map(&mut map, base_font);
        let control_height = map.control_height - 4.;
        gen_control_height(&mut map, control_height);
        map
    }
}

// ======================================================================
// ==                          AliasToken 派生                          ==
// ======================================================================

impl AliasToken {
    /// antd `formatToken`：由 Map 派生别名 token。
    pub fn derive(seed: &SeedToken, map: &MapToken) -> Self {
        let mut alias = AliasToken::default();
        let bg = map.color_bg_container;
        let shadow_base = map.color_shadow;

        // —— 背景 ——
        alias.color_fill_content = map.color_fill_secondary;
        alias.color_fill_content_hover = map.color_fill;
        alias.color_fill_alter = map.color_fill_quaternary;
        alias.color_bg_container_disabled = map.color_fill_tertiary;
        alias.color_bg_text_hover = map.color_fill_secondary;
        alias.color_bg_text_active = map.color_fill;

        // —— 边框 ——
        alias.color_border_bg = map.color_bg_container;
        alias.color_split = get_alpha_color(map.color_border_secondary, AlphaArg::Background(bg));

        // —— 文本 ——
        alias.color_text_placeholder = map.color_text_quaternary;
        alias.color_text_disabled = map.color_text_quaternary;
        alias.color_text_heading = map.color_text;
        alias.color_text_label = map.color_text_secondary;
        alias.color_text_description = map.color_text_tertiary;
        alias.color_text_light_solid = map.color_white;
        alias.color_highlight = map.color_error;
        alias.color_icon = map.color_text_tertiary;
        alias.color_icon_hover = map.color_text;

        // —— 轮廓 ——
        alias.color_error_outline = get_alpha_color(map.color_error_bg, AlphaArg::Background(bg));
        alias.color_warning_outline = get_alpha_color(map.color_warning_bg, AlphaArg::Background(bg));
        alias.color_error_affix = map.color_error;
        alias.color_warning_affix = map.color_warning;

        // —— 字体 ——
        alias.font_size_icon = map.font_size_sm;
        alias.font_weight_strong = 600.;

        // —— 线 ——
        alias.line_width_focus = if seed.focus_outline {
            seed.line_width * 3.
        } else {
            0.
        };

        // —— 控件 ——
        alias.control_outline_width = seed.line_width * 2.;
        alias.control_interactive_size = map.control_height / 2.;
        alias.control_item_bg_hover = map.color_fill_tertiary;
        alias.control_item_bg_active = map.color_primary_bg;
        alias.control_item_bg_active_hover = map.color_primary_bg_hover;
        alias.control_item_bg_active_disabled = map.color_fill;
        alias.control_tmp_outline = map.color_fill_quaternary;
        alias.control_outline = get_alpha_color(map.color_primary_bg, AlphaArg::Background(bg));

        // —— 间距 ——
        alias.padding_xxs = map.size_xxs;
        alias.padding_xs = map.size_xs;
        alias.padding_sm = map.size_sm;
        alias.padding = map.size;
        alias.padding_md = map.size_md;
        alias.padding_lg = map.size_lg;
        alias.padding_xl = map.size_xl;
        alias.padding_content_horizontal_lg = map.size_lg;
        alias.padding_content_vertical_lg = map.size_ms;
        alias.padding_content_horizontal = map.size_ms;
        alias.padding_content_vertical = map.size_sm;
        alias.padding_content_horizontal_sm = map.size;
        alias.padding_content_vertical_sm = map.size_xs;
        alias.margin_xxs = map.size_xxs;
        alias.margin_xs = map.size_xs;
        alias.margin_sm = map.size_sm;
        alias.margin = map.size;
        alias.margin_md = map.size_md;
        alias.margin_lg = map.size_lg;
        alias.margin_xl = map.size_xl;
        alias.margin_xxl = map.size_xxl;

        // —— 其他 ——
        alias.opacity_loading = 0.65;
        alias.control_padding_horizontal = 12.;
        alias.control_padding_horizontal_sm = 8.;
        alias.link_decoration = Default::default();
        alias.link_hover_decoration = Default::default();
        alias.link_focus_decoration = Default::default();

        // —— 阴影 ——
        let s = |alpha: f64| shadow_base.set_a(shadow_base.a * alpha);
        let sh = |alpha: f64, x: f64, y: f64, blur: f64, spread: f64| Shadow {
            x,
            y,
            blur,
            spread,
            color: s(alpha),
            inset: false,
        };
        alias.box_shadow = ShadowList(vec![
            sh(0.08, 0., 6., 16., 0.),
            sh(0.12, 0., 3., 6., -4.),
            sh(0.05, 0., 9., 28., 8.),
        ]);
        alias.box_shadow_secondary = ShadowList(vec![
            sh(0.08, 0., 6., 16., 0.),
            sh(0.12, 0., 3., 6., -4.),
            sh(0.05, 0., 9., 28., 8.),
        ]);
        alias.box_shadow_tertiary = ShadowList(vec![
            sh(0.05, 0., 1., 2., 0.),
            sh(0.03, 0., 1., 6., -1.),
            sh(0.03, 0., 2., 4., 0.),
        ]);
        alias.box_shadow_popover_arrow = ShadowList(vec![sh(0.05, 2., 2., 5., 0.)]);
        alias.box_shadow_card = ShadowList(vec![
            sh(0.16, 0., 1., 2., -2.),
            sh(0.12, 0., 3., 6., 0.),
            sh(0.09, 0., 5., 12., 4.),
        ]);
        alias.box_shadow_drawer_right = ShadowList(vec![
            sh(0.08, -6., 0., 16., 0.),
            sh(0.12, -3., 0., 6., -4.),
            sh(0.05, -9., 0., 28., 8.),
        ]);
        alias.box_shadow_drawer_left = ShadowList(vec![
            sh(0.08, 6., 0., 16., 0.),
            sh(0.12, 3., 0., 6., -4.),
            sh(0.05, 9., 0., 28., 8.),
        ]);
        alias.box_shadow_drawer_up = ShadowList(vec![
            sh(0.08, 0., 6., 16., 0.),
            sh(0.12, 0., 3., 6., -4.),
            sh(0.05, 0., 9., 28., 8.),
        ]);
        alias.box_shadow_drawer_down = ShadowList(vec![
            sh(0.08, 0., -6., 16., 0.),
            sh(0.12, 0., -3., 6., -4.),
            sh(0.05, 0., -9., 28., 8.),
        ]);
        let inset_sh = |alpha: f64, x: f64, y: f64| Shadow {
            x,
            y,
            blur: 8.,
            spread: -8.,
            color: s(alpha),
            inset: true,
        };
        alias.box_shadow_tabs_overflow_left = ShadowList(vec![inset_sh(0.08, 10., 0.)]);
        alias.box_shadow_tabs_overflow_right = ShadowList(vec![inset_sh(0.08, -10., 0.)]);
        alias.box_shadow_tabs_overflow_top = ShadowList(vec![inset_sh(0.08, 0., 10.)]);
        alias.box_shadow_tabs_overflow_bottom = ShadowList(vec![inset_sh(0.08, 0., -10.)]);
        alias.drop_shadow_popover = format!(
            "drop-shadow(0 6px 16px {}) drop-shadow(0 3px 6px {}) drop-shadow(0 9px 28px {})",
            s(0.08).to_css(),
            s(0.12).to_css(),
            s(0.05).to_css()
        );

        // —— 断点 ——
        alias.screen_xs = 480.;
        alias.screen_xs_min = 480.;
        alias.screen_xs_max = 575.;
        alias.screen_sm = 576.;
        alias.screen_sm_min = 576.;
        alias.screen_sm_max = 767.;
        alias.screen_md = 768.;
        alias.screen_md_min = 768.;
        alias.screen_md_max = 991.;
        alias.screen_lg = 992.;
        alias.screen_lg_min = 992.;
        alias.screen_lg_max = 1199.;
        alias.screen_xl = 1200.;
        alias.screen_xl_min = 1200.;
        alias.screen_xl_max = 1599.;
        alias.screen_xxl = 1600.;
        alias.screen_xxl_min = 1600.;
        alias.screen_xxl_max = 1919.;
        alias.screen_xxxl = 1920.;
        alias.screen_xxxl_min = 1920.;

        alias
    }
}
