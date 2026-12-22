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
- `antd::Space` 间距组件与 demo 页面：
  - `crates/antd/src/components/space.rs`：对齐 antd Space API —— `orientation` / `direction` / `vertical` / `horizontal` / `set_vertical`、`size`（`SpaceSize` small / middle / medium / large / 自定义像素，支持 `[horizontal, vertical]` 双轴 `SpaceGap` 及 `size_xy`）、`align`（start / end / center / baseline / stretch；水平默认 center，垂直默认 stretch）、`wrap` / `nowrap` / `set_wrap`、`separator`（文本）/ `separator_with`（自定义元素工厂，逐项重复渲染）/ 旧版 `split` / `split_with`，并实现 GPUI `Styled` 支持容器样式覆盖与 `.theme(...)`。
  - 间距预设由全局 Token 派生：small = paddingXS、middle / medium = padding、large = paddingLG；每个子元素包裹为 item 容器，分隔符作为独立 flex 子项参与 gap 间距。
  - 已在 `crates/antd/src/components/mod.rs` 导出 `space` 模块，导出 `Space`、`SpaceOrientation`、`SpaceAlign`、`SpaceSize`、`SpaceGap`。
  - `apps/demo/src/space.rs`：基础用法 / 垂直间距 / 间距大小（交互切换 + 双轴换行）/ 对齐方式 / 自动换行 / 分隔符 / 行内换行间距（单列开关），已接入侧边栏与路由（page 9）。
- `antd::Splitter` 分隔面板组件与 demo 页面：
  - `crates/antd/src/components/splitter.rs`：对齐 antd Splitter API —— `Splitter`（`orientation` / `vertical`、`destroy_on_hidden`、`dragger_icon` / `dragger_icon_hidden`、`collapsible_icons`（start / end 自定义折叠图标）、`collapsible_motion`、`lazy`、`on_resize_start` / `on_resize` / `on_resize_end` / `on_collapse` / `on_dragger_double_click`、`instance_key`、支持 `Styled` 与 `theme` / `component_token`）、`SplitterPanel`（`size` / `default_size` / `min` / `max`（`SplitterSize::Px` / `Percent`）、`resizable`、`collapsible`（`SplitterPanelCollapsible` start / end / `show_collapsible_icon`）、`destroy_on_hidden`）。
  - 尺寸算法完整复刻 antd `autoPtgSizes` / `fitPtgSizes`：百分比归一化、min / max 约束、折叠面板保持 0、全定义但总和不等于 1 时缩放、restPtg < 0 缩放、无定义时贪心填充。
  - Resizable 判定复刻 antd `useResizable`：双方面板可拖拽、折叠 / 展开状态计算、`getShowCollapsibleIcon` 优先级（true > auto > false）。
  - 拖拽交互：鼠标按下缓存尺寸并设置 moving 状态，全局遮罩监听 move / up 事件，约束偏移按 min / max 限制，lazy 模式显示预览线。
  - 折叠逻辑复刻 antd `onCollapse`：直接折叠 / 展开（缓存恢复）/ 半偏移重新分配。
  - 容器尺寸通过 `on_children_prepainted` 测量，变化时刷新；状态存储在 `Global` HashMap 按实例 ID 索引。
  - 新增 `SplitterToken` / `SplitterTokenPatch` 组件 Token（`resizeSpinnerSize`、`splitBarDraggableSize`、`splitBarSize`、`splitTriggerSize`），接入 `ThemeConfig.components["Splitter"]` 与 `GlobalToken::splitter_token`，并支持单组件 `component_token` 覆盖；`apply_to` 处理 `splitBarDraggableSize ?? resizeSpinnerSize` 联动。
  - 已在 `crates/antd/src/components/mod.rs` 导出 `splitter` 模块，导出 `Splitter`、`SplitterPanel`、`SplitterSize`、`SplitterOrientation`、`SplitterPanelCollapsible`、`ShowCollapsibleIconMode`、`SplitterIconSlot`、`SplitterDraggerIcon`、`ResizableInfo`。
  - `apps/demo/src/splitter.rs`：基础用法 / 垂直分隔 / 尺寸约束 / 折叠（motion 开关）/ 受控模式（sizes + onResize + resizable 开关 + Reset）/ lazy 预览 / 重置（onDraggerDoubleClick）/ 嵌套分组 / 折叠图标（Auto / True / False 切换）/ 自定义样式与图标（组件 Token + draggerIcon + collapsible_icons）/ 边界调试，已接入侧边栏与路由（page 10）。
