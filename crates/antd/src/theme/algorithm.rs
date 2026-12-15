//! 主题算法：对齐 antd `theme.defaultAlgorithm` / `darkAlgorithm` / `compactAlgorithm`。
//!
//! 算法链依次生效，后一个算法接收前一个的 MapToken 作为输入（antd 同款语义）。

use serde::{Deserialize, Serialize};

use super::token::{MapToken, SeedToken};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Algorithm {
    #[default]
    Default,
    Dark,
    Compact,
}

/// 依次运行算法链；空链等价于 `[Default]`。
pub fn run(chain: &[Algorithm], seed: &SeedToken) -> MapToken {
    let mut current: Option<MapToken> = None;
    for algo in chain {
        current = Some(match algo {
            Algorithm::Default => MapToken::derive(seed),
            Algorithm::Dark => MapToken::derive_dark(seed, current.as_ref()),
            Algorithm::Compact => MapToken::derive_compact(seed, current.as_ref()),
        });
    }
    current.unwrap_or_else(|| MapToken::derive(seed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::color::Rgba;

    fn hex(c: Rgba) -> String {
        c.to_hex()
    }

    #[test]
    fn default_algorithm_matches_antd_docs() {
        let seed = SeedToken::default();
        let map = run(&[], &seed);
        assert_eq!(hex(map.color_primary_bg), "#e6f4ff");
        assert_eq!(hex(map.color_primary_bg_hover), "#bae0ff");
        assert_eq!(hex(map.color_primary_border), "#91caff");
        assert_eq!(hex(map.color_primary_hover), "#4096ff");
        assert_eq!(hex(map.color_primary_active), "#0958d9");
        assert_eq!(hex(map.color_bg_layout), "#f5f5f5");
        assert_eq!(hex(map.color_border), "#d9d9d9");
        assert_eq!(hex(map.color_border_secondary), "#f0f0f0");
        assert_eq!(hex(map.color_error), "#ff4d4f");
        assert_eq!(hex(map.color_success), "#52c41a");
        assert_eq!(hex(map.color_warning), "#faad14");
    }

    #[test]
    fn font_and_size_tokens_match_antd_docs() {
        let seed = SeedToken::default();
        let map = run(&[], &seed);
        assert_eq!(map.font_size_heading1, 38.);
        assert_eq!(map.font_size_heading2, 30.);
        assert_eq!(map.font_size_heading3, 24.);
        assert_eq!(map.font_size_heading4, 20.);
        assert_eq!(map.font_size_heading5, 16.);
        assert!((map.line_height - 22. / 14.).abs() < 1e-9);
        assert_eq!(map.control_height_sm, 24.);
        assert_eq!(map.control_height_lg, 40.);
        assert_eq!(map.size_xxl, 48.);
        assert_eq!(map.border_radius_lg, 8.);
        assert_eq!(map.border_radius_sm, 4.);
        assert_eq!(map.border_radius_xs, 2.);
        assert_eq!(map.border_radius_outer, 4.);
    }

    #[test]
    fn dark_algorithm_produces_dark_theme() {
        let seed = SeedToken::default();
        let map = run(&[Algorithm::Dark], &seed);
        // 暗色布局背景比容器背景更暗
        assert!(map.color_bg_layout.to_hsv().2 < map.color_bg_container.to_hsv().2);
        // 文本是亮色
        assert!(map.color_text.to_hsv().2 > 0.7);
        // colorPrimaryBg = colorPrimaryBorder（antd 暗色特化）
        assert_eq!(map.color_primary_bg, map.color_primary_border);
    }

    #[test]
    fn compact_algorithm_shrinks_sizes_keeps_colors() {
        let seed = SeedToken::default();
        let map = run(&[Algorithm::Compact], &seed);
        let base = run(&[], &seed);
        assert_eq!(map.control_height, 28.);
        assert_eq!(map.size, 8.);
        assert_eq!(map.color_text, base.color_text);
        assert_eq!(map.color_primary, base.color_primary);
    }

    #[test]
    fn algorithm_chain_dark_then_compact() {
        let seed = SeedToken::default();
        let map = run(&[Algorithm::Dark, Algorithm::Compact], &seed);
        assert_eq!(map.control_height, 28.);
        assert!(map.color_bg_layout.to_hsv().2 < map.color_bg_container.to_hsv().2);
    }

    #[test]
    fn custom_seed_color_derives_palette() {
        let mut seed = SeedToken::default();
        seed.color_primary = Rgba::parse("#1890ff").unwrap();
        let map = run(&[], &seed);
        assert_eq!(hex(map.color_primary), "#1890ff");
        // 派生梯度应随之变化（且与默认主题不同）
        assert_ne!(hex(map.color_primary_bg), "#e6f4ff");
    }
}
