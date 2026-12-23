const { spawnSync } = require("child_process");
const path = require("path");

const workspaceRoot = path.resolve(__dirname, "..");
const packScript = path.join(__dirname, "pack-rust-hy-hover.js");
const packResult = spawnSync(process.execPath, [packScript], {
    cwd: workspaceRoot,
    encoding: "utf8"
});

if (packResult.status !== 0) {
    console.error(packResult.stderr || packResult.stdout || "打包失败");
    process.exit(1);
}

const vsixPath = (packResult.stdout || "").trim().split(/\r?\n/).pop();
const cursorCommand = process.platform === "win32" ? "cursor.cmd" : "cursor";
const installResult = spawnSync(cursorCommand, ["--install-extension", vsixPath], {
    cwd: workspaceRoot,
    encoding: "utf8",
    shell: true
});

if (installResult.stdout) {
    process.stdout.write(installResult.stdout);
}
if (installResult.stderr) {
    process.stderr.write(installResult.stderr);
}
if (installResult.status !== 0) {
    process.exit(installResult.status || 1);
}

console.log("插件已安装。需要重新加载窗口后才会首次下载模型。");
