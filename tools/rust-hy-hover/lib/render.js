const escapeHtml = (sourceText) => {
    return String(sourceText)
        .replace(/&/g, "&amp;")
        .replace(/</g, "&lt;")
        .replace(/>/g, "&gt;")
        .replace(/"/g, "&quot;");
};

const renderInline = (sourceText) => {
    const inlineCodeList = [];
    let workingText = String(sourceText).replace(/`([^`]+)`/g, (matchedCode, codeBody) => {
        const placeholder = "\u0000CODE" + inlineCodeList.length + "\u0000";
        inlineCodeList.push("<code>" + escapeHtml(codeBody) + "</code>");
        return placeholder;
    });
    workingText = escapeHtml(workingText);
    workingText = workingText.replace(/\[([^\]]+)\]\((https?:[^)\s]+)\)/g, "<a href=\"$2\">$1</a>");
    workingText = workingText.replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>");
    workingText = workingText.replace(/(^|[^*])\*([^*\n]+)\*(?!\*)/g, "$1<em>$2</em>");
    inlineCodeList.forEach((codeHtml, codeIndex) => {
        workingText = workingText.replace("\u0000CODE" + codeIndex + "\u0000", codeHtml);
    });
    return workingText;
};

const flushParagraph = (htmlParts, paragraphLines) => {
    if (paragraphLines.length === 0) {
        return;
    }
    htmlParts.push("<p>" + paragraphLines.map(renderInline).join("<br>") + "</p>");
    paragraphLines.length = 0;
};

const flushList = (htmlParts, listState) => {
    if (!listState.tagName) {
        return;
    }
    htmlParts.push("<" + listState.tagName + ">" + listState.itemList.join("") + "</" + listState.tagName + ">");
    listState.tagName = "";
    listState.itemList = [];
};

const renderProse = (proseText) => {
    const htmlParts = [];
    const paragraphLines = [];
    const listState = { tagName: "", itemList: [] };
    const sourceLines = String(proseText).replace(/\r\n/g, "\n").split("\n");
    for (const sourceLine of sourceLines) {
        const headingMatch = sourceLine.match(/^(#{1,6})\s+(.*)$/);
        if (headingMatch) {
            flushParagraph(htmlParts, paragraphLines);
            flushList(htmlParts, listState);
            const headingLevel = String(headingMatch[1].length);
            htmlParts.push("<h" + headingLevel + ">" + renderInline(headingMatch[2]) + "</h" + headingLevel + ">");
            continue;
        }
        if (/^\s*(?:-{3,}|\*{3,}|_{3,})\s*$/.test(sourceLine)) {
            flushParagraph(htmlParts, paragraphLines);
            flushList(htmlParts, listState);
            htmlParts.push("<hr>");
            continue;
        }
        const unorderedMatch = sourceLine.match(/^\s*[-*+]\s+(.*)$/);
        if (unorderedMatch) {
            flushParagraph(htmlParts, paragraphLines);
            if (listState.tagName && listState.tagName !== "ul") {
                flushList(htmlParts, listState);
            }
            listState.tagName = "ul";
            listState.itemList.push("<li>" + renderInline(unorderedMatch[1]) + "</li>");
            continue;
        }
        const orderedMatch = sourceLine.match(/^\s*\d+\.\s+(.*)$/);
        if (orderedMatch) {
            flushParagraph(htmlParts, paragraphLines);
            if (listState.tagName && listState.tagName !== "ol") {
                flushList(htmlParts, listState);
            }
            listState.tagName = "ol";
            listState.itemList.push("<li>" + renderInline(orderedMatch[1]) + "</li>");
            continue;
        }
        if (!sourceLine.trim()) {
            flushParagraph(htmlParts, paragraphLines);
            flushList(htmlParts, listState);
            continue;
        }
        flushList(htmlParts, listState);
        paragraphLines.push(sourceLine);
    }
    flushParagraph(htmlParts, paragraphLines);
    flushList(htmlParts, listState);
    return htmlParts.join("");
};

const renderMarkdownHtml = (markdownText) => {
    const sourceText = String(markdownText || "");
    if (!sourceText.trim()) {
        return "";
    }
    const fencePattern = /```([^\n`]*)\n([\s\S]*?)```/g;
    const htmlParts = [];
    let lastIndex = 0;
    let fenceMatch = fencePattern.exec(sourceText);
    while (fenceMatch) {
        if (fenceMatch.index > lastIndex) {
            htmlParts.push(renderProse(sourceText.slice(lastIndex, fenceMatch.index)));
        }
        const languageName = escapeHtml((fenceMatch[1] || "").trim());
        const className = languageName ? " class=\"language-" + languageName + "\"" : "";
        htmlParts.push("<pre><code" + className + ">" + escapeHtml(fenceMatch[2].replace(/\n$/, "")) + "</code></pre>");
        lastIndex = fenceMatch.index + fenceMatch[0].length;
        fenceMatch = fencePattern.exec(sourceText);
    }
    if (lastIndex < sourceText.length) {
        htmlParts.push(renderProse(sourceText.slice(lastIndex)));
    }
    return htmlParts.join("");
};

module.exports = {
    escapeHtml,
    renderMarkdownHtml
};
