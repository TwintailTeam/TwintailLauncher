import { type ReactNode, useEffect, useState } from "react";
import { dialog, invoke } from "@xiao/api";
import { Button, ClockIcon, ImageIcon, FolderIcon, FolderOpenIcon, Input, isLinux, Panel, PathInput, PlayIcon, Section, Select, SettingsIcon, SlidersIcon, SteamIcon, type Tab, Tabs, TerminalIcon, Toggle, type Tone, TrashIcon, WarningIcon, WineIcon, WrenchIcon } from "cissia";
import type { InstallInfo } from "../types";

const LAUNCH_VARS = [
    "Available variables:",
    "- %steamrt% = SteamLinuxRuntime binary (Usage: %steamrt% --verb=waitforexitandrun -- %reaper%)",
    "- %reaper% = Process reaper binary (Usage: %reaper% SteamLaunch AppId=0 -- %runner%)",
    "- %appid% = Get designated appid to pass to reaper argument",
    "- %runner% = Call proton binary",
    "- %game_exe% = Points to game executable",
    "- %runner_dir% = Path of current runner (not a binary, you can append any binary from this folder)",
    "- %prefix% = Path to root of runner prefix location field",
    "- %install_dir% = Path to game install location field",
    "- %steamrt_path% = Path to SteamLinuxRuntime folder (you can append other binaries from the folder)",
];

const GAMESCOPE_ARGS = [
    "Available arguments:",
    "- -w / -h = Resolution of game window. If -h is specified but -w is not 16:9 aspect ratio is assumed. Defaults to the values specified in -W and -H",
    "- -W / -H = Resolution of gamescope. Resizing gamescope window will update these settings. Ignored in embedded mode. If -H is specified but -W is not 16:9 aspect ratio is assumed. Defaults to 1280×720",
    "- -r = Framerate limit for the game. Specified in frames per second. Defaults to unlimited",
    "- -o = Framerate limit for the game when unfocused. Specified in frames per second. Defaults to unlimited",
    "- -F = Upscaling mode for the game. AMD FidelityFX Super Resolution 1.0 is used when set to fsr, NVIDIA Image Scaling 1.0.3 is used when set to nis",
    "- -S = Scaling option for gamescope, Can be set to either integer or stretch, when set to stretch the game will fill the window. (e.g. 4:3 to 16:9)",
    "- -b = Create a borderless window",
    "- -f = Create a fullscreen window",
    "For more options check gamescope --help",
].join("\n");

