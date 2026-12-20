//! antd 风格 Masonry 瀑布流布局组件。
//!
//! 对齐 antd `Masonry`：支持固定 / 响应式列数、响应式间距、手动指定列、
//! 按最短列优先自动排列、显式高度与内容自适应高度测量，以及 `onLayoutChange` 回调。

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::panic::Location;
use std::rc::Rc;
use std::sync::Arc;

use gpui::base::StyledExt as _;
use gpui::{
    div, px, App, AnyElement, Global, IntoElement, ParentElement, RenderOnce, SharedString,
    StyleRefinement, Styled, Window,
};

use crate::components::grid::{
    Breakpoint, GutterValue, Responsive, Screens,
};
use crate::theme::{self, GlobalToken};

/// 手动指定列时允许不传高度值，按内容自然高度渲染。
const DEFAULT_ESTIMATED_HEIGHT: f32 = 100.;

/// 列数配置（对齐 antd `columns`: 固定数字或响应式断点映射）。
///
/// 响应式配置按最大命中断点取值；没有任何断点命中时回退到 `xs`，再回退到 `1`。
#[derive(Debug, Clone, PartialEq)]
pub enum MasonryColumns {
    Fixed(usize),
    Responsive(Responsive<usize>),
}

impl Default for MasonryColumns {
    fn default() -> Self {
        Self::Fixed(3)
    }
}

impl From<usize> for MasonryColumns {
    fn from(value: usize) -> Self {
        Self::Fixed(value)
    }
}

impl From<u16> for MasonryColumns {
    fn from(value: u16) -> Self {
        Self::Fixed(value as usize)
    }
}

impl From<i32> for MasonryColumns {
    fn from(value: i32) -> Self {
        Self::Fixed(value.max(1) as usize)
    }
}

impl From<Responsive<usize>> for MasonryColumns {
    fn from(value: Responsive<usize>) -> Self {
        Self::Responsive(value)
    }
}

fn responsive_value<T: Copy>(responsive: &Responsive<T>, breakpoint: Breakpoint) -> Option<T> {
    match breakpoint {
        Breakpoint::Xs => responsive.xs,
        Breakpoint::Sm => responsive.sm,
        Breakpoint::Md => responsive.md,
        Breakpoint::Lg => responsive.lg,
        Breakpoint::Xl => responsive.xl,
        Breakpoint::Xxl => responsive.xxl,
        Breakpoint::Xxxl => responsive.xxxl,
    }
}

impl MasonryColumns {
    /// 按当前视口宽度与主题断点解析列数（最小为 1）。
    pub fn resolve(&self, width: f32, token: &GlobalToken) -> usize {
        let count = match self {
            MasonryColumns::Fixed(count) => *count,
            MasonryColumns::Responsive(responsive) => {
                let screens = Screens::from_width(width, token);
                let mut resolved = responsive.xs.unwrap_or(1);
                // 对齐 antd `responsiveArray`：从最大断点向下找第一个命中且有定义的值。
                for breakpoint in [
                    Breakpoint::Xxxl,
                    Breakpoint::Xxl,
                    Breakpoint::Xl,
                    Breakpoint::Lg,
                    Breakpoint::Md,
                    Breakpoint::Sm,
                    Breakpoint::Xs,
                ] {
                    if screens.matches(breakpoint) {
                        if let Some(value) = responsive_value(responsive, breakpoint) {
                            resolved = value;
                            break;
                        }
                    }
                }
                resolved
            }
        };
        count.max(1)
    }
}

/// 瀑布流间距（对齐 antd `gutter`）。
///
/// 与 Grid 的 `gutter` 不同，Masonry 传入单个数值或响应式映射时同时作用于
/// 水平与垂直间距（对齐 antd Masonry `useGutter` 的 `[horizontal, vertical = horizontal]`）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MasonryGutter {
    pub horizontal: GutterValue,
    pub vertical: GutterValue,
}

impl MasonryGutter {
    pub const fn new() -> Self {
        Self {
            horizontal: GutterValue::Px(0.),
            vertical: GutterValue::Px(0.),
        }
    }

    pub fn xy(horizontal: impl Into<GutterValue>, vertical: impl Into<GutterValue>) -> Self {
        Self {
            horizontal: horizontal.into(),
            vertical: vertical.into(),
        }
    }

    /// 按当前视口宽度解析 `(horizontal, vertical)` 间距（px）。
    pub fn resolve(&self, width: f32, token: &GlobalToken) -> (f32, f32) {
        let resolve = |value: GutterValue| match value {
            GutterValue::Px(value) => value as f32,
            GutterValue::Responsive(responsive) => {
                responsive.resolve_or(width, token, 0.) as f32
            }
        };
        (resolve(self.horizontal), resolve(self.vertical))
    }
}

