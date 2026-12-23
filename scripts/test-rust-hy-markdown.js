const { parseSlashComment, splitMarkdownBlocks, translateMarkdown } = require("../tools/rust-hy-hover/lib/markdown");

const assertEqual = (actualValue, expectedValue, caseName) => {
    if (actualValue !== expectedValue) {
        throw new Error(caseName + " 失败\n实际: " + actualValue + "\n期望: " + expectedValue);
    }
};

const runTests = async () => {
    const fullLineComment = parseSlashComment("// Review some books.");
    assertEqual(fullLineComment.commentText, "Review some books.", "整行注释");

    const trailingComment = parseSlashComment("let url = \"https://example.com\"; // keep slash in string");
    assertEqual(trailingComment.commentText, "keep slash in string", "行尾注释");

    const sampleMarkdown = [
        "A hash map implemented with quadratic probing.",
        "",
        "```",
        "use std::collections::HashMap;",
        "",
        "// Type inference lets us omit an explicit type signature (which",
        "let mut book_reviews = HashMap::new();",
        "// Review some books.",
        "```",
        ""
    ].join("\n");

    const blockList = splitMarkdownBlocks(sampleMarkdown);
    assertEqual(String(blockList.length), "3", "分段数量");
    assertEqual(blockList[1].kind, "code", "代码块类型");

    const dictionary = {
        "A hash map implemented with quadratic probing.": "用二次探测实现的哈希表。",
        "Type inference lets us omit an explicit type signature (which": "类型推断让我们可以省略显式类型签名（",
        "Review some books.": "查看一些书籍。"
    };
    const translatePlain = async (sourceText) => {
        const trimmedText = sourceText.trim();
        if (dictionary[trimmedText]) {
            return sourceText.replace(trimmedText, dictionary[trimmedText]);
        }
        return sourceText;
    };
    const progressEvents = [];
    const translatedMarkdown = await translateMarkdown(sampleMarkdown, translatePlain, (doneCount, totalCount) => {
        progressEvents.push(doneCount + "/" + totalCount);
    });
    if (progressEvents.length < 2) {
        throw new Error("翻译进度没有回调");
    }
    if (progressEvents[progressEvents.length - 1].split("/")[0] !== progressEvents[progressEvents.length - 1].split("/")[1]) {
        throw new Error("翻译进度没有走完");
    }
    if (!translatedMarkdown.includes("用二次探测实现的哈希表。")) {
        throw new Error("正文没有翻译");
    }
    if (!translatedMarkdown.includes("// 查看一些书籍。")) {
        throw new Error("代码注释没有翻译");
    }
    if (!translatedMarkdown.includes("let mut book_reviews = HashMap::new();")) {
        throw new Error("代码本身被改坏了");
    }
    if (!translatedMarkdown.includes("用二次探测实现的哈希表。\n")) {
        throw new Error("正文和代码块之间的换行丢了");
    }
    console.log("markdown tests passed");
};

runTests().catch((testError) => {
    console.error(testError);
    process.exit(1);
});
