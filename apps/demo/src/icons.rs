//! Icon 图标页：移植自 @ant-design/icons 的 antd-icons 组件演示。

use std::sync::Arc;

use antd::theme::GlobalToken;
use antd_icons::{
    CheckCircleFilled, CloseOutlined, HeartFilled, HomeOutlined, Icon, IconTheme,
    LoadingOutlined, SearchOutlined, SettingOutlined, SmileTwoTone, StarOutlined, UserOutlined,
};
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::rsx;

use crate::{card, section_title};

pub fn page(token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let text = t.map.color_text.to_hsla();
    let secondary = t.map.color_text_secondary.to_hsla();
    let primary = t.map.color_primary.to_hsla();
    let success = t.map.color_success.to_hsla();
    let warning = t.map.color_warning.to_hsla();
    let error = t.map.color_error.to_hsla();

    rsx! {
        <div class="flex flex-col gap-[24px] p-[32px] w-full">
            <div class="flex flex-col gap-[8px]">
                <div class="text-[28px] font-bold">{"Icon 图标"}</div>
                <div class="text-[14px]">
                    {"语义化的矢量图标。封装自 @ant-design/icons-svg，用法对齐 @ant-design/icons：按图标名导入组件，如 SearchOutlined::new()，默认 1em 并继承文字颜色。"}
                </div>
            </div>

            {section_title("基础用法", "直接作为组件使用，或通过 new() 链式配置。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex gap-[20px] items-center" text_color={text}>
                        {HomeOutlined.into_any_element()}
                        {SearchOutlined.into_any_element()}
                        {UserOutlined.into_any_element()}
                        {SettingOutlined.into_any_element()}
                        {StarOutlined.into_any_element()}
                        {HeartFilled.into_any_element()}
                        {SmileTwoTone.into_any_element()}
                        {CheckCircleFilled.into_any_element()}
                        {CloseOutlined.into_any_element()}
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}

            {section_title("图标尺寸", "默认 1em，可以通过 size 设置像素尺寸。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex gap-[24px] items-center" text_color={text}>
                        {SearchOutlined::new().size(px(12.))}
                        {SearchOutlined::new().size(px(16.))}
                        {SearchOutlined::new().size(px(24.))}
                        {SearchOutlined::new().size(px(32.))}
                        {SmileTwoTone::new().size(px(24.)).text_color(primary)}
                        {SmileTwoTone::new().size(px(32.)).text_color(success)}
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}

            {section_title("自定义颜色", "通过 text_color 设置图标颜色，或使用 antd 语义色 token。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex gap-[20px] items-center">
                        {CheckCircleFilled::new().size(px(24.)).text_color(success)}
                        {SearchOutlined::new().size(px(24.)).text_color(primary)}
                        {StarOutlined::new().size(px(24.)).text_color(warning)}
                        {CloseOutlined::new().size(px(24.)).text_color(error)}
                        {UserOutlined::new().size(px(24.)).text_color(secondary)}
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}

            {section_title("旋转与动画", "对应 antd 的 rotate 与 spin 属性。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex gap-[24px] items-center" text_color={text}>
                        {HomeOutlined::new().size(px(24.)).rotate(45.)}
                        {SearchOutlined::new().size(px(24.)).rotate(90.)}
                        {LoadingOutlined::new().size(px(24.)).text_color(primary).spin(true)}
                        {LoadingOutlined::new().size(px(24.)).text_color(secondary).spin(true)}
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}

            {section_title("按名称查找", "也可以按 antd 图标名（kebab-case）和主题动态查找。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex gap-[20px] items-center" text_color={text}>
                        {Icon::find("search", IconTheme::Outlined).unwrap().size(px(24.))}
                        {Icon::find("smile", IconTheme::TwoTone).unwrap().size(px(24.)).text_color(primary)}
                        {Icon::find("heart", IconTheme::Filled).unwrap().size(px(24.)).text_color(error)}
                        {Icon::find("loading", IconTheme::Outlined).unwrap().size(px(24.)).spin(true)}
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}
        </div>
    }
}
