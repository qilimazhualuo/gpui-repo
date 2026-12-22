//! 最终解析结果与合并管线（对齐 antd `useToken` 的合并语义）。

use serde::{Deserialize, Serialize};

use super::algorithm::{self, Algorithm};
use super::component_token::{
    AnchorToken, AnchorTokenPatch, BreadcrumbToken, BreadcrumbTokenPatch, ButtonToken,
    ButtonTokenPatch, DividerToken, DividerTokenPatch, DropdownToken, DropdownTokenPatch,
    FloatButtonToken, LayoutToken, LayoutTokenPatch, MenuToken, MenuTokenPatch, PaginationToken,
    PaginationTokenPatch, SplitterToken, SplitterTokenPatch, TypographyToken, TypographyTokenPatch,
};
use super::token::{AliasToken, MapToken, SeedToken, TokenPatch};

/// 主题配置（对应 antd `ConfigProvider theme`）。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ThemeConfig {
    /// token 覆盖：同时喂给算法输入（seed 部分）并覆盖最终输出（map/alias 部分）。
    pub token: TokenPatch,
    /// 算法链，依次生效；空 = `[Default]`。
    pub algorithm: Vec<Algorithm>,
    /// 组件级配置（key = 组件名，如 "Button"）。
    pub components: std::collections::HashMap<String, ComponentTheme>,
    /// 是否继承上层主题（局部主题用）。
    #[serde(default = "default_true")]
    pub inherit: bool,
}

fn default_true() -> bool {
    true
}

impl ThemeConfig {
    pub fn light() -> Self {
        Self::default()
    }

    pub fn dark() -> Self {
        Self {
            algorithm: vec![Algorithm::Dark],
            ..Self::default()
        }
    }

    pub fn compact() -> Self {
        Self {
            algorithm: vec![Algorithm::Compact],
            ..Self::default()
        }
    }
}

/// 组件级主题：覆盖该组件消费的 token + 组件自有 token。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ComponentTheme {
    /// 覆盖该组件消费的 alias/map token。
    pub patch: TokenPatch,
    /// Button 的组件 token 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button: Option<ButtonTokenPatch>,
    /// FloatButton 的组件 token 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub float_button: Option<super::component_token::FloatButtonTokenPatch>,
    /// Typography 的组件 token 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub typography: Option<TypographyTokenPatch>,
    /// Divider 的组件 token 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub divider: Option<DividerTokenPatch>,
    /// Anchor 的组件 token 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<AnchorTokenPatch>,
    /// Breadcrumb 的组件 token 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breadcrumb: Option<BreadcrumbTokenPatch>,
    /// Dropdown 的组件 token 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dropdown: Option<DropdownTokenPatch>,
    /// Menu 的组件 token 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub menu: Option<MenuTokenPatch>,
    /// Pagination 的组件 token 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pagination: Option<PaginationTokenPatch>,
    /// Layout 的组件 token 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<LayoutTokenPatch>,
    /// Splitter 的组件 token 覆盖。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub splitter: Option<SplitterTokenPatch>,
    /// 组件级算法（antd 默认不派生，纯覆盖）。
    pub algorithm: ComponentAlgorithm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ComponentAlgorithm {
    /// 默认：不派生，仅覆盖。
    #[default]
    None,
    /// 继承全局算法链。
    Inherit,
}

/// 解析后的完整主题（三层 + 有效值）。
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalToken {
    pub seed: SeedToken,
    pub map: MapToken,
    pub alias: AliasToken,
}

impl GlobalToken {
    /// 合并管线（antd 语义）：
    /// 1. seed = 默认种子 ⊕ token 覆盖（seed 部分）
    /// 2. map = 算法链(seed) ⊕ token 覆盖（map 部分）
    /// 3. alias = 派生(map) ⊕ token 覆盖（alias 部分）
    pub fn resolve(config: &ThemeConfig) -> Self {
        let mut seed = SeedToken::default();
        config.token.seed.apply(&mut seed);
        let mut map = algorithm::run(&config.algorithm, &seed);
        config.token.map.apply_derived(&mut map);
        let mut alias = AliasToken::derive(&seed, &map);
        config.token.alias.apply(&mut alias);
        Self { seed, map, alias }
    }

    /// 应用组件级 patch 后的全局 token（组件级 algorithm=Inherit 时使用）。
    fn with_patch(&self, config: &ThemeConfig, component: &ComponentTheme) -> GlobalToken {
        let mut scoped = GlobalToken {
            seed: self.seed.clone(),
            map: self.map.clone(),
            alias: self.alias.clone(),
        };
        component.patch.seed.apply(&mut scoped.seed);
        let mut map = algorithm::run(&config.algorithm, &scoped.seed);
        component.patch.map.apply_derived(&mut map);
        let mut alias = AliasToken::derive(&scoped.seed, &map);
        component.patch.alias.apply(&mut alias);
        scoped.map = map;
        scoped.alias = alias;
        scoped
    }

    /// 解析 Button 的组件 token（组件级覆盖 > 派生值）。
    pub fn button_token(&self, config: &ThemeConfig) -> ButtonToken {
        let component = config.components.get("Button");
        let scoped = component
            .filter(|c| c.algorithm == ComponentAlgorithm::Inherit)
            .map(|c| self.with_patch(config, c));
        let mut derived = ButtonToken::derive(scoped.as_ref().unwrap_or(self));
        if let Some(patch) = component.and_then(|c| c.button.as_ref()) {
            patch.apply(&mut derived);
        }
        derived
    }

