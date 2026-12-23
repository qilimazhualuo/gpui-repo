const vscode = require("vscode");
const path = require("path");
const { LocalHyRuntime } = require("./lib/runtime");
const { HyTranslator } = require("./lib/translate");
const { translateMarkdown } = require("./lib/markdown");
const { clampPercent, readProgressMessage } = require("./lib/progress");
const {
    openComparePanel,
    shouldFollowHover,
    updateComparePanel,
    disposeComparePanel
} = require("./lib/compare-panel");
const {
    resolveTranslateView,
    showTranslateView,
    updateSidebarView
} = require("./lib/sidebar-view");

let runtimeManager = null;
let translator = null;
let statusBarItem = null;
let outputChannel = null;
let lastLoggedMessage = "";
let lastRequestKey = "";
let lastOriginalKey = "";
let lastOriginalText = "";
let preparePromise = null;
let extensionContext = null;
const translatedCache = new Map();
const pendingTranslate = new Map();

const setStatus = (statusText, writeLog) => {
    if (statusBarItem) {
        statusBarItem.text = "$(globe) " + statusText;
        statusBarItem.tooltip = statusText;
    }
    if (writeLog !== false && outputChannel && statusText !== lastLoggedMessage) {
        lastLoggedMessage = statusText;
        outputChannel.appendLine(statusText);
    }
};

const reportTaskProgress = (progressHandle, progressState, progressInfo) => {
    const messageText = readProgressMessage(progressInfo);
    const nextPercent = typeof progressInfo === "object" && progressInfo
        ? clampPercent(progressInfo.percent)
        : progressState.percent;
    const deltaValue = Math.max(0, nextPercent - progressState.percent);
    progressState.percent = nextPercent;
    progressHandle.report({
        increment: deltaValue,
        message: messageText
    });
    if (messageText) {
        const shortStatus = nextPercent > 0 && nextPercent < 100
            ? messageText + " " + Math.round(nextPercent) + "%"
            : messageText;
        setStatus(shortStatus, nextPercent === 0 || nextPercent === 100 || !/\d+ \/ \d+/.test(messageText));
    }
};

const readHoverText = (hoverItem) => {
    const textList = [];
    for (const contentItem of hoverItem.contents) {
        if (typeof contentItem === "string") {
            textList.push(contentItem);
        } else if (contentItem && typeof contentItem.value === "string") {
            textList.push(contentItem.value);
        }
    }
    return textList.join("\n\n");
};

const makePositionKey = (documentHandle, positionHandle) => {
    return [
        documentHandle.uri.toString(),
        String(documentHandle.version),
        String(positionHandle.line),
        String(positionHandle.character)
    ].join("|");
};

const makeDocTitle = (documentHandle, positionHandle) => {
    const fileName = path.basename(documentHandle.fileName || documentHandle.uri.fsPath || "rust");
    return fileName + ":" + String(positionHandle.line + 1);
};

const collectOriginalDocs = async (documentHandle, positionHandle) => {
    const hoverList = await vscode.commands.executeCommand(
        "vscode.executeHoverProvider",
        documentHandle.uri,
        positionHandle
    );
    if (!hoverList || hoverList.length === 0) {
        return null;
    }
    const originalText = hoverList.map(readHoverText).filter(Boolean).join("\n\n");
    if (!originalText.trim()) {
        return null;
    }
    return originalText;
};

const revealTranslateSidebar = async () => {
    await vscode.commands.executeCommand("workbench.view.extension.rustHyHoverSidebar");
    try {
        await vscode.commands.executeCommand("rustHyHoverTranslate.focus");
    } catch (focusError) {
        outputChannel.appendLine(String(focusError && focusError.stack ? focusError.stack : focusError));
    }
    showTranslateView(true);
};

const showTranslatePayload = (titleText, originalMarkdown, translatedMarkdown, statusText) => {
    updateSidebarView({
        titleText,
        translatedMarkdown,
        statusText
    });
    const compareEnabled = vscode.workspace.getConfiguration("rustHyHover").get("comparePanel", false);
    if (!compareEnabled || !shouldFollowHover()) {
        return;
    }
    updateComparePanel({
        titleText,
        originalMarkdown,
        translatedMarkdown,
        statusText
    });
};

