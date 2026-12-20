# TODO

## 当前进度

已完成：

- `crates/antd-icons`：antd 图标组件库（848 个图标资源），以及 demo 的 Icon 页面。
- `antd::Button` 组件与 demo 页面（对齐 antd 官方 13 个示例 + 局部主题示例）。
- `antd::FloatButton` 组件与 demo 页面。
- `antd::Divider` 组件与 demo 页面：
  - `crates/antd/src/components/divider.rs`：对齐 antd Divider API —— 水平 / 垂直（`orientation` / `vertical`）、标题位置（`titlePlacement` start / center / end 及 left / right 旧别名）、`orientation_margin`、`size`（small / medium / large）、`plain`、`variant`（solid / dashed / dotted）与 `dashed` 简写。
  - 新增 `DividerToken` / `DividerTokenPatch` 组件 Token（`textPaddingInline`、`orientationMargin`、`verticalMarginInline`），接入 `ThemeConfig.components["Divider"]` 与 `GlobalToken::divider_token`，并支持单组件 `component_token` 覆盖。
  - 虚线 / 点线通过 GPUI `canvas` 绘制，支持水平与垂直轨道。
  - 已在 `crates/antd/src/components/mod.rs` 导出 `divider` 模块。
  - `apps/demo/src/divider.rs`：水平分割线 / 带文字的分割线 / 间距大小 / 正文样式 / 垂直分割线 / 变体 / 组件 Token 示例，已接入侧边栏与路由（page 4）。
- `antd::Flex` 组件与 demo 页面：
  - `crates/antd/src/components/flex.rs`：对齐 antd Flex API —— `orientation` / `vertical` / `horizontal`、`justify`、`align`、`wrap` / `wrap_mode`、`gap`（small / medium / large / 自定义像素）、`flex_1` / `flex_auto` / `flex_none` / `flex_grow` / `flex_shrink` / `flex_basis`，并实现 GPUI `Styled`，支持 `w_full` / `h` / `p` / `bg` / `border` 等容器样式覆盖。
  - `gap` 预设由全局 Token 派生：small = paddingXS、medium / middle = padding、large = paddingLG。
  - 已在 `crates/antd/src/components/mod.rs` 导出 `flex` 模块。
  - `apps/demo/src/flex.rs`：基础用法（方向切换）/ 对齐方式（justify、align 切换）/ 间距（预设 + 自定义切换）/ 自动换行 / 组合布局，已接入侧边栏与路由（page 5）。
- `antd::Row` / `antd::Col`（Grid 栅格布局）组件与 demo 页面：
  - `crates/antd/src/components/grid.rs`：对齐 antd 24 栅格系统 —— `Row`（`gutter` 水平 / 垂直 / 响应式、`justify`、`align`、`wrap` / `no_wrap`、支持 `Styled` 与主题）与 `Col`（`span`、`offset`、`push` / `pull`、`order`、`flex` 及 `ColFlex`、`xs`~`xxxl` 响应式 `ColSize`、支持 `Styled` 与主题，`span=0` 隐藏）。
  - 水平 gutter 按 antd 原理由 Row 负外边距 + Col 内边距实现，垂直 gutter 使用 row-gap；GPUI 无 CSS `order` 属性，Row 渲染时按解析后的 order 稳定排序。
  - 暴露 `Breakpoint`、`Screens`、`Responsive<T>`、`Gutter` / `GutterValue`、`RowJustify`、`RowAlign`、`ColFlex`、`ColSize` 等类型，断点阈值来自主题 `screen_*_min` / `screen_xs_max` token。
  - 已在 `crates/antd/src/components/mod.rs` 导出 `grid` 模块。
  - `apps/demo/src/grid.rs`：基础栅格 / 栅格间隔 / 列偏移 / 栅格排序（push/pull）/ 排版（justify）/ 对齐方式（top/middle/bottom/stretch）/ 栅格顺序（order 及响应式）/ Flex 填充 / 响应式布局（实时显示当前视口断点），已接入侧边栏与路由（page 6）。
- `antd::Layout`（Layout / Header / Sider / Content / Footer）组件与 demo 页面：
  - `crates/antd/src/components/layout.rs`：对齐 antd Layout API —— `Layout`（`hasSider`、`flex-direction: column / row`、`flex: auto`、`min-height: 0`）、`LayoutHeader`（高度 / 内外边距 / 行高 / 颜色 / 背景）、`LayoutFooter`、`LayoutContent`；`LayoutSider` 支持 `theme`（dark / light，默认 dark）、`width`（默认 200，支持数字 px 与 `"25%"` 百分比）、`collapsedWidth`（默认 80，设置为 0 时显示零宽特殊触发器）、`collapsible`、`collapsed` / `defaultCollapsed`、`trigger`（默认箭头 / 自定义元素 / `hide_trigger` 隐藏）、`reverseArrow`、`breakpoint`、`on_breakpoint(broken)`（首次渲染及跨断点时触发，配合 `is_below_breakpoint` 辅助函数）、`on_collapse(event)`（`clickTrigger` / `responsive`；跨断点且当前折叠态与断点不一致时自动以 `responsive` 触发）。
  - 新增 `LayoutToken` / `LayoutTokenPatch` 组件 Token（`bodyBg`、`headerBg`、`headerHeight`、`headerPadding`、`headerColor`、`footerBg`、`footerPadding`、`siderBg`、`triggerBg`、`triggerColor`、`triggerHeight`、`zeroTriggerWidth/Height`、`lightSiderBg`、`lightTriggerBg`、`lightTriggerColor`），接入 `ThemeConfig.components["Layout"]` 与 `GlobalToken::layout_token`，并支持单组件 `component_token` 覆盖。
  - `LayoutHeader` / `LayoutFooter` / `LayoutContent` / `LayoutSider` 均支持 `Styled` 与 `.theme(...)`（Sider 的 `.theme(...)` 用于深浅色主题，全局主题句柄为 `.global_theme(...)`）。
  - 已在 `crates/antd/src/components/mod.rs` 导出 `layout` 模块，导出 `Layout`、`LayoutHeader`、`LayoutFooter`、`LayoutContent`、`LayoutSider`、`SiderTheme`、`SiderTrigger`、`SiderWidth`、`CollapseType`、`SiderCollapseEvent`。
  - `apps/demo/src/layout.rs`：基础结构 / 顶部布局 / 顶部-侧边布局 / 顶部-侧边布局-2 / 侧边栏（受控折叠）/ 自定义触发器 / 折叠覆盖（collapsedWidth = 0）/ 响应式布局（breakpoint = lg，跨断点时由 Sider 的 onBreakpoint / onCollapse responsive 回调驱动状态）/ 组件 Token 示例，已接入侧边栏与路由（page 7）。
