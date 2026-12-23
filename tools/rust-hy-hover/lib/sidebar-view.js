const { escapeHtml, renderMarkdownHtml } = require("./render");

let sidebarView = null;
let lastPayload = {
    titleText: "在 Rust 代码上右键，选择「翻译文档」",
    translatedMarkdown: "",
    statusText: "等待翻译"
};

const buildSidebarHtml = (payloadData) => {
    const translatedHtml = renderMarkdownHtml(payloadData.translatedMarkdown)
        || "<p class=\"empty\">" + escapeHtml(payloadData.statusText || "等待翻译") + "</p>";
    const titleHtml = escapeHtml(payloadData.titleText || "");
    const statusHtml = escapeHtml(payloadData.statusText || "");
    return `<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline';">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <style>
        html, body {
            margin: 0;
            padding: 0;
            height: 100%;
            background: var(--vscode-sideBar-background);
            color: var(--vscode-sideBar-foreground);
            font-family: var(--vscode-font-family);
            font-size: var(--vscode-font-size);
        }
        .translate-page {
            display: flex;
            flex-direction: column;
            height: 100%;
        }
        .translate-head {
            padding: 10px 12px;
            border-bottom: 1px solid var(--vscode-panel-border);
        }
        .translate-title {
            color: var(--vscode-foreground);
            font-weight: 600;
        }
        .translate-status {
            margin-top: 4px;
            color: var(--vscode-descriptionForeground);
            font-size: 12px;
        }
        .translate-body {
            flex: 1;
            min-height: 0;
            overflow: auto;
            padding: 10px 12px 20px;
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
    <div class="translate-page">
        <div class="translate-head">
            <div class="translate-title">${titleHtml}</div>
            <div class="translate-status">${statusHtml}</div>
        </div>
        <div class="translate-body">
            ${translatedHtml}
        </div>
    </div>
</body>
</html>`;
};

const renderSidebarView = () => {
    if (!sidebarView) {
        return;
    }
    sidebarView.webview.html = buildSidebarHtml(lastPayload);
};

const resolveTranslateView = (webviewView) => {
    sidebarView = webviewView;
    webviewView.webview.options = {
        enableScripts: false
    };
    webviewView.onDidDispose(() => {
        if (sidebarView === webviewView) {
            sidebarView = null;
        }
    });
    renderSidebarView();
};

const showTranslateView = (preserveFocus) => {
    if (sidebarView && typeof sidebarView.show === "function") {
        sidebarView.show(preserveFocus !== false);
    }
};

const updateSidebarView = (payloadData) => {
    lastPayload = {
        titleText: payloadData.titleText || lastPayload.titleText,
        translatedMarkdown: payloadData.translatedMarkdown || "",
        statusText: payloadData.statusText || ""
    };
    renderSidebarView();
};

module.exports = {
    resolveTranslateView,
    showTranslateView,
    updateSidebarView
};