    /// 解析 FloatButton 的组件 token（组件级覆盖 > 派生值）。
    pub fn float_button_token(&self, config: &ThemeConfig) -> FloatButtonToken {
        let component = config.components.get("FloatButton");
        let scoped = component
            .filter(|c| c.algorithm == ComponentAlgorithm::Inherit)
            .map(|c| self.with_patch(config, c));
        let mut derived = FloatButtonToken::derive(scoped.as_ref().unwrap_or(self));
        if let Some(patch) = component.and_then(|c| c.float_button.as_ref()) {
            patch.apply(&mut derived);
        }
        derived
    }

    /// 解析 Typography 的组件 token（组件级覆盖 > 派生值）。
    pub fn typography_token(&self, config: &ThemeConfig) -> TypographyToken {
        let component = config.components.get("Typography");
        let scoped = component
            .filter(|c| c.algorithm == ComponentAlgorithm::Inherit)
            .map(|c| self.with_patch(config, c));
        let mut derived = TypographyToken::derive(scoped.as_ref().unwrap_or(self));
        if let Some(patch) = component.and_then(|c| c.typography.as_ref()) {
            patch.apply(&mut derived);
        }
        derived
    }

    /// 解析 Divider 的组件 token（组件级覆盖 > 派生值）。
    pub fn divider_token(&self, config: &ThemeConfig) -> DividerToken {
        let component = config.components.get("Divider");
        let scoped = component
            .filter(|c| c.algorithm == ComponentAlgorithm::Inherit)
            .map(|c| self.with_patch(config, c));
        let mut derived = DividerToken::derive(scoped.as_ref().unwrap_or(self));
        if let Some(patch) = component.and_then(|c| c.divider.as_ref()) {
            patch.apply(&mut derived);
        }
        derived
    }

    /// 解析 Anchor 的组件 token（组件级覆盖 > 派生值）。
    pub fn anchor_token(&self, config: &ThemeConfig) -> AnchorToken {
        let component = config.components.get("Anchor");
        let scoped = component
            .filter(|c| c.algorithm == ComponentAlgorithm::Inherit)
            .map(|c| self.with_patch(config, c));
        let mut derived = AnchorToken::derive(scoped.as_ref().unwrap_or(self));
        if let Some(patch) = component.and_then(|c| c.anchor.as_ref()) {
            patch.apply(&mut derived);
        }
        derived
    }

    /// 解析 Breadcrumb 的组件 token（组件级覆盖 > 派生值）。
    pub fn breadcrumb_token(&self, config: &ThemeConfig) -> BreadcrumbToken {
        let component = config.components.get("Breadcrumb");
        let scoped = component
            .filter(|c| c.algorithm == ComponentAlgorithm::Inherit)
            .map(|c| self.with_patch(config, c));
        let mut derived = BreadcrumbToken::derive(scoped.as_ref().unwrap_or(self));
        if let Some(patch) = component.and_then(|c| c.breadcrumb.as_ref()) {
            patch.apply(&mut derived);
        }
        derived
    }

    /// 解析 Dropdown 的组件 token（组件级覆盖 > 派生值）。
    pub fn dropdown_token(&self, config: &ThemeConfig) -> DropdownToken {
        let component = config.components.get("Dropdown");
        let scoped = component
            .filter(|c| c.algorithm == ComponentAlgorithm::Inherit)
            .map(|c| self.with_patch(config, c));
        let mut derived = DropdownToken::derive(scoped.as_ref().unwrap_or(self));
        if let Some(patch) = component.and_then(|c| c.dropdown.as_ref()) {
            patch.apply(&mut derived);
        }
        derived
    }

    /// 解析 Menu 的组件 token（组件级覆盖 > 派生值）。
    pub fn menu_token(&self, config: &ThemeConfig) -> MenuToken {
        let component = config.components.get("Menu");
        let scoped = component
            .filter(|c| c.algorithm == ComponentAlgorithm::Inherit)
            .map(|c| self.with_patch(config, c));
        let mut derived = MenuToken::derive(scoped.as_ref().unwrap_or(self));
        if let Some(patch) = component.and_then(|c| c.menu.as_ref()) {
            patch.apply(&mut derived);
        }
        derived
    }

    /// 解析 Pagination 的组件 token（组件级覆盖 > 派生值）。
    pub fn pagination_token(&self, config: &ThemeConfig) -> PaginationToken {
        let component = config.components.get("Pagination");
        let scoped = component
            .filter(|c| c.algorithm == ComponentAlgorithm::Inherit)
            .map(|c| self.with_patch(config, c));
        let mut derived = PaginationToken::derive(scoped.as_ref().unwrap_or(self));
        if let Some(patch) = component.and_then(|c| c.pagination.as_ref()) {
            patch.apply(&mut derived);
        }
        derived
    }

    /// 解析 Layout 的组件 token（组件级覆盖 > 派生值）。
    pub fn layout_token(&self, config: &ThemeConfig) -> LayoutToken {
        let component = config.components.get("Layout");
        let scoped = component
            .filter(|c| c.algorithm == ComponentAlgorithm::Inherit)
            .map(|c| self.with_patch(config, c));
        let mut derived = LayoutToken::derive(scoped.as_ref().unwrap_or(self));
        if let Some(patch) = component.and_then(|c| c.layout.as_ref()) {
            patch.apply(&mut derived);
        }
        derived
    }

    /// 解析 Splitter 的组件 token（组件级覆盖 > 派生值）。
    pub fn splitter_token(&self, config: &ThemeConfig) -> SplitterToken {
        let component = config.components.get("Splitter");
        let scoped = component
            .filter(|c| c.algorithm == ComponentAlgorithm::Inherit)
            .map(|c| self.with_patch(config, c));
        let mut derived = SplitterToken::derive(scoped.as_ref().unwrap_or(self));
        if let Some(patch) = component.and_then(|c| c.splitter.as_ref()) {
            patch.apply_to(&mut derived);
        }
        derived
    }
}
