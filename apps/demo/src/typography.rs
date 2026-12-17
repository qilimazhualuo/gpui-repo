//! Typography 排版页：基础排版 / 标题 / 文本样式（简化壳子版）。

use std::sync::Arc;

use antd::theme::GlobalToken;
use antd::{Blockquote, Link, Paragraph, Pre, Text, Title, Typography};
use gpui::prelude::*;
use gpui::*;
use gpui_rsx::rsx;

use crate::{card, section_title};

pub fn page(token: &Arc<GlobalToken>) -> impl IntoElement {
    let t = token.clone();
    let text = t.map.color_text.to_hsla();

    let block_content = "AntV 是蚂蚁集团全新一代数据可视化解决方案，致力于提供一套简单方便、专业可靠、不限可能的数据可视化最佳实践。得益于丰富的业务场景和用户需求挑战，AntV 经历多年积累与不断打磨，已支撑整个阿里集团内外 20000+ 业务系统，通过了日均千万级 UV 产品的严苛考验。";

    rsx! {
        <div class="flex flex-col gap-[24px] p-[32px] w-full">
            <div class="flex flex-col gap-[8px]">
                <div class="text-[28px] font-bold">{"Typography 排版"}</div>
                <div class="text-[14px]">
                    {"排版组件简化版：直接渲染文本，Title 按 h1–h5 提供更大更粗的字号。"}
                </div>
            </div>

            {section_title("基础排版", "Typography 容器 + Title / Paragraph / Text / Link / Blockquote / Pre。", token).into_any_element()}
            {card(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        Typography::new()
                            .theme(token.clone())
                            .child(Title::new("Introduction"))
                            .child(Paragraph::new(
                                "In the process of internal desktop applications development, many different design specs and implementations would be involved, which might cause designers and developers difficulties and duplication and reduce the efficiency of development."
                            ))
                            .child(
                                Paragraph::new("After massive project practice and summaries, Ant Design, a design language for background applications, is refined by Ant UED Team, which aims to ")
                                    .child(Text::new("uniform the user interface specs for internal background projects, lower the unnecessary cost of design differences and implementation and liberate the resources of design and front-end development").strong())
                                    .child(Text::new("."))
                            )
                            .child(Title::new("Guidelines and Resources").level(2))
                            .child(
                                Paragraph::new("We supply a series of design principles, practical patterns and high quality design resources (")
                                    .child(Text::new("Sketch").code())
                                    .child(Text::new(" and "))
                                    .child(Text::new("Axure").code())
                                    .child(Text::new("), to help people create their product prototypes beautifully and efficiently."))
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child(Link::new("Principles").href("https://ant.design/docs/spec/proximity"))
                                    .child(Link::new("Patterns").href("https://ant.design/docs/spec/overview"))
                                    .child(Link::new("Resource Download").href("https://ant.design/docs/resources"))
                            )
                            .child(
                                Paragraph::new("Press ")
                                    .child(Text::new("Esc").keyboard())
                                    .child(Text::new(" to exit..."))
                            )
                            .child(Blockquote::new(block_content))
                            .child(Pre::new(block_content))
                            .child(Title::new("介绍").level(2))
                            .child(Paragraph::new(
                                "蚂蚁的企业级产品是一个庞大且复杂的体系。这类产品不仅量级巨大且功能复杂，而且变动和并发频繁，常常需要设计与开发能够快速的做出响应。同时这类产品中有存在很多类似的页面以及组件，可以通过抽象得到一些稳定且高复用性的内容。"
                            ))
                            .child(
                                Paragraph::new("基于")
                                    .child(Text::new("『确定』和『自然』").mark())
                                    .child(Text::new("的设计价值观，通过模块化的解决方案，让设计者专注于"))
                                    .child(Text::new("更好的用户体验").strong())
                                    .child(Text::new("。"))
                            ),
                    )
                    .into_any_element(),
                token,
            ).into_any_element()}

            {section_title("标题", "h1–h5，字号递减、默认加粗。", token).into_any_element()}
            {card(
                div()
                    .flex()
                    .flex_col()
                    .text_color(text)
                    .child(Title::new("h1. Ant Design").level(1).m_0())
                    .child(Title::new("h2. Ant Design").level(2).m_0())
                    .child(Title::new("h3. Ant Design").level(3).m_0())
                    .child(Title::new("h4. Ant Design").level(4).m_0())
                    .child(Title::new("h5. Ant Design").level(5).m_0())
                    .into_any_element(),
                token,
            ).into_any_element()}

            {section_title("文本样式", "语义色、禁用态与内联样式。", token).into_any_element()}
            {card(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .text_color(text)
                    .child(Text::new("Ant Design (default)"))
                    .child(Text::new("Ant Design (secondary)").secondary())
                    .child(Text::new("Ant Design (success)").success())
                    .child(Text::new("Ant Design (warning)").warning())
                    .child(Text::new("Ant Design (danger)").danger())
                    .child(Text::new("Ant Design (disabled)").disabled())
                    .child(Text::new("Ant Design (mark)").mark())
                    .child(Text::new("Ant Design (code)").code())
                    .child(Text::new("Ant Design (keyboard)").keyboard())
                    .child(Text::new("Ant Design (underline)").underline())
                    .child(Text::new("Ant Design (delete)").delete())
                    .child(Text::new("Ant Design (strong)").strong())
                    .child(Text::new("Ant Design (italic)").italic())
                    .child(Link::new("Ant Design (Link)").href("https://ant.design"))
                    .into_any_element(),
                token,
            ).into_any_element()}
        </div>
    }
}
