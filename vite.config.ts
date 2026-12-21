import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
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
    plugins: [react(), tailwindcss()],
    base: "./",
    clearScreen: false,
    server: {
        port: 1420,
        strictPort: true,
        warmup: {
            clientFiles: ["./index.html", "./src/main.tsx"],
        },
        watch: {
            ignored: ["**/src-xiao/**"],
        },
    },
    define: {
        "__COMMIT_HASH__": JSON.stringify(getCommitHash()),
        "__GIT_BRANCH__": JSON.stringify(getBranch()),
    },
});