const prepareRuntime = async (context) => {
    const storageDirectory = context.globalStorageUri.fsPath;
    if (!runtimeManager) {
        runtimeManager = new LocalHyRuntime(storageDirectory);
    }
    if (!translator) {
        translator = new HyTranslator(path.join(storageDirectory, "cache"));
    }
    const gpuLayers = vscode.workspace.getConfiguration("rustHyHover").get("gpuLayers", 99);
    await vscode.window.withProgress(
        {
            location: vscode.ProgressLocation.Notification,
            title: "Rust Hy Hover",
            cancellable: false
        },
        async (progressHandle) => {
            const progressState = { percent: 0 };
            progressHandle.report({ increment: 0, message: "正在准备本地模型" });
            await runtimeManager.prepare((progressInfo) => {
                reportTaskProgress(progressHandle, progressState, progressInfo);
            }, gpuLayers);
            const remainPercent = Math.max(0, 100 - progressState.percent);
            if (remainPercent > 0) {
                progressHandle.report({ increment: remainPercent, message: "本地 Hy-MT3-1.8B 已就绪" });
            }
        }
    );
};

const ensureRuntime = async () => {
    if (runtimeManager && runtimeManager.isReady()) {
        return;
    }
    if (!extensionContext) {
        throw new Error("扩展还没激活");
    }
    if (!preparePromise) {
        preparePromise = prepareRuntime(extensionContext).finally(() => {
            preparePromise = null;
        });
    }
    await preparePromise;
};

const startTranslateDocs = (documentHandle, positionHandle, positionKey) => {
    if (pendingTranslate.has(positionKey) || translatedCache.has(positionKey)) {
        return;
    }
    const docTitle = makeDocTitle(documentHandle, positionHandle);
    const translateTask = vscode.window.withProgress(
        {
            location: vscode.ProgressLocation.Notification,
            title: "Rust Hy Hover 翻译中",
            cancellable: false
        },
        async (progressHandle) => {
            const progressState = { percent: 0 };
            progressHandle.report({ increment: 0, message: "正在翻译文档" });
            setStatus("Hy 翻译中");
            if (positionKey === lastRequestKey) {
                showTranslatePayload(docTitle, "", "", "正在读取原文");
            }
            const originalText = await collectOriginalDocs(documentHandle, positionHandle);
            if (!originalText) {
                translatedCache.set(positionKey, {
                    originalText: "",
                    translatedText: ""
                });
                if (positionKey === lastRequestKey) {
                    showTranslatePayload(docTitle, "", "", "这个位置没有可翻译的文档");
                }
                return;
            }
            lastOriginalKey = positionKey;
            lastOriginalText = originalText;
            if (positionKey === lastRequestKey) {
                showTranslatePayload(docTitle, originalText, "", "正在翻译");
            }
            const translatedText = await translateMarkdown(
                originalText,
                (plainText) => {
                    return translator.translatePlain(plainText, runtimeManager.getServerPort());
                },
                (doneCount, totalCount) => {
                    const percentValue = totalCount > 0
                        ? Math.round((doneCount / totalCount) * 100)
                        : 100;
                    reportTaskProgress(progressHandle, progressState, {
                        message: "正在翻译 " + doneCount + " / " + Math.max(totalCount, 1),
                        percent: percentValue
                    });
                }
            );
            const remainPercent = Math.max(0, 100 - progressState.percent);
            if (remainPercent > 0) {
                progressHandle.report({ increment: remainPercent, message: "翻译完成" });
            }
            translatedCache.set(positionKey, {
                originalText,
                translatedText
            });
            if (positionKey === lastRequestKey) {
                showTranslatePayload(docTitle, originalText, translatedText, "翻译完成");
            }
            setStatus("Hy 1.8B 已就绪");
        }
    ).catch((translateError) => {
        setStatus("Hy 翻译失败");
        outputChannel.appendLine(String(translateError && translateError.stack ? translateError.stack : translateError));
        if (positionKey === lastRequestKey) {
            showTranslatePayload(docTitle, "", "", "翻译失败");
        }
    }).finally(() => {
        pendingTranslate.delete(positionKey);
    });
    pendingTranslate.set(positionKey, translateTask);
};

