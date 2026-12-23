const { spawn } = require("child_process");
const crypto = require("crypto");
const fs = require("fs");
const path = require("path");

const ensureDirectory = (directoryPath) => {
    fs.mkdirSync(directoryPath, { recursive: true });
};

const hashFileSha256 = (filePath) => {
    return new Promise((resolveHash, rejectHash) => {
        const hashBuilder = crypto.createHash("sha256");
        const fileStream = fs.createReadStream(filePath);
        fileStream.on("data", (fileChunk) => hashBuilder.update(fileChunk));
        fileStream.on("error", rejectHash);
        fileStream.on("end", () => resolveHash(hashBuilder.digest("hex")));
    });
};

const fileLooksReady = async (filePath, expectedSha256, expectedSize) => {
    if (!fs.existsSync(filePath)) {
        return false;
    }
    const fileStat = fs.statSync(filePath);
    if (expectedSize && fileStat.size !== expectedSize) {
        return false;
    }
    if (!expectedSha256) {
        return fileStat.size > 0;
    }
    const actualSha256 = await hashFileSha256(filePath);
    return actualSha256 === expectedSha256;
};

const downloadFromUrl = (sourceUrl, partPath, expectedSize, onProgress) => {
    return new Promise((resolveDownload, rejectDownload) => {
        const curlArgs = [
            "-L",
            "--fail",
            "--retry", "3",
            "--retry-delay", "2",
            "-C", "-",
            "--connect-timeout", "20",
            "-A", "rust-hy-hover/0.1.0",
            "-o", partPath,
            sourceUrl
        ];
        const curlProcess = spawn("curl.exe", curlArgs, {
            windowsHide: true
        });
        let errorText = "";
        curlProcess.stderr.on("data", (errorChunk) => {
            errorText += errorChunk.toString();
        });
        let lastReportedBytes = -1;
        const progressTimer = setInterval(() => {
            if (!onProgress || !fs.existsSync(partPath)) {
                return;
            }
            const receivedBytes = fs.statSync(partPath).size;
            if (receivedBytes === lastReportedBytes) {
                return;
            }
            lastReportedBytes = receivedBytes;
            onProgress(receivedBytes, expectedSize || 0);
        }, 1000);
        curlProcess.on("error", (spawnError) => {
            clearInterval(progressTimer);
            rejectDownload(spawnError);
        });
        curlProcess.on("close", (exitCode) => {
            clearInterval(progressTimer);
            if (exitCode === 0 && fs.existsSync(partPath) && fs.statSync(partPath).size > 0) {
                if (onProgress) {
                    onProgress(fs.statSync(partPath).size, expectedSize || fs.statSync(partPath).size);
                }
                resolveDownload();
                return;
            }
            rejectDownload(new Error("下载失败: " + sourceUrl + " " + errorText.trim()));
        });
    });
};

const downloadWithMirrors = async ({ urlList, destPath, expectedSha256, expectedSize, onProgress }) => {
    ensureDirectory(path.dirname(destPath));
    if (await fileLooksReady(destPath, expectedSha256, expectedSize)) {
        if (onProgress) {
            onProgress(expectedSize || fs.statSync(destPath).size, expectedSize || fs.statSync(destPath).size);
        }
        return destPath;
    }
    const partPath = destPath + ".part";
    const errorList = [];
    for (const sourceUrl of urlList) {
        try {
            await downloadFromUrl(sourceUrl, partPath, expectedSize, onProgress);
            if (expectedSha256) {
                const actualSha256 = await hashFileSha256(partPath);
                if (actualSha256 !== expectedSha256) {
                    fs.unlinkSync(partPath);
                    throw new Error("文件校验失败: " + sourceUrl);
                }
            }
            fs.renameSync(partPath, destPath);
            return destPath;
        } catch (downloadError) {
            errorList.push(sourceUrl + " -> " + downloadError.message);
            if (fs.existsSync(partPath)) {
                fs.unlinkSync(partPath);
            }
        }
    }
    throw new Error("全部下载源都失败了:\n" + errorList.join("\n"));
};

module.exports = {
    downloadWithMirrors,
    fileLooksReady,
    hashFileSha256
};
