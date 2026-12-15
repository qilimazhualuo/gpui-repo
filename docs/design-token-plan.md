# antd Design Token 实现方案（草案）

> 目标：在 `crates/antd` 复刻 antd v5 的 Design Token 体系（[定制主题](https://ant-design.antgroup.com/docs/react/customize-theme-cn)），
> 基于 gpui-kit（gpui-base 行为层）+ gpui-rsx，为后续逐个实现 antd 组件打地基。
> 本期只做 **Token 层**，不含组件实现。

## 1. 范围

**本期做：**

1. Token 数据结构：Seed Token → Map Token → Alias Token → Component Token 四层
2. 算法系统：`defaultAlgorithm` / `darkAlgorithm` / `compactAlgorithm`，可自由组合（链式生效）
3. 主题配置与合并语义（对齐 antd `ConfigProvider theme`）：token 覆盖、组件级覆盖、组件级算法
4. 色板生成算法（复刻 `@ant-design/colors` 的 10 阶梯度）
5. serde 互通：字段名 camelCase 对齐 antd，可导入/导出 antd 主题 JSON
6. 投影到 gpui-base `SemanticThemeTokens`（让 `cx.theme()` 可用），antd 组件自身直接消费 antd token
7. `apps/demo` 主题实验面板：算法切换、改 `colorPrimary`、色板可视化
8. 单元测试：以 antd 官方默认值为 golden fixture

**本期不做（后续再说）：**

- 组件本体（Button 等）的实现（只做 ButtonToken 一个组件 token 示例打通机制）
- 弹层的主题注入（Modal/Tooltip 等出现后实现，见 4.3）
- `cssVar`、`zeroRuntime`、`hashed` 这类 React 运行时概念（GPUI 无对应物）

> 嵌套局部主题（页面内同屏多主题，对应 React 嵌套 `ConfigProvider`）**本期做机制**，
> 见 4.3，demo 里做同屏双主题示例。

## 2. 核心架构

```
                    ThemeConfig（用户配置）
       ┌──────────────┬──────────────┬──────────────┐
       │ token 覆盖    │ algorithm    │ components   │
       │ (Patch)      │ [dark,compact]│ {Button:...} │
       └──────┬───────┴──────┬───────┴──────┬───────┘
              │              │              │
   ① seed = 默认 SeedToken ⊕ token 覆盖（覆盖同时喂给算法输入，与 antd 一致）
              │
   ② map  = algorithm 链依次派生：default(seed) → dark(seed, prev) → compact(seed, prev)
              │
   ③ alias = 由 map 派生（别名/特殊处理）
              │
   ④ 合并  = {seed..., map..., alias...} ⊕ token 覆盖（再次覆盖最终输出）
              │        └→ component tokens ⊕ components 覆盖（组件级 algorithm 可选）
              ▼
        GlobalToken（最终解析结果）
        ├── 组件消费（antd crate 内部）
        └── 投影 → gpui-base SemanticThemeTokens → cx.theme()
```

与 antd 的合并语义完全一致：`token` 覆盖**既是算法输入又是最终覆盖**（antd 内部
`merged = {...algorithm(seed), ...token}` 的行为）。

## 3. 数据结构设计

### 3.1 颜色类型

antd 颜色值是 CSS 串（`#1677ff`、`rgba(0,0,0,0.88)`、`transparent`），派生算法工作在
RGB/HSV 空间（TinyColor），所以**不直接用 `gpui::Hsla` 做存储**：

```rust
/// 与 antd 色值一一对应：sRGB + alpha，f32 精度（0..=1）
pub struct Rgba { pub r: f32, pub g: f32, pub b: f32, pub a: f32 }

impl Rgba {
    pub fn from_hex("#1677ff" | "#fff" | "#ffffffff") -> Self;
    pub fn parse("rgba(0,0,0,0.88)" | "transparent" | "#e6f4ff") -> Result<Self>;
    pub fn to_css(&self) -> String;        // 不透明→hex，含 alpha→rgba()，对齐 antd 输出
    pub fn alpha(self, a: f32) -> Self;    // getAlphaColor
    pub fn mix(self, other: Self, t: f32) -> Self;  // getSolidColor（RGB 线性混合）
    pub fn to_hsla(self) -> gpui::Hsla;    // 仅在投影到 gpui 时转换
    pub fn to_hsv(self) -> (h, s, v);      // 色板生成用
}
```

serde 序列化为 antd 风格 CSS 串（不透明 hex / 半透明 rgba），保证 JSON 与 antd 主题编辑器互通。

### 3.2 四层 Token 结构

```rust
/// 种子：所有设计意图的起源（≈ antd SeedToken，约 30 字段）
pub struct SeedToken {
    pub color_primary: Rgba,        // #1677ff
    pub color_success: Rgba,        // #52c41a
    pub color_warning: Rgba,        // #faad14
    pub color_error: Rgba,          // #ff4d4f
    pub color_info: Rgba,           // #1677ff
    pub color_link: Rgba,
    pub color_text_base: Rgba,      // #000
    pub color_bg_base: Rgba,        // #fff
    pub font_size: f32,             // 14
    pub border_radius: f32,         // 6
    pub control_height: f32,        // 32
    pub line_width: f32,            // 1
    pub line_type: LineType,        // solid
    pub motion: bool,
    pub motion_unit: f32,           // 0.1
    pub motion_base: f32,           // 0
    pub size_unit: f32,             // 4
    pub size_step: f32,             // 4（compact 下 2）
    pub wireframe: bool,
    pub focus_outline: bool,
    pub opacity_image: f32,
    pub z_index_base: u32,
    pub z_index_popup_base: u32,
    pub font_family: String,
    pub font_family_code: String,
    // 13 个预设色 blue/purple/cyan/... + motionEase* 曲线 + size_popup_arrow
}

/// 梯度：由 Seed 经算法派生（≈ antd MapToken，继承 Seed 字段）
pub struct MapToken {
    // —— 圆角梯度 ——
    pub border_radius_sm: f32,      // 4
    pub border_radius_lg: f32,      // 8
    pub border_radius_xs: f32,      // 2
    pub border_radius_outer: f32,   // 4
    // —— 背景梯度 ——
    pub color_bg_layout: Rgba,      // #f5f5f5
    pub color_bg_container: Rgba,   // #fff
    pub color_bg_elevated: Rgba,    // #fff
    pub color_bg_spotlight: Rgba,   // rgba(0,0,0,0.85)
    pub color_bg_mask: Rgba,        // rgba(0,0,0,0.45)
    pub color_bg_blur: Rgba,        // transparent
    pub color_bg_solid: Rgba,
    pub color_bg_solid_hover: Rgba,
    pub color_bg_solid_active: Rgba,
    // —— 文本梯度 ——
    pub color_text: Rgba,           // rgba(0,0,0,0.88)
    pub color_text_secondary: Rgba, // rgba(0,0,0,0.65)
    pub color_text_tertiary: Rgba,  // rgba(0,0,0,0.45)
    pub color_text_quaternary: Rgba,// rgba(0,0,0,0.25)
    // —— 填充/边框 ——
    pub color_fill: Rgba,           // rgba(0,0,0,0.15)
    pub color_fill_secondary / tertiary / quaternary,
    pub color_border: Rgba,         // #d9d9d9
    pub color_border_secondary: Rgba, // #f0f0f0
    pub color_border_disabled: Rgba,
    pub color_split: Rgba,          // rgba(5,5,5,0.06)
    // —— 六个状态色梯度（每组 Bg/BgHover/Border/BorderHover/Hover/Active/Text/TextHover/TextActive）——
    //   color_primary_*、color_success_*、color_warning_*、
    //   color_error_*、color_info_*、color_link_*
    // —— 尺寸/字号/行高梯度 ——
    pub control_height_sm/lg/xs: f32,
    pub font_size_sm/lg/xl: f32,
    pub font_size_heading1..5: f32,
    pub line_height / line_height_sm/lg / line_height_heading1..5: f32,
    pub size / size_xs..xxl / size_ms: f32,
    pub motion_duration_fast/mid/slow: String,
    pub line_width_bold: f32,
    pub color_white: Rgba,          // #fff（不随主题变）
}

/// 别名：Map 的语义重命名/特殊处理（≈ antd AliasToken，继承 Map 字段）
pub struct AliasToken {
    pub box_shadow / box_shadow_secondary / box_shadow_tertiary: Vec<BoxShadow>,
    pub color_fill_alter / color_fill_content / color_fill_content_hover,
    pub color_bg_container_disabled / color_bg_text_hover / color_bg_text_active,
    pub color_text_heading / description / label / disabled / placeholder / light_solid,
    pub color_icon / color_icon_hover,
    pub color_highlight,
    pub color_split（透明版）,
    pub color_error_outline / color_warning_outline / control_outline,
    pub control_outline_width / line_width_focus,
    pub control_item_bg_active / _hover / _active_hover / _active_disabled,
    pub control_padding_horizontal / _sm,
    pub control_interactive_size,
    pub color_error_affix / color_warning_affix,
    pub color_border_bg,
    pub font_weight_strong / font_size_icon,
    pub margin / margin_xs..xxl: f32,
    pub padding / padding_xs..xxl: f32,
    pub padding_content_horizontal / _vertical / _lg / _sm,
    pub opacity_loading: f32,
    pub link_decoration / link_hover_decoration / link_focus_decoration,
    pub screen_xs..xxxl（断点族）,
}
```

字段按 antd 文档全量收录（含 `screen*`、`motionEase*` 等数据型字段），Rust 用 snake_case，
serde `rename_all = "camelCase"`，JSON 与 antd 同名互通。

### 3.3 用户配置（覆盖）

```rust
/// 所有字段 Option，未设置的不动。对应 antd theme.token（类型上是 AliasToken 的部分覆盖）
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenPatch { /* 每个字段一个 Option<T> */ }

pub struct ThemeConfig {
    pub token: TokenPatch,
    pub algorithm: Vec<Algorithm>,        // 依次生效，默认 [Default]
    pub components: HashMap<ComponentId, ComponentTheme>,
    // motion: bool 并入 token（antd 同款）
}

pub struct ComponentTheme {
    pub patch: TokenPatch,                // 覆盖该组件消费的 alias/map token
    pub token: Box<dyn ComponentToken>,   // 组件自有 token（如 ButtonToken）
    pub algorithm: ComponentAlgorithm,    // None（默认，纯覆盖）| Inherit | Custom(Vec<Algorithm>)
}
```

### 3.4 算法

```rust
/// 对齐 antd: (token: SeedToken, mapToken?: MapToken) => MapToken
/// 链式：后一个算法拿到前一个的输出作为 mapToken
pub type Algorithm = fn(&SeedToken, Option<&MapToken>) -> MapToken;

pub fn default_algorithm(seed: &SeedToken, _: Option<&MapToken>) -> MapToken;  // 色板派生
pub fn dark_algorithm(seed: &SeedToken, prev: Option<&MapToken>) -> MapToken;  // 先走 default，再暗色映射
pub fn compact_algorithm(seed: &SeedToken, prev: Option<&MapToken>) -> MapToken; // 只压尺寸
```

派生算法复刻要点（对照 antd `components/theme/themes/*.ts`）：

- **色板**：复刻 `@ant-design/colors` `generate()` —— HSV 空间 10 阶梯度
  （hue 偏移 + saturation/lightness 双曲线），`colorPrimary-1..10`；
  `colorPrimaryBg = primary-1`、`colorPrimaryHover = primary-5` 等映射关系照搬
- **文本/背景梯度**：`getAlphaColor(colorTextBase, 0.88/0.65/0.45/0.25)`、
  `getSolidColor(colorBgBase, 0/2/4/6/15%)` 的黑白混合
- **dark**：`darkColorMap` 映射表（如 `colorBgLayout = mix(colorBgBase, 6%白)`、
  各 `*-6` ↔ `*-7` 的明暗翻转、text 反转为白系），在 default 结果上二次加工
- **compact**：`sizeStep: 4→2`、`controlHeight` 族收缩、`fontSize` 族微调，不动颜色

**精度说明**：antd 用 JS TinyColor 浮点运算，Rust 复刻会有 ±1/255 舍入差异。
以 antd 文档默认值表做 golden fixture，断言容差 ±2/255（视觉无差异），
不追求字节级一致——这是 JS→Rust 的固有差异，逐字节对齐成本极高且无视觉收益。

## 4. 与 gpui 的对接

### 4.1 投影到 gpui-base `SemanticThemeTokens`

antd 组件实现**直接读 antd token**（语义完整），同时把常用语义投影到 gpui-base，
让 `cx.theme()`、gpui-base 行为层（焦点、选区等）可用：

| gpui-base ColorTokens | antd token |
|---|---|
| `background` | `colorBgLayout` |
| `foreground` | `colorText` |
| `surface` / `surface_foreground` | `colorBgContainer` / `colorText` |
| `primary` / `primary_foreground` | `colorPrimary` / `colorTextLightSolid` |
| `secondary` / `secondary_foreground` | `colorFillSecondary` / `colorTextSecondary` |
| `muted` / `muted_foreground` | `colorFillTertiary` / `colorTextTertiary` |
| `accent` / `accent_foreground` | `colorPrimaryBg` / `colorPrimaryText` |
| `destructive` / `destructive_foreground` | `colorError` / `colorTextLightSolid` |
| `border` / `input` / `ring` | `colorBorder` / `colorBorder` / `controlOutline` |
| `selection` | `colorPrimaryBg`（半透明） |

| gpui-base 其他 | antd token |
|---|---|
| `radius.*` | `borderRadiusXS/SM/MD(=borderRadius)/LG/XL` |
| `spacing.*` | `paddingXS/SM/MD(=padding)/LG/XL/XXL` 族 |
| `typography.*` | `fontSizeSM/md(=fontSize)/LG/XL` + `lineHeight` 族 + `fontFamily` |
| `shadow.*` | `boxShadowTertiary/Secondary(=boxShadow)/boxShadow` |

入口：`AntTheme::install(cx)` / `AntTheme::update(cx, &config)`，
内部调 `gpui_kit::base::Theme::global_mut(cx).tokens = ...`。
（gpui-base 是"语义角色"模型，投影是**有损**的——这就是组件层直接读 antd token 的原因。）

### 4.3 局部主题（嵌套主题，同屏多主题）

对齐 antd 嵌套 `ConfigProvider`：子树主题 = 父主题继承 + 局部覆盖，未改变的 token 继承父层。
resolve 管线是纯数据合并，**任意层级嵌套天然支持**；关键是 GPUI 没有 React context，
主题到子树的下发需要自己做：

```rust
/// 构建期主题环境栈（thread-local），组件构建时取栈顶，缺省取全局
pub struct ThemeScope { theme: Arc<GlobalToken> }

// 用法（rsx）：
rsx! {
    <ThemeProvider theme={dark_config}>
        <Button label="暗色按钮" />     // ← 构建时读栈顶 = dark_config 解析结果
    </ThemeProvider>
}
```

机制要点：

1. **延迟构建**：子树内容用闭包 children / slot 传入（`.children(|| ...)`），
   在 `ThemeProvider` 构建子树期间压栈/出栈。注意 builder 链自底向上求值，
   eager 的 `.child(elem)` 会在进 scope 之前构造好子组件，拿不到作用域主题；
   gpui-rsx 的 `#[slot]` 若支持延迟求值则直接用，否则 builder API 提供闭包形式
2. **显式句柄（兜底）**：组件 props 带 `theme: Option<Arc<GlobalToken>>`，
   优先级：显式句柄 > 环境栈顶 > 全局。跨 entity 边界（有独立状态的组件）用这个
3. **弹层**：Modal/Tooltip/Popover 是新窗口/overlay，不在父元素树内，构建时
   拿不到栈——弹层创建时显式携带主题句柄（antd 里同样问题的解法是 `useModal`，
   我们的"弹层带句柄"是它的对应物）。弹层组件阶段实现
4. **gpui-base 投影只有一份全局**：作用域主题只影响 antd 组件消费的 token，
   不改 `cx.theme()`（行为层跟全局主题走）。antd 的 CSS 变量全局一份有类似限制

切换性能：resolve 是几百个字段的纯数据计算（微秒级），切换 = 重渲染受影响子树。

### 4.2 依赖接入（Step 0）

```toml
# 根 Cargo.toml
[workspace.dependencies]
gpui = { package = "gpui-kit", version = "=1.0.0" }
gpui-rsx = "0.15.0"      # 与 kit 1.0.0 配套，成对升级

# crates/antd —— 不依赖 gpui-rsx（核心用 builder API）
[dependencies]
gpui.workspace = true
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# apps/demo —— rsx 只用在实验层
[dependencies]
gpui.workspace = true
gpui-rsx.workspace = true
```

关键约束：

- **单引擎实例**：workspace 内所有 crate 共享同一个 gpui-kit（Cargo 自动保证），
  GPUI 类型跨 crate 传递才不会类型不匹配；`Cargo.lock` 提交进仓库
- **别名统一为 `gpui`**：gpui-rsx 展开的代码走 `gpui::` 路径，antd 里也用同名别名
- **rsx 版本配对只影响 demo**：升级 rsx/kit 时根 Cargo.toml 改一处，两边同步
- gpui-rsx 的宏依赖（proc-macro2/quote/syn）只进 demo 编译图，antd 下游无感知

## 5. 目录结构

> 组件实现采用 GPUI 生态惯例的 **builder API**（`Button::new("提交").primary()`），
> 与 gpui-component 写法一致；gpui-rsx 仅用于 `apps/demo` 实验界面。
> rsx 与 builder 可混用，之后若想在库内部局部引入 rsx 不影响公开 API。

```
crates/antd/src/
├── lib.rs
├── theme/
│   ├── mod.rs            # 对外 re-export
│   ├── color.rs          # Rgba：解析/序列化/混合/HSV/HSLA 转换
│   ├── palette.rs        # 10 阶色板生成（复刻 @ant-design/colors）
│   ├── seed.rs           # SeedToken + 默认值
│   ├── map.rs            # MapToken + 由 seed 派生的各梯度
│   ├── alias.rs          # AliasToken + 由 map 派生
│   ├── global.rs         # GlobalToken（三层扁平视图，最终解析结果）
│   ├── patch.rs          # TokenPatch（Option 字段覆盖）
│   ├── algorithm/
│   │   ├── mod.rs        # Algorithm 类型 + 链式组合
│   │   ├── default.rs
│   │   ├── dark.rs
│   │   └── compact.rs
│   ├── components/
│   │   ├── mod.rs        # ComponentToken trait + ComponentsConfig
│   │   └── button.rs     # ButtonToken 示例（打通机制用）
│   ├── config.rs         # ThemeConfig + resolve() 合并管线
│   └── provider.rs       # AntTheme：gpui 全局状态 + 投影 gpui-base
└── components/           # （后续）组件实现
```

## 6. 测试策略

1. **golden fixture**：antd 文档默认值表全部录入 `tests/fixtures/antd_default.json`，
   `resolve(ThemeConfig::default())` 输出逐字段比对（颜色容差 ±2/255）
2. **算法测试**：`dark`、`compact`、`[dark, compact]` 组合的关键字段断言
   （如 dark 下 `colorBgLayout` 比 `colorBgContainer` 暗、`colorText` 为白系）
3. **合并优先级**：`token` 覆盖 > 算法派生 > 默认值；组件级覆盖只影响该组件
4. **serde roundtrip**：JSON 导入导出等价；camelCase 字段名与 antd 对齐
5. **色板测试**：`generate(#1677ff)` 10 阶与 `@ant-design/colors` 产物容差比对

## 7. 实施步骤

| # | 内容 | 产出 |
|---|---|---|
| 0 | 接入 gpui-kit / gpui-rsx 依赖 | 编译通过 |
| 1 | `color.rs` + `palette.rs` 颜色基础设施 | 色板测试过 |
| 2 | Seed/Map/Alias 结构 + `default_algorithm` | golden 测试过 |
| 3 | `dark_algorithm` + `compact_algorithm` + 组合 | 算法测试过 |
| 4 | `ThemeConfig` 合并管线 + 组件 token 机制（Button 示例） | 合并测试过 |
| 5 | 投影 gpui-base + `AntTheme` provider + `ThemeScope` 局部主题机制 | `cx.theme()` 可读、嵌套主题可解析 |
| 6 | `apps/demo` 主题面板（算法切换/调色/色板可视化/同屏双主题，rsx 实现） | 可交互 demo |

## 8. 决策点

1. **数值精度**：容差 ±2/255、不追求与 antd 字节级一致 —— 可接受？
2. **字段全量收录**：`screen*`、`motionEase*` 等非视觉字段也照 antd 收进来
   （成本低、保证 JSON 互通），还是先只做视觉相关子集？
3. **命名**：Rust snake_case + serde camelCase（与 antd JSON 同名）—— 可接受？
4. **嵌套局部主题**：本期实现 `ThemeScope` 机制（环境栈 + 显式句柄）+ demo 同屏双主题，
   弹层的主题注入延后到组件阶段
5. **rsx 使用范围（已确认）**：核心库用 builder API，gpui-rsx 仅用于 `apps/demo`；
   全 workspace 锁定同一个 gpui-kit 实例（`Cargo.lock` 提交），别名统一为 `gpui` —— OK？