const translateAtCursor = async () => {
    const editorHandle = vscode.window.activeTextEditor;
    if (!editorHandle) {
        vscode.window.showInformationMessage("先打开 Rust 文件，再右键要翻译的符号");
        return;
    }
    if (editorHandle.document.languageId !== "rust") {
        vscode.window.showInformationMessage("这个命令只翻译 Rust 文档");
        return;
    }
    const documentHandle = editorHandle.document;
    const positionHandle = editorHandle.selection.active;
    const positionKey = makePositionKey(documentHandle, positionHandle);
    const docTitle = makeDocTitle(documentHandle, positionHandle);
    lastRequestKey = positionKey;
    await revealTranslateSidebar();

    const cachedRecord = translatedCache.get(positionKey);
    if (cachedRecord) {
        showTranslatePayload(
            docTitle,
            cachedRecord.originalText,
            cachedRecord.translatedText,
            cachedRecord.translatedText ? "翻译完成" : "这个位置没有可翻译的文档"
        );
        return;
    }

    if (pendingTranslate.has(positionKey)) {
        const pendingOriginal = lastOriginalKey === positionKey ? lastOriginalText : "";
        showTranslatePayload(docTitle, pendingOriginal, "", pendingOriginal ? "正在翻译" : "正在读取原文");
        return;
    }

    showTranslatePayload(docTitle, "", "", "正在准备翻译");
    try {
        await ensureRuntime();
    } catch (prepareError) {
        setStatus("Hy 准备失败");
        showTranslatePayload(docTitle, "", "", "本地模型准备失败");
        vscode.window.showErrorMessage("Rust Hy Hover 准备失败: " + prepareError.message);
        return;
    }
    if (positionKey !== lastRequestKey) {
        return;
    }
    const readyCache = translatedCache.get(positionKey);
    if (readyCache) {
        showTranslatePayload(
            docTitle,
            readyCache.originalText,
            readyCache.translatedText,
            readyCache.translatedText ? "翻译完成" : "这个位置没有可翻译的文档"
        );
        return;
    }
    if (pendingTranslate.has(positionKey)) {
        const pendingOriginal = lastOriginalKey === positionKey ? lastOriginalText : "";
        showTranslatePayload(docTitle, pendingOriginal, "", pendingOriginal ? "正在翻译" : "正在读取原文");
        return;
    }
    startTranslateDocs(documentHandle, positionHandle, positionKey);
};

const activate = (context) => {
    extensionContext = context;
    outputChannel = vscode.window.createOutputChannel("Rust Hy Hover");
    statusBarItem = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Right, 80);
    statusBarItem.command = "rustHyHover.openSidebar";
    statusBarItem.show();
    setStatus("Hy 1.8B 准备中");
    context.subscriptions.push(outputChannel, statusBarItem);

    context.subscriptions.push(vscode.commands.registerCommand("rustHyHover.prepareRuntime", async () => {
        try {
            await ensureRuntime();
        } catch (prepareError) {
            setStatus("Hy 准备失败");
            vscode.window.showErrorMessage("Rust Hy Hover 准备失败: " + prepareError.message);
        }
    }));

    context.subscriptions.push(vscode.commands.registerCommand("rustHyHover.restartServer", async () => {
        if (runtimeManager) {
            runtimeManager.stopServer();
            runtimeManager.ready = false;
        }
        await vscode.commands.executeCommand("rustHyHover.prepareRuntime");
    }));

    context.subscriptions.push(vscode.commands.registerCommand("rustHyHover.openComparePanel", () => {
        openComparePanel();
    }));

    context.subscriptions.push(vscode.commands.registerCommand("rustHyHover.openSidebar", async () => {
        await revealTranslateSidebar();
    }));

    context.subscriptions.push(vscode.commands.registerCommand("rustHyHover.translateAtCursor", () => {
        return translateAtCursor();
    }));

    context.subscriptions.push(vscode.window.registerWebviewViewProvider(
        "rustHyHoverTranslate",
        {
            resolveWebviewView: resolveTranslateView
        },
        {
            webviewOptions: {
                retainContextWhenHidden: true
            }
        }
    ));

    preparePromise = prepareRuntime(context).then(() => {
        setStatus("Hy 1.8B 已就绪");
        updateSidebarView({
            titleText: "在 Rust 代码上右键，选择「翻译文档」",
            translatedMarkdown: "",
            statusText: "本地模型已就绪"
        });
    }).catch((prepareError) => {
        setStatus("Hy 准备失败");
        outputChannel.appendLine(String(prepareError && prepareError.stack ? prepareError.stack : prepareError));
        vscode.window.showErrorMessage("Rust Hy Hover 首次准备失败: " + prepareError.message);
        throw prepareError;
    }).finally(() => {
        preparePromise = null;
    });
};

const deactivate = () => {
    disposeComparePanel();
    if (runtimeManager) {
        runtimeManager.stopServer();
    }
};

module.exports = {
    activate,
    deactivate
};