- `antd::Anchor` 锚点组件与 demo 页面：
  - `crates/antd/src/components/anchor.rs`：对齐 antd Anchor API —— `Anchor`（`items` / `item` / 旧版 `link` 写法、`direction` 垂直 / 水平及 `vertical` / `horizontal` 简写、`affix`、`showInkInFixed`、`replace`、`offsetTop`、`bounds`、`targetOffset`、`getContainer`（GPUI 中为滚动容器 `scroll_handle`）、`getCurrentAnchor`、`onChange`、`onClick`、`instance_key`、支持 `Styled` 与 `.theme(...)` / `.component_token(...)`）、`AnchorItem`（`key`、`href`、`title`、`target`、`replace`、单链接 `targetOffset`、嵌套 `children`，导出旧版别名 `AnchorLink`）与 `AnchorTarget`（GPUI 中包裹目标区域并指定 id，替代 DOM `id` 查询）。
  - 滚动定位：点击 `#target-id` 链接时按 `AnchorTarget` 最近一帧记录的窗口坐标计算目标偏移并调用 `ScrollHandle::set_offset`（优先级：单链接 `targetOffset` > Anchor `targetOffset` > `offsetTop` > 0），自动钳制到 `[-maxScroll, 0]` 区间。
  - 滚动高亮：完整复刻 antd `getInternalCurrentAnchor` 逻辑（仅考虑末尾 `#fragment` 链接，`top <= offsetTop + bounds` 中取 `top` 最大者，支持单链接 `targetOffset` 与 `getCurrentAnchor` 自定义展示高亮）；通过绘制期 `ScrollEvent` 监听与 `AnchorTarget` 预绘制测量实现滚动时自动更新，`onChange` 仅在展示高亮变化时触发并回传原始链接。
  - 视觉：垂直方向左侧轨道 + 活动项 ink 指示条、嵌套链接递增缩进；水平方向底部轨道 + 底部活动指示条；ink 在 `affix = false && showInkInFixed = false` 时隐藏。
  - 新增 `AnchorToken` / `AnchorTokenPatch` 组件 Token（`linkPaddingBlock`、`linkPaddingInlineStart`），接入 `ThemeConfig.components["Anchor"]` 与 `GlobalToken::anchor_token`，并支持单组件 `component_token` 覆盖。
  - 已在 `crates/antd/src/components/mod.rs` 导出 `anchor` 模块，导出 `Anchor`、`AnchorItem`、`AnchorLink`、`AnchorTarget`、`AnchorDirection`、`AnchorLinkInfo`、`AnchorClickEvent`。
  - `apps/demo/src/anchor.rs`：基础用法 / 静态位置（affix / showInkInFixed）/ 水平锚点 / 监听锚点变化（嵌套 children + onChange）/ 点击事件（onClick）/ 固定偏移（targetOffset + 模拟固定头部）/ 每个链接独立偏移 / 自定义高亮（getCurrentAnchor 切换）/ 组件 Token，已接入侧边栏与路由（page 11）。
