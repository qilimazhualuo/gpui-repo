const { renderMarkdownHtml } = require("../tools/rust-hy-hover/lib/render");

const assertIncludes = (actualValue, expectedPart, caseName) => {
    if (!String(actualValue).includes(expectedPart)) {
        throw new Error(caseName + " 失败\n实际: " + actualValue + "\n缺少: " + expectedPart);
    }
};

const sampleMarkdown = [
    "A hash map implemented with quadratic probing.",
    "",
    "```rust",
    "use std::collections::HashMap;",
    "// Review some books.",
    "```",
    "",
    "- keeps insertion order",
    "",
    "See `HashMap` and [docs](https://doc.rust-lang.org)."
].join("\n");

const renderedHtml = renderMarkdownHtml(sampleMarkdown);
assertIncludes(renderedHtml, "<p>A hash map implemented with quadratic probing.</p>", "正文段落");
assertIncludes(renderedHtml, "<pre><code class=\"language-rust\">use std::collections::HashMap;\n// Review some books.</code></pre>", "代码块");
assertIncludes(renderedHtml, "<li>keeps insertion order</li>", "列表");
assertIncludes(renderedHtml, "<code>HashMap</code>", "行内代码");
assertIncludes(renderedHtml, "<a href=\"https://doc.rust-lang.org\">docs</a>", "链接");
assertIncludes(renderMarkdownHtml("<script>alert(1)</script>"), "&lt;script&gt;alert(1)&lt;/script&gt;", "转义");
console.log("render tests passed");
