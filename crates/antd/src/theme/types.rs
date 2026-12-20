//! Token 中使用的杂项值类型，serde 格式与 antd 的 CSS 字符串互通。

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::color::{ColorError, Rgba};

/// `lineType`：solid / dashed / dotted / double ...
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LineType {
    #[default]
    Solid,
    Dashed,
    Dotted,
    Double,
    Hidden,
    None,
}

/// CSS 时间（如 `0.1s`），内部以秒存储。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct Seconds(pub f64);

impl fmt::Display for Seconds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = format!("{}", self.0);
        f.write_str(&s)?;
        f.write_str("s")
    }
}

impl FromStr for Seconds {
    type Err = ColorError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let t = s.trim().strip_suffix("ms").map(|v| (v, 1e-3)).or_else(|| s.trim().strip_suffix('s').map(|v| (v, 1.))).unwrap_or((s.trim(), 1.));
        t.0.trim()
            .parse::<f64>()
            .map(|v| Seconds(v * t.1))
            .map_err(|_| ColorError(s.to_string()))
    }
}

impl Serialize for Seconds {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Seconds {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Seconds::from_str(&s).map_err(serde::de::Error::custom)
    }
}


/// CSS padding 简写（如 `"0 50px"` / `"24px 50px"`），内部按四边像素值存储。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Padding {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

impl Padding {
    pub const fn new(top: f64, right: f64, bottom: f64, left: f64) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }

    /// 上下 / 左右两值写法（如 `0 50px`）。
    pub const fn xy(vertical: f64, horizontal: f64) -> Self {
        Self {
            top: vertical,
            right: horizontal,
            bottom: vertical,
            left: horizontal,
        }
    }

    pub const fn all(value: f64) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }
}

fn format_padding_edge(v: f64) -> String {
    if v == 0. {
        "0".to_string()
    } else {
        format!("{}px", v)
    }
}

impl fmt::Display for Padding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let t = format_padding_edge(self.top);
        let r = format_padding_edge(self.right);
        let b = format_padding_edge(self.bottom);
        let l = format_padding_edge(self.left);
        if self.top == self.bottom && self.left == self.right {
            if self.top == self.right {
                write!(f, "{}", t)
            } else {
                write!(f, "{} {}", t, r)
            }
        } else if self.left == self.right {
            write!(f, "{} {} {}", t, r, b)
        } else {
            write!(f, "{} {} {} {}", t, r, b, l)
        }
    }
}

impl FromStr for Padding {
    type Err = ColorError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = || ColorError(s.to_string());
        let values: Vec<f64> = s
            .split_whitespace()
            .map(|part| {
                part.strip_suffix("px")
                    .unwrap_or(part)
                    .parse::<f64>()
                    .map_err(|_| err())
            })
            .collect::<Result<_, _>>()?;
        match values.as_slice() {
            [all] => Ok(Self::all(*all)),
            [y, x] => Ok(Self::xy(*y, *x)),
            [t, x, b] => Ok(Self::new(*t, *x, *b, *x)),
            [t, r, b, l] => Ok(Self::new(*t, *r, *b, *l)),
            _ => Err(err()),
        }
    }
}

impl Serialize for Padding {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Padding {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Padding::from_str(&s).map_err(serde::de::Error::custom)
    }
}

impl From<&str> for Padding {
    fn from(value: &str) -> Self {
        Padding::from_str(value).unwrap_or_default()
    }
}

/// `cubic-bezier(x1, y1, x2, y2)` 缓动曲线。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicBezier {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

impl CubicBezier {
    pub const fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self {
        Self { x1, y1, x2, y2 }
    }
}

impl fmt::Display for CubicBezier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cubic-bezier({}, {}, {}, {})",
            self.x1, self.y1, self.x2, self.y2
        )
    }
}

impl FromStr for CubicBezier {
    type Err = ColorError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = || ColorError(s.to_string());
        let inner = s
            .trim()
            .strip_prefix("cubic-bezier(")
            .and_then(|v| v.strip_suffix(')'))
            .ok_or_else(err)?;
        let mut nums = inner.split(',').map(str::trim);
        let mut next = || -> Result<f64, ColorError> {
            nums.next().ok_or_else(err)?.parse().map_err(|_| err())
        };
        let v = Self::new(next()?, next()?, next()?, next()?);
        Ok(v)
    }
}

impl Serialize for CubicBezier {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for CubicBezier {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        CubicBezier::from_str(&s).map_err(serde::de::Error::custom)
    }
}