- `antd::Breadcrumb` 面包屑组件与 demo 页面：
  - `crates/antd/src/components/breadcrumb.rs`：对齐 antd Breadcrumb API —— `Breadcrumb`（`items` / `item` / `child`、旧版 `routes` 别名、`separator` / `separator_kind` / `separator_with` 自定义元素工厂、`params` / `param` 参数、`dropdown_icon_with` 菜单箭头工厂、`instance_key`、支持 `Styled` 与 `.theme(...)` / `.component_token(...)`）、`BreadcrumbItem`（`key`、文本 / 自定义元素 `title`、`icon`、`href`、`path`、旧版 `breadcrumbName`、`on_click`、`menu` / `menu_item`、`BreadcrumbItem::separator()` / `separator_text` / `separator_element` 分隔符项）、`BreadcrumbMenuItem` / `BreadcrumbMenu`（`label` / `label_element`、`href`、`disabled`、`on_click`）。
  - 标题与路径复刻 antd：`params` 将标题文本中的 `:param` 替换为参数值（`getBreadcrumbName`）；`path` 去前导 `/` 并替换参数后按前置路径拼接为 `#/users/1` 形式 href，继续支持直接 `href`。
  - 分隔符：普通条目后渲染全局分隔符（空字符串不渲染）；`type = separator` 条目渲染自身分隔符内容，未提供时使用默认 `/`（对齐 antd `Breadcrumb.Separator`）。
  - 下拉菜单：设置 `menu` 的条目通过 GPUI `Popover` 实现点击展开菜单面板，展示 `DownOutlined`（或自定义 `dropdown_icon_with`），菜单项支持禁用与点击回调并自动收起；无菜单条目可点击并通过 `on_click` 回调。
  - 视觉：字体颜色 / 链接颜色与悬浮态 / 最后一项颜色 / 分隔符颜色与间距、条目图标字号均取自 `BreadcrumbToken`；链接悬浮背景使用 `colorBgTextHover`，圆角使用 `borderRadiusSM`，图标与标题间距使用 `marginXXS`。
  - 新增 `BreadcrumbToken` / `BreadcrumbTokenPatch` 组件 Token（`itemColor`、`iconFontSize`、`linkColor`、`linkHoverColor`、`lastItemColor`、`separatorMargin`、`separatorColor`），接入 `ThemeConfig.components["Breadcrumb"]` 与 `GlobalToken::breadcrumb_token`，并支持单组件 `component_token` 覆盖。
  - 已在 `crates/antd/src/components/mod.rs` 导出 `breadcrumb` 模块，导出 `Breadcrumb`、`BreadcrumbItem`、`BreadcrumbItemType`、`BreadcrumbTitle`、`BreadcrumbSeparator`、`BreadcrumbMenu`、`BreadcrumbMenuItem`。
  - `apps/demo/src/breadcrumb.rs`：基础用法（含 onClick 回调记录）/ 带图标（HomeOutlined / UserOutlined / DashboardOutlined）/ 分隔符（文本 + separator_with 自定义元素）/ 分隔符组件（type = separator）/ 带参数（params 文本替换 + path 路径拼接）/ 带下拉菜单（Popover 菜单 + 菜单项回调）/ 组件 Token，已接入侧边栏与路由（page 12）。
