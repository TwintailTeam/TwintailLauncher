import { useEffect, useState } from "react";
import { config, dialog, invoke } from "@xiao/api";
import { Button, DiscordIcon, FolderIcon, GitHubIcon, HeartIcon, InfoIcon, Input, isLinux, PageHeader, PathInput, Section, Select, SettingsIcon, type Tab, Tabs, Toggle, type Tone } from "cissia";

const TABS: Tab[] = [
    { id: "general", label: "General", icon: SettingsIcon, color: "info" },
    { id: "files", label: "Files", icon: FolderIcon, color: "success" },
    { id: "about", label: "About", icon: InfoIcon, color: "pink" },
];

export default function AppSettings({ applicationSettings, theme, update, onBack }: { applicationSettings: Record<string, any>; theme: Tone; update: (key: string, value: boolean | number | string) => void; onBack: () => void }) {
    const [tab, setTab] = useState("general");
    const [tabAnim, setTabAnim] = useState("animate-fadeIn");
    const [version, setVersion] = useState("");
    const december = new Date().getUTCMonth() === 11;

    useEffect(() => {
        config<{ version: string }>().then((c) => setVersion(c.version));
    }, []);

    return (
        <div className="flex-1 flex flex-col h-full overflow-hidden">
            <PageHeader icon={SettingsIcon} tone={theme} title="Application Settings" subtitle="Configure how the launcher behaves" onBack={onBack} backLabel="Back" />
            <div className="flex flex-1 overflow-hidden">
                <Tabs tabs={TABS} activeTab={tab} onTabChange={(id: string) => {
                    setTabAnim(TABS.findIndex((t) => t.id === id) > TABS.findIndex((t) => t.id === tab) ? "animate-slideUp" : "animate-slideDown");
                    setTab(id);
                }} />
                <div key={tab} className={`flex-1 overflow-y-auto p-8 scrollbar-thin scrollbar-thumb-white/20 hover:scrollbar-thumb-white/30 scrollbar-track-transparent ${tabAnim}`}>
                    {tab === "general" && (
                        <>
                            <Section title="General">
                                <Toggle tone={theme} label="Donation reminder" description="Show donation reminder." checked={applicationSettings.donation_annoy === 1} onChange={(val) => update("donation_annoy", val)} />
                                <Toggle tone={theme} label="Start on boot" description="Start the launcher when you log in." checked={applicationSettings.boot_startup === 1} onChange={(val) => update("boot_startup", val)} />
                                <Toggle tone={theme} label="Hide to tray" description="Closing the window hides the launcher to the system tray." checked={applicationSettings.tray_hide > 0} onChange={(val) => update("tray_hide", val)} />
                                <Select tone={theme} label="On game start" description="What the launcher does when a game starts." value={`${applicationSettings.game_start_action}`} onChange={(val) => update("game_start_action", Number(val))} options={[
                                    { value: "0", label: "Exit" },
                                    { value: "1", label: "Keep open" },
                                    { value: "2", label: "Minimize" },
                                ]} />
                            </Section>
                            <Section title="Customization">
                                <Select tone={theme} label="Language" description="Language of the launcher." value={applicationSettings.app_lang} onChange={(val) => update("app_lang", val)} options={[
                                    { value: "en_US", label: "English" }
                                ]} />
                                <Select tone={theme} label="Theme" description="Colour of the launcher." value={`${applicationSettings.app_theme}`} onChange={(val) => update("app_theme", Number(val))} options={[
                                    { value: "0", label: "Purple (Default)" },
                                    { value: "1", label: "Blue" },
                                    { value: "2", label: "Grass" },
                                    { value: "3", label: "Orange" },
                                    { value: "4", label: "Yellow" },
                                    { value: "5", label: "Red" },
                                    { value: "6", label: "Frost" },
                                    { value: "7", label: "Gray" },
                                    { value: "8", label: "Blurple" },
                                    { value: "9", label: "Pink" },
                                    { value: "10", label: "Mint" },
                                    { value: "11", label: "White" },
                                ]} />
                                <Toggle tone={theme} label="Disable live backgrounds" description="Show static backgrounds instead of animated ones." checked={applicationSettings.disable_live_backgrounds === 1} onChange={(val) => update("disable_live_backgrounds", val)} />
                            </Section>
                            <Section title="Downloads">
                                <Toggle tone={theme} label="Update third party repositories" description="Check third party repositories for updates." checked={applicationSettings.stranger_repo_update_check === 1} onChange={(val) => update("stranger_repo_update_check", val)} />
                                <Input tone={theme} label="Speed limit" description="Maximum download speed in KB/s, 0 means unlimited." type="number" min={0} value={applicationSettings.download_speed_limit} onChange={(e) => update("download_speed_limit", Number(e.target.value))} />
                            </Section>
                        </>
                    )}

                    {tab === "files" && (
                        <>
                            <Section title="Games">
                                <PathInput tone={theme} label="Default install location" description="Where new games are installed." value={applicationSettings.default_install_path} onChange={(val) => update("default_install_path", val)} onBrowse={() => dialog.folder()} />
                            </Section>
                            <Section title="Addons">
                                <PathInput tone={theme} label="Addons location" description="Where addons are installed." value={applicationSettings.default_addon_path} onChange={(val) => update("default_addon_path", val)} onBrowse={() => dialog.folder()} />
                                <PathInput tone={theme} label="XXMI location" description="Where XXMI is installed." value={applicationSettings.xxmi_path} onChange={(val) => update("xxmi_path", val)} onBrowse={() => dialog.folder()} />
                                <PathInput tone={theme} label="KeqingUnlock location" description="Where KeqingUnlock is installed." value={applicationSettings.keqingunlock_path} onChange={(val) => update("keqingunlock_path", val)} onBrowse={() => dialog.folder()} />
                                <PathInput tone={theme} label="ReShade location" description="Where ReShade is installed." value={applicationSettings.reshade_path} onChange={(val) => update("reshade_path", val)} onBrowse={() => dialog.folder()} />
                            </Section>
                            {isLinux && (
                                <Section title="Compatibility">
                                    <PathInput tone={theme} label="Runners location" description="Where compatibility runners are installed." value={applicationSettings.default_compat_runner_path} onChange={(val) => update("default_compat_runner_path", val)} onBrowse={() => dialog.folder()} />
                                    <PathInput tone={theme} label="Prefixes location" description="Where Wine prefixes for games are created." value={applicationSettings.default_compat_prefix_path} onChange={(val) => update("default_compat_prefix_path", val)} onBrowse={() => dialog.folder()} />
                                    <PathInput tone={theme} label="Runtimes location" description="Where Steam Linux Runtimes are installed." value={applicationSettings.compat_runtime_path} onChange={(val) => update("compat_runtime_path", val)} onBrowse={() => dialog.folder()} />
                                </Section>
                            )}
                        </>
                    )}

                    {tab === "about" && (
                        <div className="relative flex flex-col items-center justify-center h-full text-center p-8 overflow-hidden">
                            <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-64 h-64 bg-pink-500/10 rounded-full blur-3xl pointer-events-none" />
                            <img src={december ? "/jolly.png" : "/launcher-icon.png"} className="w-32 h-32 mb-6 rounded-3xl animate-bounce-slow hover:scale-105 transition-transform duration-500" alt={december ? "Jollytail Launcher" : "Twintail Launcher"} />
                            <h1 className="text-4xl font-black mb-2"><span className="bg-linear-to-r from-pink-300 via-purple-400 to-violet-500 bg-clip-text text-transparent">{december ? "Jollytail" : "Twintail"}</span> <span className="text-white">Launcher</span></h1>
                            <p className="mb-8 text-zinc-300">
                                Version: <span className="text-purple-400 font-bold">{version}</span> | Branch: <span className="text-orange-400 font-bold">{__GIT_BRANCH__}</span> | Commit: <span className="text-cyan-400 font-bold">{__COMMIT_HASH__}</span>
                            </p>
                            <div className="grid grid-cols-1 md:grid-cols-2 gap-4 max-w-lg w-full">
                                <Button variant="surface" className="flex items-center justify-center gap-2" onClick={() => invoke("opener", { type: "url", target: "https://github.com/TwintailTeam/TwintailLauncher" })}>
                                    <GitHubIcon className="w-5 h-5" />
                                    GitHub
                                </Button>
                                <Button variant="surface" className="flex items-center justify-center gap-2" onClick={() => invoke("opener", { type: "url", target: "https://discord.gg/nDMJDwuj7s" })}>
                                    <DiscordIcon className="w-5 h-5" />
                                    Discord
                                </Button>
                            </div>
                            <p className="mt-12 text-sm text-zinc-400 font-medium tracking-wide flex items-center justify-center gap-1">
                                Built with <HeartIcon className="w-6 h-6 text-purple-500" fill="currentColor" /> by TwintailTeam
                            </p>
                        </div>
                    )}
                </div>
            </div>
        </div>
    );
}