impl From<f64> for MasonryGutter {
    fn from(value: f64) -> Self {
        Self::xy(value, value)
    }
}

impl From<u16> for MasonryGutter {
    fn from(value: u16) -> Self {
        Self::xy(value, value)
    }
}

impl From<i32> for MasonryGutter {
    fn from(value: i32) -> Self {
        Self::xy(value, value)
    }
}

impl From<Responsive<f64>> for MasonryGutter {
    fn from(value: Responsive<f64>) -> Self {
        Self::xy(value, value)
    }
}

impl From<(f64, f64)> for MasonryGutter {
    fn from((horizontal, vertical): (f64, f64)) -> Self {
        Self::xy(horizontal, vertical)
    }
}

impl From<(u16, u16)> for MasonryGutter {
    fn from((horizontal, vertical): (u16, u16)) -> Self {
        Self::xy(horizontal, vertical)
    }
}

impl From<(i32, i32)> for MasonryGutter {
    fn from((horizontal, vertical): (i32, i32)) -> Self {
        Self::xy(horizontal, vertical)
    }
}

impl From<(Responsive<f64>, Responsive<f64>)> for MasonryGutter {
    fn from((horizontal, vertical): (Responsive<f64>, Responsive<f64>)) -> Self {
        Self::xy(horizontal, vertical)
    }
}

/// 瀑布流条目（对齐 antd `MasonryItemType`）。
///
/// `key` 用于稳定布局与 `on_layout_change` 回调；`height` 为显式固定高度（px），
/// 未设置时在渲染后通过预绘制边界自动测量内容高度；`column` 可手动指定列（从 0 开始）。
pub struct MasonryItem {
    key: Option<SharedString>,
    height: Option<f32>,
    column: Option<usize>,
    content: AnyElement,
}

impl MasonryItem {
    /// 使用自定义内容创建条目。
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            key: None,
            height: None,
            column: None,
            content: content.into_any_element(),
        }
    }

    /// 设置条目唯一 key（未设置时回退为索引字符串）。
    pub fn key(mut self, key: impl Into<SharedString>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// 设置固定高度（px）。省略时自动按内容高度测量。
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// 手动指定列索引（从 0 开始，超出列数时钳制到最后一列）。
    pub fn column(mut self, column: usize) -> Self {
        self.column = Some(column);
        self
    }
}

/// 布局完成后单个条目的排列信息。
#[derive(Debug, Clone, PartialEq)]
pub struct MasonryLayoutItem {
    pub key: SharedString,
    pub index: usize,
    pub column: usize,
    pub top: f32,
    pub height: f32,
}

/// 单个条目在瀑布流中的位置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MasonryPosition {
    pub column: usize,
    pub top: f32,
}

/// 对齐 antd `usePositions` 的列分配算法。
///
/// 逐个条目计算目标列：有手动列则使用手动列，否则选择当前累计高度最小的列
/// （并列时取最靠前的列）；返回每个条目的列与顶部偏移以及容器总高度。
pub fn compute_masonry_positions(
    items: &[(Option<usize>, f32)],
    columns: usize,
    vertical_gutter: f32,
) -> (Vec<MasonryPosition>, f32) {
    let columns = columns.max(1);
    let mut column_heights = vec![0.0f32; columns];
    let mut positions = Vec::with_capacity(items.len());

    for &(item_column, height) in items {
        let mut target_column = match item_column {
            Some(column) => column,
            None => {
                let mut min_index = 0;
                for index in 1..columns {
                    if column_heights[index] < column_heights[min_index] {
                        min_index = index;
                    }
                }
                min_index
            }
        };
        target_column = target_column.min(columns - 1);

        let top = column_heights[target_column];
        positions.push(MasonryPosition {
            column: target_column,
            top,
        });
        column_heights[target_column] += height + vertical_gutter;
    }

    let max_height = column_heights
        .into_iter()
        .fold(0.0f32, f32::max);
    let total_height = (max_height - vertical_gutter).max(0.);
    (positions, total_height)
}

type LayoutChangeCallback =
    Rc<dyn Fn(&[MasonryLayoutItem], &mut Window, &mut App) + 'static>;

/// 每个 Masonry 实例上一次测量到的自然内容高度。
#[derive(Default)]
struct MasonryMeasurements {
    instances: HashMap<usize, HashMap<SharedString, f32>>,
}

