# TODO

## 当前进度

已完成：

- `crates/antd-icons`：antd 图标组件库（848 个图标资源），以及 demo 的 Icon 页面。
- `antd::Button` 组件与 demo 页面（对齐 antd 官方 13 个示例 + 局部主题示例）。
- `antd::FloatButton` 组件与 demo 页面。
- `antd::Divider` 组件与 demo 页面：
  - `crates/antd/src/components/divider.rs`：水平 / 垂直分割线，支持带文字、左/中/右对齐、`orientation_margin`、`dashed`、`plain`。
  - 已在 `crates/antd/src/components/mod.rs` 导出 `divider` 模块。
  - `apps/demo/src/divider.rs`：水平分割线 / 带文字的分割线 / 虚线分割线 / 垂直分割线，已接入侧边栏与路由（page 4）。
- Demo 页面布局/侧边栏/主题切换基础结构；当前可用页面：0 Button、1 FloatButton、2 Icon、3 Typography、4 Divider。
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
- [x] Typography 页面已接入侧边栏与路由
- [x] Divider 页面已接入侧边栏与路由
- [ ] 运行 demo，检查 Typography / Divider 页面在亮色/暗色/紧凑主题下的显示
