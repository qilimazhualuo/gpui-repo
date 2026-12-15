//! 颜色基础：与 antd（FastColor）对齐的 sRGB 颜色运算。
//!
//! antd 的派生算法工作在 RGB/HSV/HSL 空间（JS 浮点），这里用 f64 复刻同样的运算
//! 和舍入（JS `Math.round` = 正数四舍五入），保证与 antd 输出 ±2/255 以内。

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq)]
pub struct ColorError(pub String);

impl fmt::Display for ColorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid color: {}", self.0)
    }
}

impl std::error::Error for ColorError {}

/// sRGB 颜色 + alpha，各通道 0..=1。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

impl Default for Rgba {
    fn default() -> Self {
        Self::new(0., 0., 0., 1.)
    }
}

/// JS `Math.round`：正数四舍五入（half up）。
fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

fn byte(v: f64) -> u8 {
    js_round(v.clamp(0., 255.)) as u8
}

impl Rgba {
    pub const fn new(r: f64, g: f64, b: f64, a: f64) -> Self {
        Self { r, g, b, a }
    }

    /// 从 0..=255 的通道值构造。
    pub const fn from_bytes(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f64 / 255.,
            g: g as f64 / 255.,
            b: b as f64 / 255.,
            a: a as f64 / 255.,
        }
    }

    pub fn from_hex(s: &str) -> Result<Self, ColorError> {
        let hex = s.trim().strip_prefix('#').unwrap_or(s.trim());
        let expand = |c: u8| (c << 4) | c;
        let digits: Vec<u8> = hex
            .bytes()
            .map(|b| match b {
                b'0'..=b'9' => Ok(b - b'0'),
                b'a'..=b'f' => Ok(b - b'a' + 10),
                b'A'..=b'F' => Ok(b - b'A' + 10),
                _ => Err(ColorError(s.to_string())),
            })
            .collect::<Result<_, _>>()?;
        match digits.len() {
            3 => Ok(Self::from_bytes(
                expand(digits[0]),
                expand(digits[1]),
                expand(digits[2]),
                255,
            )),
            4 => Ok(Self::from_bytes(
                expand(digits[0]),
                expand(digits[1]),
                expand(digits[2]),
                expand(digits[3]),
            )),
            6 => Ok(Self::from_bytes(
                digits[0] * 16 + digits[1],
                digits[2] * 16 + digits[3],
                digits[4] * 16 + digits[5],
                255,
            )),
            8 => Ok(Self::from_bytes(
                digits[0] * 16 + digits[1],
                digits[2] * 16 + digits[3],
                digits[4] * 16 + digits[5],
                digits[6] * 16 + digits[7],
            )),
            _ => Err(ColorError(s.to_string())),
        }
    }

    /// 解析 antd 风格色值：`#rrggbb` / `#rrggbbaa` / `rgb()` / `rgba()` / `transparent`。
    pub fn parse(s: &str) -> Result<Self, ColorError> {
        let t = s.trim();
        if t.is_empty() {
            return Err(ColorError(s.to_string()));
        }
        if t.eq_ignore_ascii_case("transparent") {
            return Ok(Self::new(0., 0., 0., 0.));
        }
        if t.starts_with('#') {
            return Self::from_hex(t);
        }
        let lower = t.to_ascii_lowercase();
        let inner = lower
            .strip_prefix("rgba(")
            .or_else(|| lower.strip_prefix("rgb("))
            .and_then(|s| s.strip_suffix(')'))
            .ok_or_else(|| ColorError(s.to_string()))?;
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if parts.len() != 3 && parts.len() != 4 {
            return Err(ColorError(s.to_string()));
        }
        let channel = |p: &str| -> Result<f64, ColorError> {
            p.parse::<f64>().map_err(|_| ColorError(s.to_string()))
        };
        let r = channel(parts[0])?;
        let g = channel(parts[1])?;
        let b = channel(parts[2])?;
        let a = if parts.len() == 4 {
            channel(parts[3])?
        } else {
            1.
        };
        Ok(Self::new(r / 255., g / 255., b / 255., a))
    }

    /// `#rrggbb`（不含 alpha，四舍五入）。
    pub fn to_hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", byte(self.r * 255.), byte(self.g * 255.), byte(self.b * 255.))
    }

    /// 与 antd 输出格式对齐：不透明输出 hex，含 alpha 输出 `rgba(r, g, b, a)`。
    pub fn to_css(&self) -> String {
        if self.a >= 1. {
            self.to_hex()
        } else {
            format!(
                "rgba({}, {}, {}, {})",
                byte(self.r * 255.),
                byte(self.g * 255.),
                byte(self.b * 255.),
                fmt_num(self.a)
            )
        }
    }

    pub fn set_a(self, a: f64) -> Self {
        Self { a, ..self }
    }

    /// FastColor.mix：按百分比混入另一颜色（amount 0..=100）。
    pub fn mix(self, other: Self, amount: f64) -> Self {
        let t = amount / 100.;
        Self {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
            a: self.a + (other.a - self.a) * t,
        }
    }

    fn to_hsl(&self) -> (f64, f64, f64) {
        let (r, g, b) = (self.r, self.g, self.b);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.;
        if max == min {
            return (0., 0., l);
        }
        let d = max - min;
        let s = if l > 0.5 {
            d / (2. - max - min)
        } else {
            d / (max + min)
        };
        let h = if max == r {
            (g - b) / d + if g < b { 6. } else { 0. }
        } else if max == g {
            (b - r) / d + 2.
        } else {
            (r - g) / d + 4.
        };
        (h * 60., s, l)
    }

    fn from_hsl(h: f64, s: f64, l: f64) -> Self {
        let h = ((h % 360.) + 360.) % 360. / 360.;
        if s == 0. {
            return Self::new(l, l, l, 1.);
        }
        let q = if l < 0.5 {
            l * (1. + s)
        } else {
            l + s - l * s
        };
        let p = 2. * l - q;
        let channel = |t: f64| {
            let t = ((t % 1.) + 1.) % 1.;
            if t < 1. / 6. {
                p + (q - p) * 6. * t
            } else if t < 1. / 2. {
                q
            } else if t < 2. / 3. {
                p + (q - p) * (2. / 3. - t) * 6.
            } else {
                p
            }
        };
        Self::new(channel(h + 1. / 3.), channel(h), channel(h - 1. / 3.), 1.)
    }

    /// HSL 明度 -amount%（FastColor.darken）。
    pub fn darken(self, amount: f64) -> Self {
        let (h, s, l) = self.to_hsl();
        Self::from_hsl(h, s, (l - amount / 100.).clamp(0., 1.)).set_a(self.a)
    }

    /// HSL 明度 +amount%（FastColor.lighten）。
    pub fn lighten(self, amount: f64) -> Self {
        let (h, s, l) = self.to_hsl();
        Self::from_hsl(h, s, (l + amount / 100.).clamp(0., 1.)).set_a(self.a)
    }

    /// RGB -> HSV，h ∈ [0,360)，s/v ∈ [0,1]。
    pub fn to_hsv(&self) -> (f64, f64, f64) {
        let (r, g, b) = (self.r, self.g, self.b);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let d = max - min;
        let h = if d == 0. {
            0.
        } else if max == r {
            ((g - b) / d % 6. + 6.) % 6. * 60.
        } else if max == g {
            ((b - r) / d + 2.) * 60.
        } else {
            ((r - g) / d + 4.) * 60.
        };
        let s = if max == 0. { 0. } else { d / max };
        (h, s, max)
    }

    /// HSV -> RGB（s/v ∈ [0,1]，h ∈ [0,360)，alpha = 1）。
    pub fn from_hsv(h: f64, s: f64, v: f64) -> Self {
        let h = ((h % 360.) + 360.) % 360.;
        let c = v * s;
        let x = c * (1. - ((h / 60.) % 2. - 1.).abs());
        let m = v - c;
        let (r, g, b) = match (h / 60.) as u32 {
            0 => (c, x, 0.),
            1 => (x, c, 0.),
            2 => (0., c, x),
            3 => (0., x, c),
            4 => (x, 0., c),
            _ => (c, 0., x),
        };
        Self::new(r + m, g + m, b + m, 1.)
    }

    /// 转 gpui 的 Hsla（仅在投影到 gpui 时使用）。
    pub fn to_hsla(self) -> gpui::Hsla {
        let (h, s, l) = self.to_hsl();
        gpui::hsla(h as f32 / 360., s as f32, l as f32, self.a as f32)
    }

    /// 每通道与另一颜色的最大差值（0..=255）。
    pub fn max_channel_delta(self, other: Self) -> f64 {
        ((self.r - other.r).abs() * 255.)
            .max((self.g - other.g).abs() * 255.)
            .max((self.b - other.b).abs() * 255.)
    }
}

