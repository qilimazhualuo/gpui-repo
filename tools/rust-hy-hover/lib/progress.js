const clampPercent = (percentValue) => {
    if (!Number.isFinite(percentValue)) {
        return 0;
    }
    return Math.max(0, Math.min(100, percentValue));
};

const notifyProgress = (progressReporter, messageText, percentValue) => {
    if (!progressReporter) {
        return;
    }
    progressReporter({
        message: messageText,
        percent: clampPercent(percentValue)
    });
};

const readProgressMessage = (progressInfo) => {
    if (!progressInfo) {
        return "";
    }
    if (typeof progressInfo === "string") {
        return progressInfo;
    }
    return progressInfo.message || "";
};

const mapBytePercent = (receivedBytes, totalBytes, startPercent, endPercent) => {
    if (!totalBytes) {
        return startPercent;
    }
    const ratio = Math.max(0, Math.min(receivedBytes / totalBytes, 1));
    return startPercent + (endPercent - startPercent) * ratio;
};

module.exports = {
    clampPercent,
    notifyProgress,
    readProgressMessage,
    mapBytePercent
};
