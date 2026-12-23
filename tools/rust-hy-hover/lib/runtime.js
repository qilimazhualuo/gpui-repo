const { spawn } = require("child_process");
const fs = require("fs");
const http = require("http");
const net = require("net");
const path = require("path");
const {
    MODEL_FILE_NAME,
    MODEL_FILE_SIZE,
    MODEL_SHA256,
    MODEL_URL_LIST,
    VULKAN_ZIP_NAME,
    VULKAN_ZIP_SIZE,
    VULKAN_ZIP_SHA256,
    VULKAN_URL_LIST,
    CPU_ZIP_NAME,
    CPU_ZIP_SIZE,
    CPU_ZIP_SHA256,
    CPU_URL_LIST
} = require("./constants");
const { downloadWithMirrors } = require("./download");
const { notifyProgress, mapBytePercent } = require("./progress");

const findFileRecursive = (directoryPath, fileName) => {
    if (!fs.existsSync(directoryPath)) {
        return null;
    }
    const entryList = fs.readdirSync(directoryPath, { withFileTypes: true });
    for (const entryItem of entryList) {
        const entryPath = path.join(directoryPath, entryItem.name);
        if (entryItem.isDirectory()) {
            const nestedPath = findFileRecursive(entryPath, fileName);
            if (nestedPath) {
                return nestedPath;
            }
        } else if (entryItem.name.toLowerCase() === fileName.toLowerCase()) {
            return entryPath;
        }
    }
    return null;
};

const extractZip = (zipPath, destDirectory) => {
    fs.mkdirSync(destDirectory, { recursive: true });
    return new Promise((resolveExtract, rejectExtract) => {
        const extractProcess = spawn("tar", ["-xf", zipPath, "-C", destDirectory], {
            windowsHide: true
        });
        let errorText = "";
        extractProcess.stderr.on("data", (errorChunk) => {
            errorText += errorChunk.toString();
        });
        extractProcess.on("error", rejectExtract);
        extractProcess.on("close", (exitCode) => {
            if (exitCode === 0) {
                resolveExtract();
                return;
            }
            rejectExtract(new Error("解压失败: " + errorText));
        });
    });
};

const findFreePort = () => {
    return new Promise((resolvePort, rejectPort) => {
        const probeServer = net.createServer();
        probeServer.listen(0, "127.0.0.1", () => {
            const addressInfo = probeServer.address();
            const freePort = addressInfo.port;
            probeServer.close(() => resolvePort(freePort));
        });
        probeServer.on("error", rejectPort);
    });
};

const waitForHealth = (serverPort, timeoutMs) => {
    const startedAt = Date.now();
    return new Promise((resolveHealth, rejectHealth) => {
        const pollHealth = () => {
            const requestHandle = http.get(
                {
                    host: "127.0.0.1",
                    port: serverPort,
                    path: "/health",
                    timeout: 2000
                },
                (responseHandle) => {
                    responseHandle.resume();
                    if (responseHandle.statusCode === 200) {
                        resolveHealth();
                        return;
                    }
                    retryHealth();
                }
            );
            requestHandle.on("error", retryHealth);
            requestHandle.on("timeout", () => {
                requestHandle.destroy();
                retryHealth();
            });
        };
        const retryHealth = () => {
            if (Date.now() - startedAt > timeoutMs) {
                rejectHealth(new Error("本地翻译服务启动超时"));
                return;
            }
            setTimeout(pollHealth, 500);
        };
        pollHealth();
    });
};

class LocalHyRuntime {
    constructor(storageDirectory) {
        this.storageDirectory = storageDirectory;
        this.modelPath = path.join(storageDirectory, "models", MODEL_FILE_NAME);
        this.runtimeDirectory = path.join(storageDirectory, "runtime");
        this.serverProcess = null;
        this.serverPort = 0;
        this.ready = false;
        this.preparing = null;
        this.lastError = "";
    }

    getModelPath() {
        return this.modelPath;
    }

    getServerPort() {
        return this.serverPort;
    }

    isReady() {
        return this.ready;
    }

    async prepare(progressReporter, gpuLayers) {
        if (this.ready) {
            return;
        }
        if (this.preparing) {
            return this.preparing;
        }
        this.preparing = this.prepareInternal(progressReporter, gpuLayers).finally(() => {
            this.preparing = null;
        });
        return this.preparing;
    }

