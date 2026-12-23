import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);

function run(cmd, cmdArgs) {
    const res = spawnSync(cmd, cmdArgs, { cwd: root, stdio: "inherit" });
    if (res.error) {
        console.error(`[xiao] cannot run ${cmd}: ${res.error.message}`);
        process.exit(1);
    }
    return res.status ?? 1;
}

if (process.env.XIAO_BIN) process.exit(run(process.env.XIAO_BIN, args));

const lock = readFileSync(join(root, "src-xiao", "Cargo.lock"), "utf8");
const source = lock.match(/name = "xiao"\r?\nversion = "[^"]+"\r?\nsource = "git\+([^#"?]+)(?:\?[^#"]*)?#([0-9a-f]{40})"/);
if (!source) {
    console.error("[xiao] cannot find the xiao git source in src-xiao/Cargo.lock: run `cargo generate-lockfile` in src-xiao first, or set XIAO_BIN to a xiao-cli binary when xiao is a path dependency");
    process.exit(1);
}
const [, repo, rev] = source;

const installDir = join(root, ".xiao");
const bin = join(installDir, "bin", process.platform === "win32" ? "xiao.exe" : "xiao");
const manifest = join(installDir, ".crates.toml");
const installed = existsSync(bin) && existsSync(manifest) && readFileSync(manifest, "utf8").includes(`#${rev})`);

if (!installed) {
    console.error(`[xiao] installing xiao-cli ${rev.slice(0, 7)} into .xiao/`);
    const status = run("cargo", ["install", "--quiet", "--locked", "--force", "--git", repo, "--rev", rev, "--root", installDir, "xiao-cli"]);
    if (status !== 0) process.exit(status);
}

process.exit(run(bin, args));
