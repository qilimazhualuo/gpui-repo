//! FloatButton 浮动按钮页：类型与形状 / 带文字 / 菜单模式。

use std::sync::Arc;

use antd::theme::GlobalToken;
use antd::{FloatButton, FloatButtonGroup, FloatButtonShape};
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::rsx;

use crate::{card, section_title};

pub fn page(token: &Arc<GlobalToken>) -> impl IntoElement {
    rsx! {
        <div class="flex flex-col gap-[24px] p-[32px] w-full">
            <div class="flex flex-col gap-[8px]">
                <div class="text-[28px] font-bold">{"FloatButton 浮动按钮"}</div>
                <div class="text-[14px]">
                    {"浮动按钮。窗口内容区右下角常驻一个返回顶部的浮动按钮（fixed），下方为嵌入布局的示例。"}
                </div>
            </div>

            {section_title("类型与形状", "浮动按钮有默认和主色两种类型、圆形和方形两种形状。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex gap-[16px] items-center">
                        <FloatButton("？") pure />
                        <FloatButton("↑") primary pure />
                        <FloatButton("？") pure square />
                        <FloatButton("↑") primary pure square />
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}

            {section_title("带文字的", "带描述文字的浮动按钮。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex gap-[16px] items-center">
                        <FloatButton("↑") primary pure description="顶部" />
                        <FloatButton("？") pure description="帮助" />
                        <FloatButton("★") primary pure square description="收藏" />
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}

            {section_title("菜单模式", "带弹出菜单的浮动按钮，展示一组操作。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex gap-[16px] items-start">
                        {FloatButtonGroup::new([
                            FloatButton::new("＋"),
                            FloatButton::new("✎"),
                            FloatButton::new("☁"),
                        ]).pure().into_any_element()}
                        {FloatButtonGroup::new([
                            FloatButton::new("＋"),
                            FloatButton::new("✎"),
                            FloatButton::new("☁"),
                        ]).shape(FloatButtonShape::Square).pure().into_any_element()}
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}

            {section_title("返回顶部", "滚动页面后，点击右下角的浮动按钮返回顶部。", token).into_any_element()}
            {card(
                rsx! {
                    <div class="flex flex-col gap-[8px]">
                        <div class="text-[14px]">
                            {"右下角的 ↑ 按钮为常驻浮动按钮（fixed 定位），点击可回到页面顶部。"}
                        </div>
                        <div class="text-[14px]">
                            {"滚动页面试试右侧的 antd 风格滚动条（悬停显示、可拖拽）。"}
                        </div>
                    </div>
                }.into_any_element(),
                token,
            ).into_any_element()}
        </div>
    }
}
