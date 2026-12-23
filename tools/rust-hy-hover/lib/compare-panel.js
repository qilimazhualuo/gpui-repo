const vscode = require("vscode");
const { escapeHtml, renderMarkdownHtml } = require("./render");

let comparePanel = null;
let followHover = true;
let lastPayload = {
    titleText: "在 Rust 代码上右键，选择「翻译文档」",
    originalMarkdown: "",
    translatedMarkdown: "",
    statusText: "等待翻译"
};

const buildPanelHtml = (payloadData) => {
    const originalHtml = renderMarkdownHtml(payloadData.originalMarkdown) || "<p class=\"empty\">还没有原文</p>";
    const translatedHtml = renderMarkdownHtml(payloadData.translatedMarkdown) || "<p class=\"empty\">" + escapeHtml(payloadData.statusText || "等待翻译") + "</p>";
    const titleHtml = escapeHtml(payloadData.titleText || "");
    const statusHtml = escapeHtml(payloadData.statusText || "");
    return `<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline';">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <style>
        html, body {
            margin: 0;
            padding: 0;
            height: 100%;
            background: var(--vscode-editor-background);
            color: var(--vscode-editor-foreground);
            font-family: var(--vscode-font-family);
            font-size: var(--vscode-font-size);
        }
        .compare-page {
            display: flex;
            flex-direction: column;
            height: 100%;
        }
        .compare-head {
            display: flex;
            justify-content: space-between;
            gap: 12px;
            padding: 10px 14px;
            border-bottom: 1px solid var(--vscode-panel-border);
            color: var(--vscode-descriptionForeground);
        }
        .compare-title {
            color: var(--vscode-foreground);
            font-weight: 600;
        }
        .compare-body {
            display: grid;
            grid-template-columns: 1fr 1fr;
            min-height: 0;
            flex: 1;
        }
        .compare-column {
            min-width: 0;
            overflow: auto;
            padding: 12px 16px 24px;
        }
        .compare-column + .compare-column {
            border-left: 1px solid var(--vscode-panel-border);
        }
        .column-label {
            position: sticky;
            top: 0;
            margin: 0 0 10px;
            padding-bottom: 6px;
            background: var(--vscode-editor-background);
            color: var(--vscode-descriptionForeground);
            font-size: 12px;
        }
        h1, h2, h3, h4, h5, h6 {
            margin: 0.8em 0 0.4em;
            line-height: 1.35;
        }
        p, li {
            line-height: 1.55;
        }
        p {
            margin: 0.55em 0;
        }
        pre {
            overflow: auto;
            margin: 0.7em 0;
            padding: 10px 12px;
            background: var(--vscode-textCodeBlock-background);
            border-radius: 6px;
        }
        code {
            font-family: var(--vscode-editor-font-family);
            font-size: var(--vscode-editor-font-size);
        }
        p code, li code {
            padding: 0.1em 0.35em;
            background: var(--vscode-textCodeBlock-background);
            border-radius: 4px;
        }
        a {
            color: var(--vscode-textLink-foreground);
        }
        hr {
            border: 0;
            border-top: 1px solid var(--vscode-panel-border);
            margin: 12px 0;
        }
        .empty {
            color: var(--vscode-descriptionForeground);
        }
    </style>
</head>
<body>
    <div class="compare-page">
        <div class="compare-head">
            <div class="compare-title">${titleHtml}</div>
            <div>${statusHtml}</div>
        </div>
        <div class="compare-body">
            <div class="compare-column" id="originalColumn">
                <div class="column-label">原文</div>
                ${originalHtml}
            </div>
            <div class="compare-column" id="translatedColumn">
                <div class="column-label">中文</div>
                ${translatedHtml}
            </div>
        </div>
    </div>
    <script>
        const originalColumn = document.getElementById("originalColumn");
        const translatedColumn = document.getElementById("translatedColumn");
        let syncingScroll = false;
        const bindScroll = (sourceColumn, targetColumn) => {
            sourceColumn.addEventListener("scroll", () => {
                if (syncingScroll) {
                    return;
                }
                syncingScroll = true;
                const sourceRange = sourceColumn.scrollHeight - sourceColumn.clientHeight;
                const targetRange = targetColumn.scrollHeight - targetColumn.clientHeight;
                const ratioValue = sourceRange > 0 ? sourceColumn.scrollTop / sourceRange : 0;
                targetColumn.scrollTop = ratioValue * Math.max(targetRange, 0);
                syncingScroll = false;
            });
        };
        bindScroll(originalColumn, translatedColumn);
        bindScroll(translatedColumn, originalColumn);
    </script>
</body>
</html>`;
};

const renderPanel = () => {
    if (!comparePanel) {
        return;
    }
    comparePanel.webview.html = buildPanelHtml(lastPayload);
};

const openComparePanel = () => {
    followHover = true;
    if (comparePanel) {
        comparePanel.reveal(vscode.ViewColumn.Beside, true);
        renderPanel();
        return comparePanel;
    }
    comparePanel = vscode.window.createWebviewPanel(
        "rustHyHoverCompare",
        "Rust 对照",
        { viewColumn: vscode.ViewColumn.Beside, preserveFocus: true },
        {
            enableScripts: true,
            retainContextWhenHidden: true
        }
    );
    comparePanel.onDidDispose(() => {
        comparePanel = null;
        followHover = false;
    });
    renderPanel();
    return comparePanel;
};

const isCompareOpen = () => {
    return Boolean(comparePanel);
};

const shouldFollowHover = () => {
    return followHover;
};

const updateComparePanel = (payloadData) => {
    lastPayload = {
        titleText: payloadData.titleText || lastPayload.titleText,
        originalMarkdown: payloadData.originalMarkdown || "",
        translatedMarkdown: payloadData.translatedMarkdown || "",
        statusText: payloadData.statusText || ""
    };
    if (followHover && !comparePanel) {
        openComparePanel();
        return;
    }
    renderPanel();
};

const disposeComparePanel = () => {
    followHover = false;
    if (comparePanel) {
        comparePanel.dispose();
        comparePanel = null;
    }
};

module.exports = {
    openComparePanel,
    isCompareOpen,
    shouldFollowHover,
    updateComparePanel,
    disposeComparePanel
};