    async prepareInternal(progressReporter, gpuLayers) {
        this.ready = false;
        this.lastError = "";
        fs.mkdirSync(this.storageDirectory, { recursive: true });
        notifyProgress(progressReporter, "正在检查本地翻译运行环境", 2);
        const vulkanServerPath = await this.ensureRuntime("vulkan", progressReporter, 5, 22);
        notifyProgress(progressReporter, "正在准备 Hy-MT3-1.8B 模型", 24);
        await downloadWithMirrors({
            urlList: MODEL_URL_LIST,
            destPath: this.modelPath,
            expectedSha256: MODEL_SHA256,
            expectedSize: MODEL_FILE_SIZE,
            onProgress: (receivedBytes, totalBytes) => {
                const totalLabel = totalBytes ? (totalBytes / 1024 / 1024).toFixed(0) : "?";
                const receivedLabel = (receivedBytes / 1024 / 1024).toFixed(0);
                notifyProgress(
                    progressReporter,
                    "正在下载模型 " + receivedLabel + " / " + totalLabel + " MB",
                    mapBytePercent(receivedBytes, totalBytes, 25, 86)
                );
            }
        });
        try {
            await this.startServer(vulkanServerPath, gpuLayers, progressReporter);
        } catch (vulkanError) {
            notifyProgress(progressReporter, "Vulkan 启动失败，改用 CPU 运行环境", 90);
            const cpuServerPath = await this.ensureRuntime("cpu", progressReporter, 90, 94);
            await this.startServer(cpuServerPath, 0, progressReporter);
        }
        this.ready = true;
        notifyProgress(progressReporter, "本地 Hy-MT3-1.8B 已就绪", 100);
    }

    async ensureRuntime(runtimeKind, progressReporter, startPercent, endPercent) {
        const zipName = runtimeKind === "cpu" ? CPU_ZIP_NAME : VULKAN_ZIP_NAME;
        const zipSha256 = runtimeKind === "cpu" ? CPU_ZIP_SHA256 : VULKAN_ZIP_SHA256;
        const urlList = runtimeKind === "cpu" ? CPU_URL_LIST : VULKAN_URL_LIST;
        const zipPath = path.join(this.storageDirectory, "downloads", zipName);
        const extractDirectory = path.join(this.runtimeDirectory, runtimeKind);
        const existingServer = findFileRecursive(extractDirectory, "llama-server.exe");
        if (existingServer) {
            notifyProgress(progressReporter, "已找到 llama.cpp " + runtimeKind + " 运行环境", endPercent);
            return existingServer;
        }
        notifyProgress(progressReporter, "正在下载 llama.cpp " + runtimeKind + " 运行环境", startPercent);
        const zipSize = runtimeKind === "cpu" ? CPU_ZIP_SIZE : VULKAN_ZIP_SIZE;
        const downloadEndPercent = startPercent + (endPercent - startPercent) * 0.8;
        await downloadWithMirrors({
            urlList,
            destPath: zipPath,
            expectedSha256: zipSha256,
            expectedSize: zipSize,
            onProgress: (receivedBytes, totalBytes) => {
                const totalLabel = totalBytes ? (totalBytes / 1024 / 1024).toFixed(1) : "?";
                const receivedLabel = (receivedBytes / 1024 / 1024).toFixed(1);
                notifyProgress(
                    progressReporter,
                    "正在下载运行环境 " + receivedLabel + " / " + totalLabel + " MB",
                    mapBytePercent(receivedBytes, totalBytes, startPercent, downloadEndPercent)
                );
            }
        });
        notifyProgress(progressReporter, "正在解压 llama.cpp " + runtimeKind, downloadEndPercent);
        if (fs.existsSync(extractDirectory)) {
            fs.rmSync(extractDirectory, { recursive: true, force: true });
        }
        await extractZip(zipPath, extractDirectory);
        const serverPath = findFileRecursive(extractDirectory, "llama-server.exe");
        if (!serverPath) {
            throw new Error("解压后找不到 llama-server.exe");
        }
        return serverPath;
    }

    async startServer(serverPath, gpuLayers, progressReporter) {
        this.stopServer();
        this.serverPort = await findFreePort();
        notifyProgress(progressReporter, "正在启动本地翻译服务", 92);
        const serverDirectory = path.dirname(serverPath);
        this.serverProcess = spawn(
            serverPath,
            [
                "-m", this.modelPath,
                "--host", "127.0.0.1",
                "--port", String(this.serverPort),
                "-c", "4096",
                "-ngl", String(gpuLayers),
                "--temp", "0.7",
                "--top-p", "0.6",
                "--top-k", "20",
                "--repeat-penalty", "1.05",
                "--jinja"
            ],
            {
                cwd: serverDirectory,
                windowsHide: true
            }
        );
        let serverLog = "";
        this.serverProcess.stderr.on("data", (logChunk) => {
            serverLog += logChunk.toString();
            if (serverLog.length > 4000) {
                serverLog = serverLog.slice(-4000);
            }
        });
        this.serverProcess.on("exit", () => {
            this.ready = false;
            this.serverProcess = null;
        });
        try {
            await waitForHealth(this.serverPort, 120000);
        } catch (healthError) {
            this.stopServer();
            throw new Error(healthError.message + "\n" + serverLog);
        }
    }

    stopServer() {
        this.ready = false;
        if (this.serverProcess) {
            this.serverProcess.kill();
            this.serverProcess = null;
        }
    }
}

module.exports = {
    LocalHyRuntime
};