- `antd::Dropdown` 下拉菜单组件与 demo 页面：
  - `crates/antd/src/components/dropdown.rs`：对齐 antd Dropdown / Dropdown.Button API —— `Dropdown`（`items` / `item` / `menu` / `with_items`、`placement` 12 种弹出方位、`arrow` 与 `arrow_point_at_center`、`trigger` / `triggers`（Click / Hover / ContextMenu 可组合）、受控 `open` 与非受控 `default_open`、`on_open_change(event)`（`open` + `source`: Trigger / Menu）、`disabled`、`destroy_on_hidden`、`theme` / `component_token`、`instance_key`、`child` / `trigger_element` / `trigger_with`、支持 `Styled`）、`DropdownMenuItem`（文本 / 自定义元素标签、`icon`、`extra` / `extra_element`、`danger`、`disabled`、`selected`、`divider`、`group`、嵌套 `children` 子菜单、`on_click`）、`DropdownMenu`、`DropdownPlacement`、`DropdownTrigger`、`DropdownOpenSource`、`DropdownOpenChangeEvent` 与 `DropdownButton`（复用 Button，支持 loading / danger / 尺寸 / 变体 / on_click 转发）。
  - 实现基于 `gpui::base::Popover`：关闭即不渲染内容；hover 触发带 100ms 延迟关闭与 generation 防抖，确保指针从触发元素移入菜单面板不误关闭；点击菜单项后关闭并回调 `onOpenChange(source = menu)`；子菜单通过嵌套 Popover 在右侧展开并支持多级路径。
  - 视觉：面板使用 `colorBgElevated` / `colorBorderSecondary` / `borderRadiusLG` / `boxShadowSecondary`，纵向内边距取 `DropdownToken.padding_block`；菜单项支持 `controlItemBgHover` 悬浮态、选中态 `colorPrimaryBg` / `colorPrimaryText`、危险项 `colorErrorText` / `colorErrorTextHover`、禁用项 `colorTextDisabled`；箭头按 placement 方位对齐并支持指向中心。
  - 新增 `DropdownToken` / `DropdownTokenPatch` 组件 Token（`paddingBlock`、`zIndexPopup`，默认 `5` / `seed.zIndexPopupBase + 50`），接入 `ThemeConfig.components["Dropdown"]` 与 `GlobalToken::dropdown_token`，并支持单组件 `component_token` 覆盖。
  - 已在 `crates/antd/src/components/mod.rs` 导出 `dropdown` 模块；`crates/antd/src/components/button.rs` 补充 `Button::size(ButtonSize)` 供 DropdownButton 尺寸转发。
  - `crates/antd/src/components/dropdown.rs` 单元测试：placement→GPUI Anchor 映射、箭头方位与对齐、Dropdown 默认值与 builder、菜单项 / 菜单转换、实例 ID 稳定性、DropdownButton 配置转发、Dropdown Token 默认 / patch / serde、左右两侧 Top / Bottom 对齐内边距、子菜单路径前缀判定、阴影转换（10 项）。
  - `apps/demo/src/dropdown.rs`：基础用法 / 弹出位置（12 方位）/ 箭头 / 触发方式（click / hover / contextMenu）/ 点击事件（onOpenChange 记录）/ 菜单项状态（danger / disabled / divider / extra）/ 图标与自定义内容 / 多级子菜单 / 分组 / 可选中 / 受控 open / DropdownButton（含 loading / danger）/ 组件 Token，已接入侧边栏与路由（`dropdown`）。
- Demo 页面布局/侧边栏/主题切换基础结构；侧边栏按 antd 官网「组件总览」分为通用 / 布局 / 导航 / 数据录入 / 数据展示 / 反馈 / 其他，列出完整组件清单（见 `apps/demo/src/catalog.rs`），未实现组件点击后显示 TODO 占位页（`apps/demo/src/todo.rs`）。当前已有实现页面：Button、FloatButton、Icon、Typography、Divider、Flex、Grid、Layout、Masonry、Space、Splitter、Anchor、Breadcrumb、Dropdown。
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
- [x] `cargo test -p antd space`
- [x] `cargo test -p antd splitter`
- [x] `cargo test -p antd anchor`
- [x] `cargo test -p antd breadcrumb`
- [x] `cargo test -p antd dropdown`
- [x] Typography 页面已接入侧边栏与路由
- [x] Divider 页面已接入侧边栏与路由
- [x] Flex 页面已接入侧边栏与路由
- [x] Grid 页面已接入侧边栏与路由
- [x] Layout 页面已接入侧边栏与路由
- [x] Masonry 页面已接入侧边栏与路由
- [x] Space 页面已接入侧边栏与路由
- [x] Splitter 页面已接入侧边栏与路由
- [x] Anchor 页面已接入侧边栏与路由
- [x] Breadcrumb 页面已接入侧边栏与路由
- [x] Dropdown 页面已接入侧边栏与路由
- [ ] 运行 demo，检查 Typography / Divider / Flex / Grid / Layout / Masonry / Space / Splitter / Anchor / Breadcrumb / Dropdown 页面在亮色/暗色/紧凑主题下的显示
