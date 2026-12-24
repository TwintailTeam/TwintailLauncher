import { defineConfig } from "@rsbuild/core";
import { pluginReact } from "@rsbuild/plugin-react";
// @ts-ignore
import { execSync } from "child_process";

const quiet = { stdio: ["ignore", "pipe", "ignore"] };

const isOwnRepo = () => {
    try {
        return execSync("git rev-parse --show-cdup", quiet).toString().trim() === "";
    } catch {
        return false;
    }
};

const getCommitHash = () => {
    if (!isOwnRepo()) return "unknown";
    try {
        return execSync("git rev-parse --short HEAD", quiet).toString().trim();
    } catch {
        return "unknown";
    }
};

const getBranch = () => {
    if (!isOwnRepo()) return "stable";
    try {
        const branch = execSync("git rev-parse --abbrev-ref HEAD", quiet).toString().trim();
        if (branch !== "HEAD" && branch !== "makepkg") return branch;
        try {
            execSync('git describe --tags --exact-match --match "ttl-v*" HEAD', quiet);
            return "stable";
        } catch {
            return execSync("git rev-parse --abbrev-ref origin/HEAD", quiet).toString().trim().replace(/^origin\//, "");
        }
    } catch {
        return "stable";
    }
};

export default defineConfig({
    plugins: [pluginReact()],
    source: {
        entry: { index: "./src/main.tsx" },
        define: {
            "__COMMIT_HASH__": JSON.stringify(getCommitHash()),
            "__GIT_BRANCH__": JSON.stringify(getBranch()),
        },
    },
    html: {
        template: "./index.html",
        scriptLoading: "module",
        crossorigin: true,
    },
    output: {
        assetPrefix: "./",
        legalComments: "none",
        overrideBrowserslist: ["chrome >= 111", "edge >= 111", "firefox >= 114", "safari >= 16.4"],
        distPath: { js: "assets", jsAsync: "assets", css: "assets", cssAsync: "assets", svg: "assets", font: "assets", image: "assets", media: "assets", assets: "assets", wasm: "assets" },
        filename: { js: "[name]-[contenthash:8].js", css: "[name]-[contenthash:8].css", svg: "[name]-[contenthash:8][ext]", font: "[name]-[contenthash:8][ext]", image: "[name]-[contenthash:8][ext]", media: "[name]-[contenthash:8][ext]", assets: "[name]-[contenthash:8][ext]" },
    },
    splitChunks: false,
    server: {
        host: "localhost",
        port: 1420,
        strictPort: true,
    },
    tools: {
        rspack: { watchOptions: { ignored: ["**/src-xiao/**"] } },
    },
});