/// antd `theme/util/getAlphaColor`：把一个不透明色转换成"叠在 bg 上等于自身"的半透明色。
/// 第二参数为背景色时，alpha = 通道最大差 / 255（保留两位小数），色值反解。
/// 第二参数为数字时，等价于 setA。
pub fn get_alpha_color(base: Rgba, arg: AlphaArg) -> Rgba {
    match arg {
        AlphaArg::Alpha(a) => base.set_a(a),
        AlphaArg::Background(bg) => {
            let a = js_round(base.max_channel_delta(bg) / 255. * 100.) / 100.;
            if a <= 0. {
                return base.set_a(0.);
            }
            let solve = |c: f64, b: f64| (c - (1. - a) * b) / a;
            Rgba::new(
                solve(base.r, bg.r),
                solve(base.g, bg.g),
                solve(base.b, bg.b),
                a,
            )
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum AlphaArg {
    Alpha(f64),
    Background(Rgba),
}

impl From<f64> for AlphaArg {
    fn from(a: f64) -> Self {
        AlphaArg::Alpha(a)
    }
}

impl From<Rgba> for AlphaArg {
    fn from(bg: Rgba) -> Self {
        AlphaArg::Background(bg)
    }
}

fn fmt_num(v: f64) -> String {
    let s = format!("{}", v);
    s
}

impl fmt::Display for Rgba {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_css())
    }
}

impl FromStr for Rgba {
    type Err = ColorError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl Serialize for Rgba {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_css())
    }
}