impl Global for MasonryMeasurements {}

/// 每个 Masonry 实例上一次上报的 `(key, column)` 布局快照。
#[derive(Default)]
struct MasonryLayoutStates {
    instances: HashMap<usize, Vec<(SharedString, usize)>>,
}

impl Global for MasonryLayoutStates {}

fn masonry_instance_id(caller: &'static Location<'static>, instance_key: Option<usize>) -> usize {
    let mut hasher = std::hash::DefaultHasher::new();
    caller.file().hash(&mut hasher);
    caller.line().hash(&mut hasher);
    caller.column().hash(&mut hasher);
    instance_key.hash(&mut hasher);
    hasher.finish() as usize
}

struct PreparedItem {
    key: SharedString,
    height: Option<f32>,
    column: Option<usize>,
    content: AnyElement,
    index: usize,
}

/// antd `Masonry` 瀑布流容器。
///
/// 用法：
/// ```ignore
/// Masonry::new()
///     .columns(4)
///     .gutter(16)
///     .items([
///         MasonryItem::new(card("1")).key("item-0").height(150.),
///         MasonryItem::new(card("2")).key("item-1").height(80.),
///     ])
///     .on_layout_change(move |layout, _, _| { /* ... */ })
/// ```
///
/// 响应式列数：
/// ```ignore
/// Masonry::new()
///     .columns(Responsive::new().xs(1).sm(2).md(3).lg(4))
///     .gutter(Responsive::new().xs(8.).sm(12.).md(16.))
///     .items(items)
/// ```
#[derive(IntoElement)]
pub struct Masonry {
    items: Vec<MasonryItem>,
    columns: MasonryColumns,
    gutter: MasonryGutter,
    fresh: bool,
    on_layout_change: Option<LayoutChangeCallback>,
    instance_key: Option<usize>,
    caller: &'static Location<'static>,
    theme: Option<Arc<GlobalToken>>,
    style: StyleRefinement,
}

