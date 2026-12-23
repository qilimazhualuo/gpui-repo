const crypto = require("crypto");
const fs = require("fs");
const http = require("http");
const path = require("path");

const CHUNK_LIMIT = 900;

const hashText = (sourceText) => {
    return crypto.createHash("sha1").update(sourceText).digest("hex");
};

const splitChunks = (sourceText) => {
    const trimmedText = sourceText.trim();
    if (trimmedText.length <= CHUNK_LIMIT) {
        return [sourceText];
    }
    const paragraphList = sourceText.split(/(\n{2,})/);
    const chunkList = [];
    let currentChunk = "";
    for (const paragraphText of paragraphList) {
        if ((currentChunk + paragraphText).length > CHUNK_LIMIT && currentChunk) {
            chunkList.push(currentChunk);
            currentChunk = paragraphText;
        } else {
            currentChunk += paragraphText;
        }
    }
    if (currentChunk) {
        chunkList.push(currentChunk);
    }
    return chunkList;
};

const postJson = (serverPort, requestPath, requestBody) => {
    return new Promise((resolvePost, rejectPost) => {
        const payloadText = JSON.stringify(requestBody);
        const requestHandle = http.request(
            {
                host: "127.0.0.1",
                port: serverPort,
                path: requestPath,
                method: "POST",
                headers: {
                    "Content-Type": "application/json",
                    "Content-Length": Buffer.byteLength(payloadText)
                },
                timeout: 120000
            },
            (responseHandle) => {
                let responseText = "";
                responseHandle.on("data", (dataChunk) => {
                    responseText += dataChunk.toString();
                });
                responseHandle.on("end", () => {
                    if ((responseHandle.statusCode || 0) >= 400) {
                        rejectPost(new Error("翻译请求失败 HTTP " + responseHandle.statusCode + " " + responseText));
                        return;
                    }
                    try {
                        resolvePost(JSON.parse(responseText));
                    } catch (parseError) {
                        rejectPost(parseError);
                    }
                });
            }
        );
        requestHandle.on("error", rejectPost);
        requestHandle.on("timeout", () => {
            requestHandle.destroy(new Error("翻译请求超时"));
        });
        requestHandle.write(payloadText);
        requestHandle.end();
    });
};

class HyTranslator {
    constructor(cacheDirectory) {
        this.cacheDirectory = cacheDirectory;
        this.memoryCache = new Map();
        this.queueTail = Promise.resolve();
        fs.mkdirSync(cacheDirectory, { recursive: true });
    }

    readCache(sourceText) {
        const cacheKey = hashText(sourceText);
        if (this.memoryCache.has(cacheKey)) {
            return this.memoryCache.get(cacheKey);
        }
        const cachePath = path.join(this.cacheDirectory, cacheKey + ".txt");
        if (!fs.existsSync(cachePath)) {
            return null;
        }
        const cachedText = fs.readFileSync(cachePath, "utf8");
        this.memoryCache.set(cacheKey, cachedText);
        return cachedText;
    }

    writeCache(sourceText, translatedText) {
        const cacheKey = hashText(sourceText);
        this.memoryCache.set(cacheKey, translatedText);
        fs.writeFileSync(path.join(this.cacheDirectory, cacheKey + ".txt"), translatedText, "utf8");
    }

    enqueue(taskFunction) {
        const runTask = this.queueTail.then(taskFunction, taskFunction);
        this.queueTail = runTask.then(() => undefined, () => undefined);
        return runTask;
    }

    async translatePlain(sourceText, serverPort) {
        const cachedText = this.readCache(sourceText);
        if (cachedText) {
            return cachedText;
        }
        return this.enqueue(async () => {
            const secondCache = this.readCache(sourceText);
            if (secondCache) {
                return secondCache;
            }
            const chunkList = splitChunks(sourceText);
            const translatedChunks = [];
            for (const chunkText of chunkList) {
                if (!chunkText.trim()) {
                    translatedChunks.push(chunkText);
                    continue;
                }
                translatedChunks.push(await this.translateChunk(chunkText, serverPort));
            }
            const translatedText = translatedChunks.join("");
            this.writeCache(sourceText, translatedText);
            return translatedText;
        });
    }

    async translateChunk(sourceText, serverPort) {
        const promptText = "将以下文本翻译为 中文，注意只需要输出翻译后的结果，不要额外解释：\n" + sourceText;
        const responseJson = await postJson(serverPort, "/v1/chat/completions", {
            messages: [
                {
                    role: "user",
                    content: promptText
                }
            ],
            temperature: 0.7,
            top_p: 0.6,
            max_tokens: 1024
        });
        const translatedText = responseJson &&
            responseJson.choices &&
            responseJson.choices[0] &&
            responseJson.choices[0].message &&
            responseJson.choices[0].message.content;
        if (!translatedText) {
            throw new Error("本地模型没有返回译文");
        }
        return String(translatedText).trim();
    }
}

module.exports = {
    HyTranslator
};