impl<'de> Deserialize<'de> for Rgba {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Rgba::parse(&s).map_err(serde::de::Error::custom)
    }
}

/// antd 中 `colorLink`/`colorTextBase`/`colorBgBase` 允许为空串（表示按主题算法取默认值）。
pub fn deserialize_opt_color<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Rgba>, D::Error> {
    let s = Option::<String>::deserialize(deserializer)?;
    match s.as_deref() {
        None | Some("") => Ok(None),
        Some(v) => Rgba::parse(v).map(Some).map_err(serde::de::Error::custom),
    }
}

pub fn serialize_opt_color<S: Serializer>(
    value: &Option<Rgba>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(c) => serializer.serialize_str(&c.to_css()),
        None => serializer.serialize_str(""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_format() {
        assert_eq!(Rgba::parse("#1677ff").unwrap().to_hex(), "#1677ff");
        assert_eq!(Rgba::parse("#fff").unwrap(), Rgba::from_bytes(255, 255, 255, 255));
        assert_eq!(
            Rgba::parse("rgba(0,0,0,0.88)").unwrap(),
            Rgba::new(0., 0., 0., 0.88)
        );
        assert_eq!(Rgba::parse("transparent").unwrap().a, 0.);
    }

    #[test]
    fn get_solid_color_matches_antd() {
        // getSolidColor(colorBgBase=#fff, 4) = #f5f5f5（文档 colorBgLayout）
        let white = Rgba::parse("#ffffff").unwrap();
        assert_eq!(white.darken(4.).to_hex(), "#f5f5f5");
        // getSolidColor(#fff, 15) = #d9d9d9（文档 colorBorder）
        assert_eq!(white.darken(15.).to_hex(), "#d9d9d9");
        // getSolidColor(#fff, 6) = #f0f0f0（文档 colorBorderSecondary）
        assert_eq!(white.darken(6.).to_hex(), "#f0f0f0");
    }

    #[test]
    fn get_alpha_color_matches_antd_docs() {
        let white = Rgba::parse("#ffffff").unwrap();
        // colorSplit = rgba(5,5,5,0.06)（getAlphaColor(colorBorderSecondary, colorBgContainer)）
        let split = get_alpha_color(Rgba::parse("#f0f0f0").unwrap(), AlphaArg::Background(white));
        assert_eq!(split.a, 0.06);
        assert_eq!(byte(split.r * 255.), 5);
        // controlOutline = rgba(5,145,255,0.1)
        let outline = get_alpha_color(Rgba::parse("#e6f4ff").unwrap(), AlphaArg::Background(white));
        assert_eq!(outline.a, 0.1);
        assert_eq!(byte(outline.g * 255.), 145);
        assert_eq!(byte(outline.b * 255.), 255);
    }
}
