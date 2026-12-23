const { spawnSync } = require("child_process");
const fs = require("fs");
const os = require("os");
const path = require("path");

const workspaceRoot = path.resolve(__dirname, "..");
const extensionRoot = path.join(workspaceRoot, "tools", "rust-hy-hover");
const packageJson = JSON.parse(fs.readFileSync(path.join(extensionRoot, "package.json"), "utf8"));
const vsixName = "rust-hy-hover-" + packageJson.version + ".vsix";
const vsixPath = path.join(extensionRoot, vsixName);

const copyRecursive = (sourcePath, destPath) => {
    const sourceStat = fs.statSync(sourcePath);
    if (sourceStat.isDirectory()) {
        fs.mkdirSync(destPath, { recursive: true });
        for (const entryName of fs.readdirSync(sourcePath)) {
            if (entryName.endsWith(".vsix")) {
                continue;
            }
            copyRecursive(path.join(sourcePath, entryName), path.join(destPath, entryName));
        }
        return;
    }
    fs.mkdirSync(path.dirname(destPath), { recursive: true });
    fs.copyFileSync(sourcePath, destPath);
};

const stagingRoot = fs.mkdtempSync(path.join(os.tmpdir(), "rust-hy-hover-"));
const extensionStage = path.join(stagingRoot, "extension");
copyRecursive(extensionRoot, extensionStage);

const manifestText = `<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011">
    <Metadata>
        <Identity Language="en-US" Id="rust-hy-hover" Version="${packageJson.version}" Publisher="local" />
        <DisplayName>Rust Hy Hover</DisplayName>
        <Description xml:space="preserve">Local Hy-MT3 hover translation for Rust</Description>
    </Metadata>
    <Installation>
        <InstallationTarget Id="Microsoft.VisualStudio.Code" />
    </Installation>
    <Dependencies />
    <Assets>
        <Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true" />
    </Assets>
</PackageManifest>
`;

const contentTypesText = `<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
    <Default Extension=".json" ContentType="application/json" />
    <Default Extension=".js" ContentType="application/javascript" />
    <Default Extension=".svg" ContentType="image/svg+xml" />
    <Default Extension=".vsixmanifest" ContentType="text/xml" />
</Types>
`;

fs.writeFileSync(path.join(stagingRoot, "extension.vsixmanifest"), manifestText, "utf8");
fs.writeFileSync(path.join(stagingRoot, "[Content_Types].xml"), contentTypesText, "utf8");

const zipPath = vsixPath + ".zip";

if (fs.existsSync(vsixPath)) {
    fs.unlinkSync(vsixPath);
}
if (fs.existsSync(zipPath)) {
    fs.unlinkSync(zipPath);
}

const packResult = spawnSync("tar", ["-a", "-cf", zipPath, "-C", stagingRoot, "extension.vsixmanifest", "[Content_Types].xml", "extension"], {
    windowsHide: true,
    encoding: "utf8"
});

fs.rmSync(stagingRoot, { recursive: true, force: true });

if (packResult.status !== 0) {
    console.error(packResult.stderr || packResult.stdout || "打包失败");
    process.exit(1);
}

fs.renameSync(zipPath, vsixPath);

console.log(vsixPath);