- `antd::Masonry` 瀑布流组件与 demo 页面：
  - `crates/antd/src/components/masonry.rs`：对齐 antd Masonry API —— `Masonry`（`columns` 固定列数 / 响应式 `Responsive<usize>`，`gutter` 单值同时作用于水平与垂直 / `(horizontal, vertical)` 元组 / 响应式，`items` / `item` / `children`，`on_layout_change` 仅在条目集合或列分配变化时触发，`fresh` 兼容开关，`instance_key` 区分同调用点多实例，支持 `Styled` 与 `theme`）、`MasonryItem`（`key`、`height` 显式高度、`column` 手动指定列、任意内容元素）。
  - 布局算法 `compute_masonry_positions` 对齐 antd `usePositions`：最短列优先（并列取最靠前列）、手动列钳制到最后一列、返回每个条目 `(column, top)` 与总高度；渲染使用等宽 flex 列 + 列内纵向排列，列间距与条目间距分别由 gutter horizontal / vertical 控制。
  - 无显式高度的条目通过 GPUI `on_children_prepainted` 测量内容边界高度，写入全局测量缓存并在尺寸变化时刷新，实现自然高度自适应与 `fresh` 持续更新语义。
  - 导出 `Masonry`、`MasonryItem`、`MasonryColumns`、`MasonryGutter`、`MasonryLayoutItem`、`MasonryPosition`、`compute_masonry_positions`。
  - `apps/demo/src/masonry.rs`：基础用法 / 响应式列数与间距（实时显示当前视口、断点、列数与间距）/ 图片卡片 / 动态更新（删除、Add Item、onLayoutChange 回写 column）/ 持续更新（点击改变自然高度触发重新排布）/ 自定义样式（根容器 Styled + 卡片主题色），已接入侧边栏与路由（page 8）。
- Demo 页面布局/侧边栏/主题切换基础结构；当前可用页面：0 Button、1 FloatButton、2 Icon、3 Typography、4 Divider、5 Flex、6 Grid、7 Layout、8 Masonry。
- Typography 主题 token 管线：
  - `crates/antd/src/theme/component_token.rs`：`TypographyToken`、`TypographyTokenPatch`
  - `crates/antd/src/theme/global.rs`：`ComponentTheme.typography`、`GlobalToken::typography_token`
  - `crates/antd/src/theme/mod.rs`：已导出 `TypographyToken` / `TypographyTokenPatch`
- Typography 简化实现与 demo：
  - `crates/antd/src/components/typography.rs`：壳子直接渲染文本；`Typography` / `Paragraph` / `Text` / `Link` / `Blockquote` / `Pre` 支持基础样式与构造器；`Title` 按 h1–h5 使用对应字号/行高并加粗。
  - 已在 `crates/antd/src/components/mod.rs` 导出 `typography` 模块。
  - `apps/demo/src/typography.rs`：基础排版 / 标题 / 文本样式三个示例区，已接入侧边栏与路由（page 3）。

## 暂不实现（Typography 完整能力）

当前 Typography 仅保留简化壳子，以下 antd 完整能力暂不实现：

- [ ] copyable（复制、成功态反馈、tooltip、位置）
- [ ] editable（触发方式、输入框/文本域、确认、maxLength、autoSize）
- [ ] ellipsis（单行/多行省略、后缀、展开/收起、受控状态、中间省略）
- [ ] shimmer
- [ ] Typography 完整 Demo 示例（copyable / editable / ellipsis / shimmer 等）

## 验证

- [x] `cargo check -p antd`
- [x] `cargo check -p demo`
- [x] `cargo check --workspace`
- [x] `cargo build -p demo`
- [x] `cargo test -p antd layout`
- [x] `cargo test -p antd masonry`
- [x] Typography 页面已接入侧边栏与路由
- [x] Divider 页面已接入侧边栏与路由
- [x] Flex 页面已接入侧边栏与路由
- [x] Grid 页面已接入侧边栏与路由
- [x] Layout 页面已接入侧边栏与路由
- [x] Masonry 页面已接入侧边栏与路由
- [ ] 运行 demo，检查 Typography / Divider / Flex / Grid / Layout / Masonry 页面在亮色/暗色/紧凑主题下的显示
