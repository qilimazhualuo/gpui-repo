const FENCE_PATTERN = /```([^\n`]*)\n([\s\S]*?)```/g;

const parseSlashComment = (sourceLine) => {
    const fullLineMatch = sourceLine.match(/^(\s*\/\/\/?\s?)([\s\S]*)$/);
    if (fullLineMatch) {
        return {
            prefix: fullLineMatch[1],
            commentText: fullLineMatch[2],
            suffix: ""
        };
    }
    let inSingleQuote = false;
    let inDoubleQuote = false;
    let escapedChar = false;
    for (let charIndex = 0; charIndex < sourceLine.length - 1; charIndex += 1) {
        const currentChar = sourceLine[charIndex];
        if (escapedChar) {
            escapedChar = false;
            continue;
        }
        if (currentChar === "\\") {
            escapedChar = true;
            continue;
        }
        if (!inDoubleQuote && currentChar === "'") {
            inSingleQuote = !inSingleQuote;
            continue;
        }
        if (!inSingleQuote && currentChar === "\"") {
            inDoubleQuote = !inDoubleQuote;
            continue;
        }
        if (!inSingleQuote && !inDoubleQuote && currentChar === "/" && sourceLine[charIndex + 1] === "/") {
            const rawComment = sourceLine.slice(charIndex + 2);
            const leadingSpace = (rawComment.match(/^\s*/) || [""])[0];
            return {
                prefix: sourceLine.slice(0, charIndex + 2) + leadingSpace,
                commentText: rawComment.slice(leadingSpace.length),
                suffix: ""
            };
        }
    }
    return null;
};

const protectInlineCode = (sourceText) => {
    const inlineCodeList = [];
    const protectedText = sourceText.replace(/`[^`]+`/g, (matchedCode) => {
        const placeholder = "⟦CODE" + inlineCodeList.length + "⟧";
        inlineCodeList.push(matchedCode);
        return placeholder;
    });
    return { protectedText, inlineCodeList };
};

const restoreInlineCode = (translatedText, inlineCodeList) => {
    let restoredText = translatedText;
    inlineCodeList.forEach((matchedCode, codeIndex) => {
        restoredText = restoredText.replace("⟦CODE" + codeIndex + "⟧", matchedCode);
        restoredText = restoredText.replace("[CODE" + codeIndex + "]", matchedCode);
    });
    return restoredText;
};

const shouldSkipTranslate = (sourceText) => {
    const trimmedText = sourceText.trim();
    if (!trimmedText) {
        return true;
    }
    if (/^[\w:.<>,\s*&'"-]+$/.test(trimmedText) && !/[A-Za-z]{4,}/.test(trimmedText)) {
        return true;
    }
    return false;
};

const splitMarkdownBlocks = (markdownText) => {
    const blockList = [];
    let lastIndex = 0;
    const fenceMatcher = new RegExp(FENCE_PATTERN);
    let fenceMatch = fenceMatcher.exec(markdownText);
    while (fenceMatch) {
        if (fenceMatch.index > lastIndex) {
            blockList.push({
                kind: "prose",
                text: markdownText.slice(lastIndex, fenceMatch.index)
            });
        }
        blockList.push({
            kind: "code",
            language: fenceMatch[1] || "",
            text: fenceMatch[2]
        });
        lastIndex = fenceMatch.index + fenceMatch[0].length;
        fenceMatch = fenceMatcher.exec(markdownText);
    }
    if (lastIndex < markdownText.length) {
        blockList.push({
            kind: "prose",
            text: markdownText.slice(lastIndex)
        });
    }
    return blockList;
};

const countTranslateJobs = (markdownText) => {
    const blockList = splitMarkdownBlocks(markdownText);
    let jobCount = 0;
    for (const blockItem of blockList) {
        if (blockItem.kind === "prose") {
            const coreText = blockItem.text.trim();
            if (!coreText) {
                continue;
            }
            const { protectedText } = protectInlineCode(coreText);
            if (!shouldSkipTranslate(protectedText)) {
                jobCount += 1;
            }
            continue;
        }
        const sourceLines = blockItem.text.split("\n");
        for (const sourceLine of sourceLines) {
            const parsedComment = parseSlashComment(sourceLine);
            if (parsedComment && parsedComment.commentText.trim()) {
                jobCount += 1;
            }
        }
    }
    return jobCount;
};

const translateMarkdown = async (markdownText, translatePlain, onProgress) => {
    const blockList = splitMarkdownBlocks(markdownText);
    const jobTotal = countTranslateJobs(markdownText);
    let jobDone = 0;
    const reportJob = () => {
        if (onProgress) {
            onProgress(jobDone, jobTotal);
        }
    };
    reportJob();
    const outputParts = [];
    for (const blockItem of blockList) {
        if (blockItem.kind === "prose") {
            const leadingSpace = (blockItem.text.match(/^\s*/) || [""])[0];
            const trailingSpace = (blockItem.text.match(/\s*$/) || [""])[0];
            const coreText = blockItem.text.trim();
            if (!coreText) {
                outputParts.push(blockItem.text);
                continue;
            }
            const { protectedText, inlineCodeList } = protectInlineCode(coreText);
            if (shouldSkipTranslate(protectedText)) {
                outputParts.push(blockItem.text);
                continue;
            }
            const translatedProse = await translatePlain(protectedText);
            jobDone += 1;
            reportJob();
            outputParts.push(leadingSpace + restoreInlineCode(translatedProse, inlineCodeList) + trailingSpace);
            continue;
        }
        const sourceLines = blockItem.text.split("\n");
        const translatedLines = [];
        for (const sourceLine of sourceLines) {
            const parsedComment = parseSlashComment(sourceLine);
            if (!parsedComment || !parsedComment.commentText.trim()) {
                translatedLines.push(sourceLine);
                continue;
            }
            const translatedComment = await translatePlain(parsedComment.commentText.trim());
            jobDone += 1;
            reportJob();
            translatedLines.push(parsedComment.prefix + translatedComment + parsedComment.suffix);
        }
        outputParts.push("```" + blockItem.language + "\n" + translatedLines.join("\n") + "```");
    }
    return outputParts.join("");
};

module.exports = {
    parseSlashComment,
    splitMarkdownBlocks,
    countTranslateJobs,
    translateMarkdown
};
