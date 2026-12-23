const MODEL_FILE_NAME = "Hy-MT3-1.8B-Q4_K_M.gguf";
const MODEL_FILE_SIZE = 1348432160;
const MODEL_SHA256 = "bae6e591103654ff43ef0de7d1492f6e6df1f955505f6bb2cc52e86fc399a942";

const RUNTIME_BUILD = "b11215";
const VULKAN_ZIP_NAME = "llama-b11215-bin-win-vulkan-x64.zip";
const VULKAN_ZIP_SIZE = 33062223;
const VULKAN_ZIP_SHA256 = "6c76033b5589b663e6e08b2f4b5038ce5a2c53e189d50f74a2346b622aa9e871";
const CPU_ZIP_NAME = "llama-b11215-bin-win-cpu-x64.zip";
const CPU_ZIP_SIZE = 19155029;
const CPU_ZIP_SHA256 = "2b06226f21948dd97aab7057acfbccda167503e27d87d719fdd83dfe0e3ea9cb";

const MODEL_URL_LIST = [
    "https://www.modelscope.cn/models/Tencent-Hunyuan/Hy-MT3-1.8B-GGUF/resolve/master/Hy-MT3-1.8B-Q4_K_M.gguf",
    "https://hf-mirror.com/tencent/Hy-MT3-1.8B-GGUF/resolve/main/Hy-MT3-1.8B-Q4_K_M.gguf",
    "https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/resolve/main/Hy-MT3-1.8B-Q4_K_M.gguf"
];

const VULKAN_URL_LIST = [
    "https://hf-mirror.com/local-factories/runtime-tools/resolve/main/llama.cpp-b11215/llama-b11215-bin-win-vulkan-x64.zip",
    "https://github.com/ggml-org/llama.cpp/releases/download/b11215/llama-b11215-bin-win-vulkan-x64.zip"
];

const CPU_URL_LIST = [
    "https://hf-mirror.com/local-factories/runtime-tools/resolve/main/llama.cpp-b11215/llama-b11215-bin-win-cpu-x64.zip",
    "https://github.com/ggml-org/llama.cpp/releases/download/b11215/llama-b11215-bin-win-cpu-x64.zip"
];

module.exports = {
    MODEL_FILE_NAME,
    MODEL_FILE_SIZE,
    MODEL_SHA256,
    RUNTIME_BUILD,
    VULKAN_ZIP_NAME,
    VULKAN_ZIP_SIZE,
    VULKAN_ZIP_SHA256,
    CPU_ZIP_NAME,
    CPU_ZIP_SIZE,
    CPU_ZIP_SHA256,
    MODEL_URL_LIST,
    VULKAN_URL_LIST,
    CPU_URL_LIST
};