/// 链接文本装饰。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Decoration {
    #[default]
    None,
    Underline,
    Overline,
    LineThrough,
}

/// 单层盒阴影（对应 CSS `x y blur spread color`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub x: f64,
    pub y: f64,
    pub blur: f64,
    pub spread: f64,
    pub color: Rgba,
    pub inset: bool,
}

impl fmt::Display for Shadow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.inset {
            write!(f, "inset ")?;
        }
        let dim = |v: f64| {
            if v == 0. {
                "0".to_string()
            } else {
                format!("{}px", v)
            }
        };
        write!(
            f,
            "{} {} {} {} {}",
            dim(self.x),
            dim(self.y),
            dim(self.blur),
            dim(self.spread),
            self.color.to_css()
        )
    }
}

impl FromStr for Shadow {
    type Err = ColorError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = || ColorError(s.to_string());
        let mut t = s.trim();
        let inset = t.starts_with("inset");
        if inset {
            t = t["inset".len()..].trim_start();
        }
        // 按空白切分，但保留括号内整体（rgba(0, 0, 0, 0.08) 不能被切碎）
        let mut tokens: Vec<String> = Vec::new();
        let mut depth = 0usize;
        let mut cur = String::new();
        for ch in t.chars() {
            match ch {
                '(' => {
                    depth += 1;
                    cur.push(ch);
                }
                ')' => {
                    depth = depth.saturating_sub(1);
                    cur.push(ch);
                }
                c if c.is_whitespace() && depth == 0 => {
                    if !cur.is_empty() {
                        tokens.push(std::mem::take(&mut cur));
                    }
                }
                c => cur.push(c),
            }
        }
        if !cur.is_empty() {
            tokens.push(cur);
        }
        let (color_idx, color) = tokens
            .iter()
            .enumerate()
            .find_map(|(i, p)| Rgba::parse(p).ok().map(|c| (i, c)))
            .ok_or_else(err)?;
        let dims: Vec<f64> = tokens
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != color_idx)
            .map(|(_, p)| {
                p.trim_end_matches("px")
                    .parse::<f64>()
                    .map_err(|_| err())
            })
            .collect::<Result<_, _>>()?;
        if dims.len() < 2 || dims.len() > 4 {
            return Err(err());
        }
        Ok(Shadow {
            x: dims[0],
            y: dims[1],
            blur: *dims.get(2).unwrap_or(&0.),
            spread: *dims.get(3).unwrap_or(&0.),
            color,
            inset,
        })
    }
}

/// 多层阴影（对应 CSS 多层 `box-shadow`，逗号分隔）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShadowList(pub Vec<Shadow>);

impl fmt::Display for ShadowList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts: Vec<String> = self.0.iter().map(Shadow::to_string).collect();
        f.write_str(&parts.join(", "))
    }
}

impl FromStr for ShadowList {
    type Err = ColorError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // 阴影串中的 `rgba(r, g, b, a)` 含逗号，需要按括号深度切分
        let mut items = Vec::new();
        let mut depth = 0usize;
        let mut start = 0usize;
        for (i, ch) in s.char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => {
                    items.push(&s[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        items.push(&s[start..]);
        Ok(ShadowList(
            items
                .iter()
                .map(|v| v.trim())
                .filter(|v| !v.is_empty())
                .map(|v| Shadow::from_str(v))
                .collect::<Result<_, _>>()?,
        ))
    }
}

impl Serialize for ShadowList {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for ShadowList {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        ShadowList::from_str(&s).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow_roundtrip() {
        let s = "0 6px 16px 0 rgba(0, 0, 0, 0.08)";
        let shadow: Shadow = s.parse().unwrap();
        assert_eq!(shadow.blur, 16.);
        assert_eq!(shadow.color.a, 0.08);
        assert_eq!(shadow.to_string(), s);

        let list: ShadowList = "0 1px 2px 0 rgba(0, 0, 0, 0.05), 0 1px 6px -1px rgba(0, 0, 0, 0.03)"
            .parse()
            .unwrap();
        assert_eq!(list.0.len(), 2);
    }

    #[test]
    fn seconds_and_bezier() {
        assert_eq!(Seconds::from_str("0.1s").unwrap().0, 0.1);
        assert_eq!(Seconds(0.1).to_string(), "0.1s");
        let c = CubicBezier::from_str("cubic-bezier(0.215, 0.61, 0.355, 1)").unwrap();
        assert_eq!(c.x1, 0.215);
        assert_eq!(c.to_string(), "cubic-bezier(0.215, 0.61, 0.355, 1)");
    }
}
