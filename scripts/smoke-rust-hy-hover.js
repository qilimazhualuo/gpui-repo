const fs = require("fs");
const os = require("os");
const path = require("path");
const { LocalHyRuntime } = require("../tools/rust-hy-hover/lib/runtime");
const { HyTranslator } = require("../tools/rust-hy-hover/lib/translate");
const { translateMarkdown } = require("../tools/rust-hy-hover/lib/markdown");

const smokeDirectory = path.join(os.tmpdir(), "rust-hy-hover-smoke");
fs.mkdirSync(smokeDirectory, { recursive: true });

const runtimeManager = new LocalHyRuntime(smokeDirectory);
const translator = new HyTranslator(path.join(smokeDirectory, "cache"));

const sampleMarkdown = [
    "A hash map implemented with quadratic probing and SIMD lookup.",
    "",
    "```",
    "use std::collections::HashMap;",
    "// Review some books.",
    "let mut book_reviews = HashMap::new();",
    "```"
].join("\n");

const runSmoke = async () => {
    await runtimeManager.prepare((progressInfo) => {
        if (typeof progressInfo === "string") {
            console.log(progressInfo);
            return;
        }
        console.log((progressInfo.percent || 0).toFixed(0) + "% " + (progressInfo.message || ""));
    }, 99);
    const translatedMarkdown = await translateMarkdown(sampleMarkdown, (plainText) => {
        return translator.translatePlain(plainText, runtimeManager.getServerPort());
    });
    console.log("----- translated -----");
    console.log(translatedMarkdown);
    runtimeManager.stopServer();
    if (!/[\u4e00-\u9fff]/.test(translatedMarkdown)) {
        throw new Error("译文里没有中文");
    }
};

runSmoke().catch((smokeError) => {
    runtimeManager.stopServer();
    console.error(smokeError);
    process.exit(1);
});
