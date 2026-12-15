//! 色板生成：复刻 `@ant-design/colors` 的 `generate()`（10 阶梯度 + 暗色映射表）。

use super::color::Rgba;

const HUE_STEP: f64 = 2.;
const SATURATION_STEP: f64 = 0.16;
const SATURATION_STEP2: f64 = 0.05;
const BRIGHTNESS_STEP1: f64 = 0.05;
const BRIGHTNESS_STEP2: f64 = 0.15;
const LIGHT_COLOR_COUNT: i32 = 5;
const DARK_COLOR_COUNT: i32 = 4;

/// 暗色主题颜色映射表（index 指向浅色色板，amount 为混入百分比）。
const DARK_COLOR_MAP: [(usize, f64); 10] = [
    (7, 15.),
    (6, 25.),
    (5, 30.),
    (5, 45.),
    (5, 65.),
    (5, 85.),
    (4, 90.),
    (3, 95.),
    (2, 97.),
    (1, 98.),
];

fn get_hue(hsv: (f64, f64, f64), i: i32, light: bool) -> f64 {
    let h = js_round(hsv.0);
    let mut hue = if (60. ..=240.).contains(&h) {
        if light {
            h - HUE_STEP * i as f64
        } else {
            h + HUE_STEP * i as f64
        }
    } else if light {
        h + HUE_STEP * i as f64
    } else {
        h - HUE_STEP * i as f64
    };
    if hue < 0. {
        hue += 360.;
    } else if hue >= 360. {
        hue -= 360.;
    }
    hue
}

fn get_saturation(hsv: (f64, f64, f64), i: i32, light: bool) -> f64 {
    // 灰色不改饱和度
    if hsv.0 == 0. && hsv.1 == 0. {
        return hsv.1;
    }
    let mut saturation = if light {
        hsv.1 - SATURATION_STEP * i as f64
    } else if i == DARK_COLOR_COUNT {
        hsv.1 + SATURATION_STEP
    } else {
        hsv.1 + SATURATION_STEP2 * i as f64
    };
    if saturation > 1. {
        saturation = 1.;
    }
    if light && i == LIGHT_COLOR_COUNT && saturation > 0.1 {
        saturation = 0.1;
    }
    if saturation < 0.06 {
        saturation = 0.06;
    }
    js_round(saturation * 100.) / 100.
}

fn get_value(hsv: (f64, f64, f64), i: i32, light: bool) -> f64 {
    let value = if light {
        hsv.2 + BRIGHTNESS_STEP1 * i as f64
    } else {
        hsv.2 - BRIGHTNESS_STEP2 * i as f64
    };
    let value = value.clamp(0., 1.);
    js_round(value * 100.) / 100.
}

fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// 浅色 10 阶色板（索引 0..9 对应 antd 的 `1`..`10`）。
pub fn generate(color: Rgba) -> [Rgba; 10] {
    let hsv = color.to_hsv();
    let mut patterns = Vec::with_capacity(10);
    for i in (1..=LIGHT_COLOR_COUNT).rev() {
        patterns.push(Rgba::from_hsv(
            get_hue(hsv, i, true),
            get_saturation(hsv, i, true),
            get_value(hsv, i, true),
        ));
    }
    patterns.push(color);
    for i in 1..=DARK_COLOR_COUNT {
        patterns.push(Rgba::from_hsv(
            get_hue(hsv, i, false),
            get_saturation(hsv, i, false),
            get_value(hsv, i, false),
        ));
    }
    patterns
        .into_iter()
        .map(|c| Rgba::parse(&c.to_hex()).unwrap_or(c))
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

/// 暗色主题色板（基于 `darkColorMap` 从浅色色板混合而来）。
pub fn generate_dark(color: Rgba, background: Option<Rgba>) -> [Rgba; 10] {
    let light = generate(color);
    let bg = background.unwrap_or(Rgba::parse("#141414").unwrap());
    let mut out = [Rgba::new(0., 0., 0., 1.); 10];
    for (i, (index, amount)) in DARK_COLOR_MAP.iter().enumerate() {
        // patterns[index] 指向浅色色板第 index 阶（generate 输出下标）
        out[i] = Rgba::parse(&bg.mix(light[*index], *amount).to_hex()).unwrap_or(bg);
    }
    out
}

/// antd `generateColorPalettes` 的 1..10 映射（浅色）。
pub fn map_light_palette(colors: &[Rgba; 10]) -> [Rgba; 10] {
    [
        colors[0], colors[1], colors[2], colors[3], colors[4], colors[5], colors[6], colors[4],
        colors[5], colors[6],
    ]
}

/// antd 暗色 `generateColorPalettes` 的 1..10 映射。
pub fn map_dark_palette(colors: &[Rgba; 10]) -> [Rgba; 10] {
    [
        colors[0], colors[1], colors[2], colors[3], colors[6], colors[5], colors[4], colors[6],
        colors[5], colors[4],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blue_palette_matches_ant_design_colors() {
        let blue = Rgba::parse("#1677ff").unwrap();
        let palette = generate(blue);
        let expected = [
            "#e6f4ff", "#bae0ff", "#91caff", "#69b1ff", "#4096ff", "#1677ff", "#0958d9",
            "#003eb3", "#002c8c", "#001d66",
        ];
        for (i, exp) in expected.iter().enumerate() {
            assert_eq!(palette[i].to_hex(), *exp, "index {}", i + 1);
        }
    }
}