export default function InstallSettings({ installId, liveBackgrounds, theme, onClose, onSaved, onUninstalled, onEdit, onManageRunners }: { installId: string; liveBackgrounds: boolean; theme: Tone; onClose: () => void; onSaved: (info: InstallInfo) => void; onUninstalled: () => void; onEdit: () => void; onManageRunners: () => void }) {
    const [info, setInfo] = useState<InstallInfo | null>(null);
    const install = info?.install ?? { id: installId };
    const flags = info?.manifest.feature_flags ?? {};
    const [tab, setTab] = useState("general");
    const [tabAnim, setTabAnim] = useState("animate-fadeIn");
    const [closing, setClosing] = useState(false);
    const installPath: string = info?.install.install_path ?? "";
    const prefixPath: string = info?.install.prefix_path ?? "";
    const settings: Record<string, any> = info?.template.settings ?? {};
    const [reviewing, setReviewing] = useState(false);
    const [acknowledged, setAcknowledged] = useState(false);
    const [wipePrefix, setWipePrefix] = useState(false);
    const [keepGameData, setKeepGameData] = useState(false);
    const [uninstalling, setUninstalling] = useState(false);

    useEffect(() => { if (installId) invoke<InstallInfo>("get_install", { id: installId }).then(setInfo).catch(console.error); }, [installId]);

    const runner = (info?.runners ?? []).find((entry) => entry.value === `${settings.runner?.id}|${settings.runner?.version}`);
    const runnerFlags = runner?.feature_flags ?? {};
    const runnerSettings: Record<string, any> = info?.template.runner_settings ?? {};
    const tabs: Tab[] = [
        { id: "general", label: "General", icon: SlidersIcon, color: "info" },
        { id: "launch", label: "Launch Options", icon: PlayIcon, color: "success" },
        { id: "reshade", label: "ReShade", icon: ImageIcon, color: "info" },
        ...(flags.xxmi ? [{ id: "xxmi", label: "XXMI", icon: WrenchIcon, color: "pink" } as Tab] : []),
        ...(flags.keqing_unlock ? [{ id: "fps_unlocker", label: "FPS Unlocker", icon: ClockIcon, color: "caution" } as Tab] : []),
        ...(isLinux && runner ? [{ id: "runner", label: runner.display_name, icon: WineIcon, color: "warning" } as Tab] : []),
        { id: "manage", label: "Manage", icon: FolderIcon, color: "accent" },
        { id: "uninstall", label: "Uninstall", icon: WarningIcon, color: "danger" },
    ];

    const runners = info?.runners ?? [];
    const steamManaged = !!info?.steam_imported;

    const save = (next: InstallInfo, key: string, value: any) => {
        const previous = info;
        setInfo(next);
        invoke<Pick<InstallInfo, "install" | "template">>("set_install", { id: installId, key, value }).then((saved) => { setInfo({ ...next, ...saved }); onSaved({ ...next, ...saved }); }).catch((e) => { console.error(e); setInfo(previous); });
    };
    const updateInstall = (key: string, value: string) => { if (info) save({ ...info, install: { ...info.install, [key]: value } }, key, value); };
    const update = (key: string, value: any) => { if (info) save({ ...info, template: { ...info.template, settings: { ...settings, [key]: value } } }, `settings.${key}`, value); };
    const updateRunner = (key: string, value: any) => { if (info) save({ ...info, template: { ...info.template, runner_settings: { ...runnerSettings, [key]: value } } }, `runner_settings.${key}`, value); };
    const updateRunnerNested = (key: string, value: Record<string, any>) => { if (info) save({ ...info, template: { ...info.template, runner_settings: { ...runnerSettings, [key]: { ...runnerSettings[key], ...value } } } }, `runner_settings.${key}.${Object.keys(value)[0]}`, Object.values(value)[0]); };
    const updateNested = (key: string, value: Record<string, any>) => { if (info) save({ ...info, template: { ...info.template, settings: { ...settings, [key]: { ...settings[key], ...value } } } }, `settings.${key}.${Object.keys(value)[0]}`, Object.values(value)[0]); };
    // TODO: Hook these up to their commands
    const repair = () => {};
    const toggleSteamShortcut = () => {};
    const toggleDesktopShortcut = () => {};
    const openInPrefix = (_binary: string) => {};
    const toggleScenario = (_id: string, _stored: boolean) => {};

    const close = () => { setClosing(true); setTimeout(onClose, 200); };
    const reveal = (path?: string) => { if (path) invoke("opener", { type: "reveal", target: path }).catch(console.error); };
    const tile = (icon: ReactNode, title: string, description: string, onClick: () => void, disabled = false, descriptionClass = "text-zinc-400") => (
        <Button variant="tile" tone={disabled ? "soft" : "normal"} disabled={disabled} onClick={onClick}>
            {icon}
            <div className="flex flex-col">
                <span className="font-bold">{title}</span>
                <span className={`text-xs ${descriptionClass}`}>{description}</span>
            </div>
        </Button>
    );

    return (
        <div className="relative group/install [&:hover_.group\/settings>div:first-child>button]:opacity-100">
            <Panel variant="settings" tone="deep" closing={closing} onClose={close} closeLabel="Close" title={install.name || "Game Settings"} banner={(liveBackgrounds && info?.manifest.live_background) || install.background} icon={install.icon}>
                <div className="flex h-full">
                    <Tabs tabs={tabs} activeTab={tab} onTabChange={(id: string) => {
                        setTabAnim(tabs.findIndex((t) => t.id === id) > tabs.findIndex((t) => t.id === tab) ? "animate-slideUp" : "animate-slideDown");
                        setTab(id);
                    }} />
                    <div key={tab} className={`flex-1 overflow-y-auto p-8 scrollbar-thin scrollbar-thumb-white/20 hover:scrollbar-thumb-white/30 scrollbar-track-transparent ${tabAnim}`}>
                        {tab === "general" && (
                            <>
                                <Section title="General Configuration">
                                    <Select tone={theme} label="Settings Template" description="Settings template this installation uses." value={info?.template.id ?? ""} options={(info?.templates ?? []).map((template) => ({ value: template.id, label: template.name }))} onChange={(val) => { if (info) save(info, "install_template_id", val); }} />
                                    <PathInput tone={theme} label="Install Location" description="Directory where the game is installed." value={installPath} onChange={(val) => updateInstall("install_path", val)} onBrowse={() => dialog.folder({ defaultPath: installPath })} />
                                    <Toggle tone={theme} label="Skip Version Checks" description={steamManaged ? "Updates are managed by Steam for this installation." : "Don't check for game updates."} descriptionClassName={steamManaged ? "text-yellow-300 font-medium" : undefined} disabled={steamManaged} checked={steamManaged || !!settings.ignore_updates} onChange={(val) => { if (!steamManaged) update("ignore_updates", val); }} />
                                    {flags.discord_rpc && <Toggle tone={theme} label="DiscordRPC" description="Show Discord rich presence activity while you are playing the game." checked={!!settings.show_discord_rpc} onChange={(val) => update("show_discord_rpc", val)} />}
                                </Section>
                                {isLinux && (
                                    <Section title="Runner Configuration">
                                        <div className="flex flex-col gap-2">
                                            <Select tone={theme} label="Runner Version" description="Select the Wine/Proton version to use." value={settings.runner ? `${settings.runner.id}|${settings.runner.version}` : ""} options={runners} onChange={(val) => { const [id, version] = val.split("|"); update("runner", { id, version }); }} />
                                            <Button variant="link" tone={theme} className="text-left px-1" onClick={onManageRunners}>→ Manage Runners</Button>
                                        </div>
                                        <PathInput tone={theme} label="Prefix Location" description="Path to the Wine/Proton prefix." value={prefixPath} onChange={(val) => updateInstall("prefix_path", val)} onBrowse={() => dialog.folder({ defaultPath: prefixPath })} />
                                    </Section>
                                )}
                                {isLinux && (
                                    <Section title="Linux Addons">
                                        <Toggle tone={theme} label="MangoHUD" description="Enable the MangoHUD overlay while playing." checked={!!settings.mangohud?.enabled} onChange={(val) => updateNested("mangohud", { enabled: val })} />
                                        <PathInput tone={theme} label="MangoHUD Config" description="MangoHUD configuration file to load." folder={false} extensions={["conf"]} value={settings.mangohud?.config_path ?? ""} onChange={(val) => updateNested("mangohud", { config_path: val })} onBrowse={({ extensions }) => dialog.open({ filters: extensions }).then((paths) => paths[0] ?? null)} />
                                        <Toggle tone={theme} label="Gamescope" description="Enable ValveSoftware's Gamescope." checked={!!settings.gamescope?.enabled} onChange={(val) => updateNested("gamescope", { enabled: val })} />
                                        <Input tone={theme} label="Gamescope Arguments" description="Additional arguments passed to Gamescope." placeholder="-w 1920 -h 1080 -W 3440 -H 1440 -b" helpText={GAMESCOPE_ARGS} value={settings.gamescope?.args ?? ""} onChange={(e) => updateNested("gamescope", { args: e.target.value })} />
                                    </Section>
                                )}
                                {flags.multiple_scenarios_allowed && !!info?.manifest.scenario_config.length && (
                                    <Section title="Scenarios">
                                        {info.manifest.scenario_config.map((scenario) => <Toggle key={scenario.id} tone={theme} label={scenario.name} description={scenario.description} checked={info.manifest.scenarios.includes(scenario.id)} onChange={(val) => toggleScenario(scenario.id, val)} />)}
                                    </Section>
                                )}
                            </>
                        )}

                        {tab === "launch" && (
                            <Section title="Launch Configuration">
                                <Toggle tone={theme} label="Prevent Idle" description="Prevents system from going to idle/screenlock state while playing the game." checked={!!settings.disable_system_idle} onChange={(val) => update("disable_system_idle", val)} />
                                {flags.graphics_api && !!info?.manifest.graphics_api_config.length && (
                                    <Select tone={theme} label="Graphics API" description="Graphics API the game will use." value={settings.graphics_api ?? ""} options={info.manifest.graphics_api_config.map((api) => ({ value: api.engine_argument, label: api.display_name }))} onChange={(val) => update("graphics_api", val)} />
                                )}
                                <Input tone={theme} label="Pre-Launch Command" description="Command executed before the game starts." placeholder={isLinux ? "/bin/bash -c echo hi" : "cmd.exe"} helpText={LAUNCH_VARS.join("\n")} value={settings.pre_launch_command ?? ""} onChange={(e) => update("pre_launch_command", e.target.value)} />
                                <Input tone={theme} label="Launch Command" description="Override the default launch command." placeholder={isLinux ? "%steamrt% --verb=waitforexitandrun -- %reaper% SteamLaunch AppId=%appid% -- %runner% waitforexitandrun %game_exe%" : "Start-Process -FilePath '%game_exe%' -WorkingDirectory '%install_dir%' -Verb RunAs"} helpText={[...LAUNCH_VARS, "- %command% = Default launch command useful for command wrapping tools"].join("\n")} value={settings.launch_command ?? ""} onChange={(e) => update("launch_command", e.target.value)} />
                                <Input tone={theme} label="Launch Arguments" description="Additional arguments passed to the game executable." placeholder="-dx11 -console" value={settings.launch_args ?? ""} onChange={(e) => update("launch_args", e.target.value)} />
                                <Input tone={theme} label="Environment Variables" description="Environment variables set for the game process." placeholder='DXVK_HUD=fps,devinfo;PROTON_LOG=1;SOMETHING="/path/to/thing";' value={settings.env_vars ?? ""} onChange={(e) => update("env_vars", e.target.value)} />
                            </Section>
                        )}

                        {tab === "reshade" && (
                            <Section title="ReShade Configuration">
                                <Toggle tone={theme} label="Enable ReShade" description="Load ReShade post-processing into the game." checked={!!settings.reshade?.enabled} onChange={(val) => updateNested("reshade", { enabled: val })} />
                                <PathInput tone={theme} label="ReShade Config" description="ReShade.ini to load for this installation, empty for the default one." folder={false} extensions={["ini"]} value={settings.reshade?.config_path ?? ""} onChange={(val) => updateNested("reshade", { config_path: val })} onBrowse={({ extensions }) => dialog.open({ filters: extensions }).then((paths) => paths[0] ?? null)} />
                            </Section>
                        )}

                        {tab === "xxmi" && (
                            <Section title="XXMI Configuration">
                                <Toggle tone={theme} label="Enable XXMI" description="Enable and inject the XXMI modding tool." checked={!!settings.xxmi?.enabled} onChange={(val) => updateNested("xxmi", { enabled: val })} />
                                <Toggle tone={theme} label="Show Warnings" description="Show mod parse warnings for debugging broken mods." checked={!!settings.xxmi?.show_warnings} onChange={(val) => updateNested("xxmi", { show_warnings: val ? 1 : 0 })} />
                                <Toggle tone={theme} label="Cache Shaders" description="Enable shader cache of XXMI." checked={!!settings.xxmi?.cache_shaders} onChange={(val) => updateNested("xxmi", { cache_shaders: val })} />
                                <Toggle tone={theme} label="Dump Shaders" description="Enable shader dumping for mod development." checked={!!settings.xxmi?.dump_shaders} onChange={(val) => updateNested("xxmi", { dump_shaders: val })} />
                                <Select tone={theme} label="Hunting Mode" description="Choose how XXMI hunting mode behaves." value={`${settings.xxmi?.hunting_mode ?? 0}`} onChange={(val) => updateNested("xxmi", { hunting_mode: Number(val) })} options={[
                                    { value: "0", label: "Disabled" },
                                    { value: "1", label: "Always enabled" },
                                    { value: "2", label: "Soft disabled" },
                                ]} />
                            </Section>
                        )}

                        {tab === "fps_unlocker" && (
                            <Section title="FPS Unlocker Configuration">
                                <Toggle tone={theme} label="Enable FPS Unlocker" description="Load and inject frame-rate unlocking into the game." checked={!!settings.keqing_unlock?.enabled} onChange={(val) => updateNested("keqing_unlock", { enabled: val })} />
                                <Select tone={theme} label="FPS Target" description="Target frame rate for unlocker." value={settings.keqing_unlock?.fps ?? ""} options={(info?.manifest.keqing_unlock_options ?? []).map((fps) => ({ value: fps, label: fps }))} onChange={(val) => updateNested("keqing_unlock", { fps: val })} />
                            </Section>
                        )}

                        {tab === "runner" && (
                            <Section title={`${runner?.display_name ?? "Runner"} Options`}>
                                {runnerFlags.optiscaler && <Toggle tone={theme} label="OptiScaler" description="Inject OptiScaler to swap the game's upscaler." checked={!!runnerSettings.optiscaler?.enabled} onChange={(val) => updateRunnerNested("optiscaler", { enabled: val })} />}
                                {runnerFlags.optiscaler && runnerFlags.optiscaler_config && <PathInput tone={theme} label="OptiScaler Config" description="OptiScaler.ini to load instead of the default one." folder={false} extensions={["ini"]} value={runnerSettings.optiscaler?.config ?? ""} onChange={(val) => updateRunnerNested("optiscaler", { config: val })} onBrowse={({ extensions }) => dialog.open({ filters: extensions }).then((paths) => paths[0] ?? null)} />}
                                {runnerFlags.optiscaler && runnerFlags.optiscaler_dll_name && <Input tone={theme} label="OptiScaler DLL Name" description="DLL name OptiScaler is loaded as." placeholder="dxgi.dll" value={runnerSettings.optiscaler?.dll_name ?? ""} onChange={(e) => updateRunnerNested("optiscaler", { dll_name: e.target.value })} />}
                                {runnerFlags.hdr && <Toggle tone={theme} label="HDR" description="Enable HDR output." checked={!!runnerSettings.hdr} onChange={(val) => updateRunner("hdr", val)} />}
                                {runnerFlags.low_latency_layer && <Toggle tone={theme} label="Low Latency Layer" description="Enable the Vulkan low latency layer." checked={!!runnerSettings.low_latency_layer} onChange={(val) => updateRunner("low_latency_layer", val)} />}
                                {runnerFlags.local_shader_cache && <Toggle tone={theme} label="Local Shader Cache" description="Keep a separate shader cache for this game." checked={!!runnerSettings.local_shader_cache} onChange={(val) => updateRunner("local_shader_cache", val)} />}
                                {runnerFlags.wine_wayland && <Toggle tone={theme} label="Wine Wayland" description="Run the game with Wine's native Wayland driver." checked={!!runnerSettings.wine_wayland} onChange={(val) => updateRunner("wine_wayland", val)} />}
                                {runnerFlags.dlss_upgrade && <Toggle tone={theme} label="DLSS Upgrade" description="Replace the game's DLSS with a newer version." checked={!!runnerSettings.dlss_upgrade?.enabled} onChange={(val) => updateRunnerNested("dlss_upgrade", { enabled: val })} />}
                                {runnerFlags.dlss_upgrade && <Input tone={theme} label="DLSS Version" description="DLSS version to upgrade to, empty for the latest." value={runnerSettings.dlss_upgrade?.version ?? ""} onChange={(e) => updateRunnerNested("dlss_upgrade", { version: e.target.value })} />}
                                {runnerFlags.fsr4_upgrade && <Toggle tone={theme} label="FSR 4 Upgrade" description="Replace the game's FSR with FSR 4." checked={!!runnerSettings.fsr4_upgrade?.enabled} onChange={(val) => updateRunnerNested("fsr4_upgrade", { enabled: val })} />}
                                {runnerFlags.fsr4_upgrade && <Input tone={theme} label="FSR 4 Version" description="FSR 4 version to upgrade to, empty for the latest." value={runnerSettings.fsr4_upgrade?.version ?? ""} onChange={(e) => updateRunnerNested("fsr4_upgrade", { version: e.target.value })} />}
                                {runnerFlags.fsr4_upgrade && <Input tone={theme} label="FSR 4 Model" description="FSR 4 model to use, empty for the default." value={runnerSettings.fsr4_upgrade?.model ?? ""} onChange={(e) => updateRunnerNested("fsr4_upgrade", { model: e.target.value })} />}
                                {runnerFlags.fsr4_rdna3_upgrade && <Toggle tone={theme} label="FSR 4 on RDNA 3" description="Use FSR 4 on RDNA 3 GPUs." checked={!!runnerSettings.fsr4_rdna3_upgrade} onChange={(val) => updateRunner("fsr4_rdna3_upgrade", val)} />}
                                {runnerFlags.fsr3_upgrade && <Toggle tone={theme} label="FSR 3 Upgrade" description="Replace the game's FSR with FSR 3." checked={!!runnerSettings.fsr3_upgrade} onChange={(val) => updateRunner("fsr3_upgrade", val)} />}
                                {runnerFlags.mlfg_upgrade && <Toggle tone={theme} label="ML Frame Generation Upgrade" description="Upgrade the game's frame generation to ML frame generation." checked={!!runnerSettings.mlfg_upgrade} onChange={(val) => updateRunner("mlfg_upgrade", val)} />}
                                {runnerFlags.xess_upgrade && <Toggle tone={theme} label="XeSS Upgrade" description="Replace the game's XeSS with a newer version." checked={!!runnerSettings.xess_upgrade} onChange={(val) => updateRunner("xess_upgrade", val)} />}
                                {runnerFlags.ffx3_upgrade && <Toggle tone={theme} label="FidelityFX 3 Upgrade" description="Upgrade the game's FidelityFX to version 3." checked={!!runnerSettings.ffx3_upgrade} onChange={(val) => updateRunner("ffx3_upgrade", val)} />}
                                {runnerFlags.ffx4_upgrade && <Toggle tone={theme} label="FidelityFX 4 Upgrade" description="Upgrade the game's FidelityFX to version 4." checked={!!runnerSettings.ffx4_upgrade} onChange={(val) => updateRunner("ffx4_upgrade", val)} />}
                                {runnerFlags.dxvk_lowlatency && <Toggle tone={theme} label="DXVK Low Latency" description="Use the low latency DXVK build." checked={!!runnerSettings.dxvk_lowlatency} onChange={(val) => updateRunner("dxvk_lowlatency", val)} />}
                                {runnerFlags.dxvk_sarek && <Toggle tone={theme} label="DXVK Sarek" description="Use the DXVK Sarek build for older GPUs." checked={!!runnerSettings.dxvk_sarek} onChange={(val) => updateRunner("dxvk_sarek", val)} />}
                                {runnerFlags.dxvk_gplasync && <Toggle tone={theme} label="DXVK GPL Async" description="Use the DXVK GPL Async build." checked={!!runnerSettings.dxvk_gplasync} onChange={(val) => updateRunner("dxvk_gplasync", val)} />}
                                {runnerFlags.x11_exclusive && <Toggle tone={theme} label="X11 Exclusive Fullscreen" description="Let the game take exclusive fullscreen on X11." checked={!!runnerSettings.x11_exclusive} onChange={(val) => updateRunner("x11_exclusive", val)} />}
                                {runnerFlags.wine_fullscreen_fsr && <Toggle tone={theme} label="Wine Fullscreen FSR" description="Upscale lower game resolutions with FSR in fullscreen." checked={!!runnerSettings.wine_fullscreen_fsr?.enabled} onChange={(val) => updateRunnerNested("wine_fullscreen_fsr", { enabled: val })} />}
                                {runnerFlags.wine_fullscreen_fsr && <Select tone={theme} label="FSR Strength" description="Sharpening strength, 0 is the sharpest." value={`${runnerSettings.wine_fullscreen_fsr?.strength ?? 2}`} options={["0", "1", "2", "3", "4", "5"].map((value) => ({ value, label: value }))} onChange={(val) => updateRunnerNested("wine_fullscreen_fsr", { strength: Number(val) })} />}
                                {runnerFlags.wayland_primary_monitor && <Toggle tone={theme} label="Wayland Primary Monitor" description="Open the game on a chosen monitor under Wayland." checked={!!runnerSettings.wayland_primary_monitor?.enabled} onChange={(val) => updateRunnerNested("wayland_primary_monitor", { enabled: val })} />}
                                {runnerFlags.wayland_primary_monitor && <Input tone={theme} label="Monitor" description="Monitor connector name." placeholder="DP-1" value={runnerSettings.wayland_primary_monitor?.monitor ?? ""} onChange={(e) => updateRunnerNested("wayland_primary_monitor", { monitor: e.target.value })} />}
                                {runnerFlags.wayland_cursor_scale && <Toggle tone={theme} label="Wayland Cursor Scale" description="Scale the cursor under Wayland." checked={!!runnerSettings.wayland_cursor_scale?.enabled} onChange={(val) => updateRunnerNested("wayland_cursor_scale", { enabled: val })} />}
                                {runnerFlags.wayland_cursor_scale && <Input tone={theme} type="number" step="0.1" label="Cursor Scale" description="Cursor scale factor." value={runnerSettings.wayland_cursor_scale?.scale ?? 1} onChange={(e) => updateRunnerNested("wayland_cursor_scale", { scale: Number(e.target.value) })} />}
                                {runnerFlags.wayland_window_slicing && <Toggle tone={theme} label="Wayland Window Slicing" description="Enable window slicing under Wayland." checked={!!runnerSettings.wayland_window_slicing} onChange={(val) => updateRunner("wayland_window_slicing", val)} />}
                            </Section>
                        )}

                        {tab === "manage" && (
                            <>
                                <Section title="Manage Installation">
                                    <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                                        {tile(<FolderIcon className="w-6 h-6 text-purple-400" />, "Open Game Folder", "View game files", () => { close(); reveal(installPath); })}
                                        {flags.xxmi && info?.mods_path && tile(<FolderIcon className="w-6 h-6 text-pink-400" />, "Open Mods Folder", "View XXMI mods", () => { close(); reveal(info?.mods_path); })}
                                        {flags.enable_repair && tile(<WrenchIcon className={`w-6 h-6 ${steamManaged ? "text-zinc-500" : "text-orange-400"}`} />, "Repair Game", steamManaged ? "Managed by Steam." : "Verify and fix game", () => { close(); repair(); }, steamManaged, steamManaged ? "text-yellow-300 font-medium" : undefined)}
                                        {install.steam_shortcut_id
                                            ? tile(<TrashIcon className={`w-6 h-6 ${steamManaged ? "text-zinc-500" : "text-blue-400"}`} />, "Remove from Steam", steamManaged ? "Managed by Steam." : "Delete shortcut", toggleSteamShortcut, steamManaged, steamManaged ? "text-yellow-300 font-medium" : undefined)
                                            : tile(<SteamIcon className={`w-6 h-6 ${steamManaged ? "text-zinc-500" : "text-blue-400"}`} />, "Add to Steam", steamManaged ? "Managed by Steam." : "Create shortcut", toggleSteamShortcut, steamManaged, steamManaged ? "text-yellow-300 font-medium" : undefined)}
                                        {install.desktop_shortcut_path
                                            ? tile(<TrashIcon className="w-6 h-6 text-blue-400" />, "Remove from Desktop", "Delete shortcut", toggleDesktopShortcut)
                                            : tile(<FolderOpenIcon className="w-6 h-6 text-blue-400" />, "Add to Desktop", "Create shortcut", toggleDesktopShortcut)}
                                        {info?.manifest.paths.engine_log_path && tile(<TerminalIcon className="w-6 h-6 text-purple-400" />, "Open Engine Log", "View game engine log", () => { close(); reveal(`${installPath}/${info.manifest.paths.engine_log_path}`); })}
                                    </div>
                                </Section>
                                {isLinux && (
                                    <Section title="Manage Runner">
                                        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                                            {tile(<FolderIcon className="w-6 h-6 text-orange-400" />, "Open Runner Folder", "Wine/Proton location", () => { close(); reveal(info?.runner_path); })}
                                            {tile(<FolderIcon className="w-6 h-6 text-yellow-400" />, "Open Prefix Folder", "Wine/Proton prefix location", () => { close(); reveal(prefixPath); })}
                                            {tile(<WrenchIcon className="w-6 h-6 text-orange-400" />, "Repair Prefix", "Verify and fix Wine/Proton prefix", () => { close(); invoke("repair", { type: "prefix", id: installId }).catch(console.error); })}
                                            {tile(<SlidersIcon className="w-6 h-6 text-purple-400" />, "Open Registry Editor", "Open regedit.exe for Wine/Proton prefix", () => { close(); openInPrefix("regedit.exe"); })}
                                            {tile(<SettingsIcon className="w-6 h-6 text-purple-400" />, "Open Control Panel", "Open control.exe for Wine/Proton prefix", () => { close(); openInPrefix("control.exe"); })}
                                            {tile(<TerminalIcon className="w-6 h-6 text-purple-400" />, "Open Command Prompt", "Open cmd.exe for Wine/Proton prefix", () => { close(); openInPrefix("cmd.exe"); })}
                                            {tile(<WineIcon className="w-6 h-6 text-purple-400" />, "Open Wine Config", "Open winecfg.exe for Wine/Proton prefix", () => { close(); openInPrefix("winecfg.exe"); })}
                                        </div>
                                    </Section>
                                )}
                            </>
                        )}

                        {tab === "uninstall" && (
                            <Section title="Danger Zone">
                                <div className="rounded-xl border border-red-500/30 bg-red-950/20 p-5 flex flex-col gap-4">
                                    <div className="flex flex-col gap-1">
                                        <span className="text-red-300 font-semibold">Uninstall Installation</span>
                                        <span className="text-sm text-red-200/70">This removes the selected installation permanently. Use review first to verify exactly what will be deleted.</span>
                                    </div>
                                    {!reviewing ? (
                                        <Button variant="block" tone="soft" onClick={() => { setReviewing(true); setAcknowledged(false); }}>
                                            <TrashIcon className="w-5 h-5" />
                                            <span>Review Uninstall</span>
                                        </Button>
                                    ) : (
                                        <div className="flex flex-col gap-4">
                                            <div className="rounded-lg border border-red-500/30 bg-black/30 p-4 text-sm text-red-100/90">
                                                <p>You are uninstalling {install.name}.</p>
                                                <p className="mt-2">This will delete:</p>
                                                <p className="text-red-200/80">- Game installation files for this install</p>
                                                <p className="text-red-200/80">- Installation-specific tweak settings</p>
                                                {isLinux && wipePrefix && <p className="text-red-200/80">- Runner prefix for this install</p>}
                                                <p className="mt-2">This will not delete:</p>
                                                <p className="text-red-200/80">- Installed runners</p>
                                                {isLinux && !wipePrefix && <p className="text-red-200/80">- Runner prefix (kept unless toggled below)</p>}
                                            </div>
                                            {isLinux && <Toggle tone={theme} label="Delete prefix" description="Also remove the Wine/Proton prefix associated with this installation." checked={wipePrefix} onChange={setWipePrefix} />}
                                            <Toggle tone={theme} label="Keep game data" description="Do not delete game data if you want to import somewhere else." checked={keepGameData} onChange={setKeepGameData} />
                                            <Toggle tone={theme} label="I Understand This Is Permanent" description="This action cannot be undone." checked={acknowledged} onChange={setAcknowledged} />
                                            <div className="flex gap-3">
                                                <Button variant="block" className="flex-1" onClick={() => { setReviewing(false); setAcknowledged(false); }}>Cancel</Button>
                                                <Button variant="block" tone={acknowledged && !uninstalling ? "danger" : "normal"} className="flex-1 flex items-center justify-center gap-2 disabled:text-zinc-500 disabled:hover:bg-zinc-800 disabled:cursor-not-allowed" disabled={!acknowledged || uninstalling} onClick={() => { setUninstalling(true); invoke("uninstall", { type: "install", id: installId, wipe_prefix: wipePrefix, keep_game_data: keepGameData }).then(onUninstalled).catch(console.error).finally(() => setUninstalling(false)); }}>
                                                    <TrashIcon className="w-5 h-5" />
                                                    <span>{uninstalling ? "Uninstalling..." : "Uninstall Installation"}</span>
                                                </Button>
                                            </div>
                                        </div>
                                    )}
                                </div>
                            </Section>
                        )}
                    </div>
                </div>
            </Panel>
            <Button variant="round" tone="soft" onClick={onEdit} title="Edit Installation" className="absolute top-6 right-24 opacity-0 group-hover/install:opacity-100">
                <SettingsIcon className="w-6 h-6 text-white/70 group-hover:text-white" />
            </Button>
        </div>
    );
}