impl Masonry {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            columns: MasonryColumns::default(),
            gutter: MasonryGutter::default(),
            fresh: false,
            on_layout_change: None,
            instance_key: None,
            caller: Location::caller(),
            theme: None,
            style: StyleRefinement::default(),
        }
    }

    /// 添加条目。
    pub fn item(mut self, item: MasonryItem) -> Self {
        self.items.push(item);
        self
    }

    /// `item` 的别名。
    pub fn child(self, item: MasonryItem) -> Self {
        self.item(item)
    }

    /// 批量设置条目。
    pub fn items(mut self, items: impl IntoIterator<Item = MasonryItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// 批量添加条目。
    pub fn children(mut self, items: impl IntoIterator<Item = MasonryItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// 列数（数字或响应式断点映射，默认 3）。
    pub fn columns(mut self, columns: impl Into<MasonryColumns>) -> Self {
        self.columns = columns.into();
        self
    }

    /// 条目间距（单个值同时作用于水平与垂直方向，也可传 `(horizontal, vertical)` 元组）。
    pub fn gutter(mut self, gutter: impl Into<MasonryGutter>) -> Self {
        self.gutter = gutter.into();
        self
    }

    /// 同时设置水平与垂直间距。
    pub fn gutter_xy(
        mut self,
        horizontal: impl Into<GutterValue>,
        vertical: impl Into<GutterValue>,
    ) -> Self {
        self.gutter = MasonryGutter::xy(horizontal, vertical);
        self
    }

    /// 对齐 antd `fresh`：持续监听子项尺寸变化。
    ///
    /// GPUI 中无显式高度的条目会在每次预绘制时测量内容尺寸，并在高度变化时刷新布局；
    /// 此开关保留用于与 antd API 对齐。
    pub fn fresh(mut self, fresh: bool) -> Self {
        self.fresh = fresh;
        self
    }

    /// 布局顺序 / 列分配变化时回调（对齐 antd `onLayoutChange`）。
    ///
    /// 回调参数包含每个条目的 `key`、`column` 以及当前 `top` / `height`。
    /// 仅在条目集合或其列分配变化时触发。
    pub fn on_layout_change(
        mut self,
        callback: impl Fn(&[MasonryLayoutItem], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_layout_change = Some(Rc::new(callback));
        self
    }

    /// 可选的实例标识：当多个 Masonry 由同一调用点（如同一个辅助函数）创建时用于区分内部状态。
    pub fn instance_key(mut self, key: impl Hash) -> Self {
        let mut hasher = std::hash::DefaultHasher::new();
        key.hash(&mut hasher);
        self.instance_key = Some(hasher.finish() as usize);
        self
    }

    /// 指定全局主题 token。
    pub fn theme(mut self, theme: Arc<GlobalToken>) -> Self {
        self.theme = Some(theme);
        self
    }
}

impl Default for Masonry {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Masonry {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Masonry {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Masonry {
            items,
            columns,
            gutter,
            fresh: _fresh,
            on_layout_change,
            instance_key,
            caller,
            theme,
            style,
        } = self;

        let token = theme.unwrap_or_else(|| theme::current(cx));
        let viewport_width = f32::from(window.viewport_size().width);
        let column_count = columns.resolve(viewport_width, &token);
        let (horizontal_gutter, vertical_gutter) = gutter.resolve(viewport_width, &token);
        let instance_id = masonry_instance_id(caller, instance_key);

        let cached_heights: HashMap<SharedString, f32> = cx
            .try_global::<MasonryMeasurements>()
            .and_then(|measurements| measurements.instances.get(&instance_id))
            .cloned()
            .unwrap_or_default();

        let prepared: Vec<PreparedItem> = items
            .into_iter()
            .enumerate()
            .map(|(index, item)| {
                let key = item
                    .key
                    .unwrap_or_else(|| SharedString::from(index.to_string()));
                PreparedItem {
                    key,
                    height: item.height,
                    column: item.column,
                    content: item.content,
                    index,
                }
            })
            .collect();

        // 解析用于列均衡的高度：显式高度优先；否则使用上一帧测量值，首次渲染使用估算高度。
        let resolved_heights: Vec<f32> = prepared
            .iter()
            .map(|item| {
                item.height
                    .or_else(|| cached_heights.get(&item.key).copied())
                    .unwrap_or(DEFAULT_ESTIMATED_HEIGHT)
            })
            .collect();

        let layout_input: Vec<(Option<usize>, f32)> = prepared
            .iter()
            .zip(resolved_heights.iter().copied())
            .map(|(item, height)| (item.column, height))
            .collect();
        let (positions, _total_height) =
            compute_masonry_positions(&layout_input, column_count, vertical_gutter);

        // 对齐 antd `onLayoutChange`：仅当条目集合或其列分配变化时触发。
        if let Some(callback) = on_layout_change {
            let snapshot: Vec<(SharedString, usize)> = prepared
                .iter()
                .zip(positions.iter())
                .map(|(item, position)| (item.key.clone(), position.column))
                .collect();
            let changed = cx
                .try_global::<MasonryLayoutStates>()
                .and_then(|states| states.instances.get(&instance_id))
                .map(|previous| previous != &snapshot)
                .unwrap_or(true);
            if changed {
                cx.default_global::<MasonryLayoutStates>()
                    .instances
                    .insert(instance_id, snapshot);
                let layout_items: Vec<MasonryLayoutItem> = prepared
                    .iter()
                    .zip(resolved_heights.iter().copied())
                    .zip(positions.iter().copied())
                    .map(|((item, height), position)| MasonryLayoutItem {
                        key: item.key.clone(),
                        index: item.index,
                        column: position.column,
                        top: position.top,
                        height,
                    })
                    .collect();
                window.defer(cx, move |window, cx| {
                    callback(&layout_items, window, cx);
                });
            }
        }

        // 按列分桶，保持原始条目顺序。
        let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); column_count];
        for (index, position) in positions.iter().enumerate() {
            buckets[position.column].push(index);
        }

        let mut slots: Vec<Option<PreparedItem>> = prepared.into_iter().map(Some).collect();
        let rendered_columns: Vec<AnyElement> = buckets
            .into_iter()
            .map(|indices| {
                let mut column = div().flex().flex_col().flex_1().min_w(px(0.));
                if vertical_gutter > 0. {
                    column = column.gap_y(px(vertical_gutter));
                }
                let children = indices.into_iter().map(|index| {
                    let item = slots[index].take().expect("masonry item slot already consumed");
                    let measure = item.height.is_none();
                    let mut element = div().w_full().min_w(px(0.));
                    if let Some(height) = item.height {
                        element = element.h(px(height));
                    }
                    if measure {
                        let key = item.key.clone();
                        element = element.on_children_prepainted(move |bounds, _window, cx| {
                            let Some(bounds) = bounds.first() else {
                                return;
                            };
                            let measured = f32::from(bounds.size.height);
                            if !measured.is_finite() || measured <= 0. {
                                return;
                            }
                            let previous = cx
                                .try_global::<MasonryMeasurements>()
                                .and_then(|measurements| measurements.instances.get(&instance_id))
                                .and_then(|heights| heights.get(&key).copied());
                            let changed = previous
                                .map(|old| (old - measured).abs() > 0.01)
                                .unwrap_or(true);
                            if changed {
                                cx.default_global::<MasonryMeasurements>()
                                    .instances
                                    .entry(instance_id)
                                    .or_default()
                                    .insert(key.clone(), measured);
                                cx.refresh_windows();
                            }
                        });
                    }
                    element.child(item.content).into_any_element()
                });
                column.children(children).into_any_element()
            })
            .collect();

        let mut root = div()
            .relative()
            .flex()
            .flex_row()
            .items_start()
            .w_full()
            .min_w(px(0.));
        if horizontal_gutter > 0. {
            root = root.gap_x(px(horizontal_gutter));
        }
        root.refine_style(&style).children(rendered_columns)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{Algorithm, ThemeConfig};

    #[test]
    fn positions_assign_to_shortest_columns() {
        let items = [
            (None, 150.),
            (None, 50.),
            (None, 90.),
            (None, 70.),
            (None, 110.),
        ];
        let (positions, total) = compute_masonry_positions(&items, 3, 16.);
        let columns: Vec<usize> = positions.iter().map(|p| p.column).collect();
        assert_eq!(columns, vec![0, 1, 2, 1, 2]);
        let tops: Vec<f32> = positions.iter().map(|p| p.top).collect();
        assert_eq!(tops, vec![0., 0., 0., 66., 106.]);
        // 第 0 列：150；第 1 列：50 + 16 + 70 = 136；第 2 列：90 + 16 + 110 = 216。
        assert_eq!(total, 216.);
    }

    #[test]
    fn positions_respect_manual_column_and_clamp() {
        let items = [(Some(1), 80.), (Some(9), 40.), (None, 30.)];
        let (positions, total) = compute_masonry_positions(&items, 2, 8.);
        assert_eq!(positions[0].column, 1);
        assert_eq!(positions[0].top, 0.);
        assert_eq!(positions[1].column, 1);
        assert_eq!(positions[1].top, 88.);
        // 第 0 列仍为空，自动分配选择第 0 列。
        assert_eq!(positions[2].column, 0);
        assert_eq!(positions[2].top, 0.);
        assert_eq!(total, 128.);
    }

    #[test]
    fn positions_handle_empty_and_single_column() {
        let (positions, total) = compute_masonry_positions(&[], 4, 16.);
        assert!(positions.is_empty());
        assert_eq!(total, 0.);

        let items = [(None, 50.), (None, 30.)];
        let (positions, total) = compute_masonry_positions(&items, 1, 10.);
        assert_eq!(positions[0].top, 0.);
        assert_eq!(positions[1].top, 60.);
        assert_eq!(total, 90.);
    }

    #[test]
    fn columns_resolve_fixed_and_responsive() {
        let config = ThemeConfig {
            algorithm: vec![Algorithm::Default],
            ..Default::default()
        };
        let token = GlobalToken::resolve(&config);
        assert_eq!(MasonryColumns::default().resolve(1280., &token), 3);
        assert_eq!(MasonryColumns::Fixed(0).resolve(1280., &token), 1);

        let responsive = MasonryColumns::from(
            Responsive::new()
                .xs(1usize)
                .sm(2)
                .md(3)
                .lg(4),
        );
        assert_eq!(responsive.resolve(400., &token), 1);
        assert_eq!(responsive.resolve(600., &token), 2);
        assert_eq!(responsive.resolve(800., &token), 3);
        assert_eq!(responsive.resolve(1000., &token), 4);
        assert_eq!(responsive.resolve(2000., &token), 4);

        let empty = MasonryColumns::from(Responsive::<usize>::new());
        assert_eq!(empty.resolve(1280., &token), 1);
    }

    #[test]
    fn gutter_defaults_to_both_axes_and_resolves_responsive() {
        let config = ThemeConfig::default();
        let token = GlobalToken::resolve(&config);
        assert_eq!(MasonryGutter::from(16).resolve(1280., &token), (16., 16.));
        assert_eq!(
            MasonryGutter::from((24i32, 8i32)).resolve(1280., &token),
            (24., 8.)
        );
        let responsive =
            MasonryGutter::from(Responsive::new().xs(8.).sm(12.).md(16.));
        assert_eq!(responsive.resolve(400., &token), (8., 8.));
        assert_eq!(responsive.resolve(600., &token), (12., 12.));
        assert_eq!(responsive.resolve(800., &token), (16., 16.));
    }
}
