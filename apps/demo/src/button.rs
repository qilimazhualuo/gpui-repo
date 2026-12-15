//! Button 按钮页：类型 / 危险 / 尺寸 / 禁用 / 加载 / 幽灵 / 局部主题。

use std::sync::Arc;

use antd::theme::{self, Algorithm, GlobalToken, Rgba, SeedTokenPatch, ThemeConfig, TokenPatch};
use antd::Button;
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::rsx;

use crate::{card, section_title};

/// 局部主题：紫色 primary + 紧凑（演示同屏多主题）。
fn scoped_token() -> Arc<GlobalToken> {
    let config = ThemeConfig {
        token: TokenPatch {
            seed: SeedTokenPatch {
                color_primary: Some(Rgba::parse("#722ed1").unwrap()),
                ..Default::default()
            },
            ..Default::default()
        },
        algorithm: vec![Algorithm::Compact],
        ..Default::default()
    };
    theme::resolve(&config)
}

pub fn page(token: &Arc<GlobalToken>) -> impl IntoElement {
    rsx! {
        <div class="flex flex-col gap-[24px] p-[32px]">
            <div class="flex flex-col gap-[8px]">
                <div class="text-[28px] font-bold">{"Button 按钮"}</div>
                <div class="text-[14px]">
                    {"按钮用于开启一个即时操作。本页示例对齐 antd 官方按钮文档，Design Token 由 crates/antd 的主题系统驱动。"}
                </div>
            </div>

            {section_title("按钮类型", "按钮有五种类型：主按钮、默认按钮、虚线按钮、文本按钮和链接按钮。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex gap-[12px]">
                        <Button("主要按钮") primary />
                        <Button("默认按钮") />
                        <Button("虚线按钮") dashed />
                        <Button("文本按钮") text />
                        <Button("链接按钮") link />
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}

            {section_title("危险按钮", "在主按钮、默认按钮等类型上追加 danger 属性。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex gap-[12px]">
                        <Button("主要按钮") primary danger />
                        <Button("默认按钮") danger />
                        <Button("虚线按钮") dashed danger />
                        <Button("文本按钮") text danger />
                        <Button("链接按钮") link danger />
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}

            {section_title("按钮尺寸", "按钮有大、中、小三种尺寸。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex gap-[12px] items-center">
                        <Button("大号按钮") large />
                        <Button("中号按钮") />
                        <Button("小号按钮") small />
                        <Button("大号主按钮") primary large />
                        <Button("小号主按钮") primary small />
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}

            {section_title("禁用状态", "按钮的不可用状态。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex gap-[12px]">
                        <Button("主要按钮") primary disabled />
                        <Button("默认按钮") disabled />
                        <Button("虚线按钮") dashed disabled />
                        <Button("文本按钮") text disabled />
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}

            {section_title("加载中状态", "点击按钮后进入加载状态。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex gap-[12px]">
                        <Button("主要按钮") primary loading />
                        <Button("默认按钮") loading />
                        <Button("小号按钮") small loading />
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}

            {section_title("幽灵按钮", "背景透明，常用在有色背景上。", token).into_any_element()}
            {card(
                rsx! {
                    <div
                        class="flex gap-[12px] p-[24px]"
                        bg={token.map.color_primary.to_hsla()}
                        rounded={px(token.seed.border_radius as f32)}
                    >
                        <Button("主要按钮") primary ghost />
                        <Button("默认按钮") ghost />
                        <Button("主要按钮") primary ghost danger />
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}

            {section_title("局部主题（嵌套主题）", "紫色主题 + 紧凑模式只作用于本区域，对应 antd 嵌套 ConfigProvider。", token).into_any_element()}
            {card(
                theme::scoped(scoped_token(), || {
                    let scoped = scoped_token();
                    rsx! {
                        <div class="flex gap-[12px] items-center">
                            <Button("紫色主按钮") primary />
                            <Button("紫色默认按钮") />
                            <Button("小号紫色按钮") primary small />
                            <div
                                class="flex items-center px-[12px]"
                                h={px(scoped.map.control_height as f32)}
                                rounded={px(scoped.seed.border_radius as f32)}
                                bg={scoped.map.color_primary_bg.to_hsla()}
                                text_color={scoped.map.color_primary_text.to_hsla()}
                            >
                                {"colorPrimary: #722ed1 · compact"}
                            </div>
                        </div>
                    }
                }).into_any_element(),
                token,
            ).into_any_element()}
        </div>
    }
}
