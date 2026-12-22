import { useEffect, useState } from "react";
import { config, dialog, opener } from "@xiao/api";
import { Button, DiscordIcon, FolderIcon, GitHubIcon, HeartIcon, InfoIcon, Input, isLinux, PageHeader, PathInput, Section, Select, SettingsIcon, type Tab, Tabs, Toggle } from "cissia";

const TABS: Tab[] = [
    { id: "general", label: "General", icon: SettingsIcon, color: "info" },
    { id: "files", label: "Files", icon: FolderIcon, color: "success" },
    { id: "about", label: "About", icon: InfoIcon, color: "pink" },
];

// application_settings defaults, until the backend provides data
const DEFAULTS = {
    boot_startup: false,
    tray_hide: false,
    download_speed_limit: 0,
    app_lang: "en_US",
    stranger_repo_update_check: false,
    game_start_action: 0,
    app_theme: 0,
    default_install_path: "",
    default_compat_runner_path: "",
    default_compat_prefix_path: "",
    compat_runtime_path: "",
    default_addon_path: "",
    xxmi_path: "",
    keqingunlock_path: "",
};

export default function AppSettings({ onBack }: { onBack: () => void }) {
    const [tab, setTab] = useState("general");
    const [tabAnim, setTabAnim] = useState("animate-fadeIn");
    const [settings, setSettings] = useState(DEFAULTS);
    const [version, setVersion] = useState("");

    useEffect(() => { config<{ version: string }>().then((c) => setVersion(c.version)); }, []);

    const update = <K extends keyof typeof DEFAULTS>(key: K, value: (typeof DEFAULTS)[K]) => setSettings({ ...settings, [key]: value });
    const browse = () => dialog.folder();
    // Content slides up when moving to a tab further down the list, down when moving up
    const changeTab = (id: string) => {
        setTabAnim(TABS.findIndex((t) => t.id === id) > TABS.findIndex((t) => t.id === tab) ? "animate-slideUp" : "animate-slideDown");
        setTab(id);
    };

    return (
        <div className="flex-1 flex flex-col h-full overflow-hidden">
            <PageHeader icon={SettingsIcon} title="Application Settings" subtitle="Configure how the launcher behaves" onBack={onBack} backLabel="Back" />
            <div className="flex flex-1 overflow-hidden">
                <Tabs tabs={TABS} activeTab={tab} onTabChange={changeTab} />
                <div key={tab} className={`flex-1 overflow-y-auto p-8 scrollbar-thin scrollbar-thumb-white/20 hover:scrollbar-thumb-white/30 scrollbar-track-transparent ${tabAnim}`}>
                    {tab === "general" && (
                        <>
                            <Section title="General">
                                <Toggle label="Start on boot" description="Start the launcher when you log in." checked={settings.boot_startup} onChange={(val) => update("boot_startup", val)} />
                                <Toggle label="Hide to tray" description="Closing the window hides the launcher to the system tray." checked={settings.tray_hide} onChange={(val) => update("tray_hide", val)} />
                                <Select label="On game start" description="What the launcher does when a game starts." value={`${settings.game_start_action}`} onChange={(val) => update("game_start_action", Number(val))} options={[
                                    { value: "0", label: "Exit" },
                                    { value: "1", label: "Keep open" },
                                    { value: "2", label: "Minimize" },
                                ]} />
                            </Section>
                            <Section title="Customization">
                                <Select label="Language" description="Language of the launcher." value={settings.app_lang} onChange={(val) => update("app_lang", val)} options={[{ value: "en_US", label: "English" }]} />
                                <Select label="Theme" description="Colour of the launcher." value={`${settings.app_theme}`} onChange={(val) => update("app_theme", Number(val))} options={[
                                    { value: "0", label: "Accent" },
                                    { value: "1", label: "Info" },
                                    { value: "2", label: "Success" },
                                    { value: "3", label: "Warning" },
                                    { value: "4", label: "Caution" },
                                    { value: "5", label: "Danger" },
                                    { value: "6", label: "Soft" },
                                    { value: "7", label: "Deep" },
                                    { value: "8", label: "Discord" },
                                    { value: "9", label: "Pink" },
                                    { value: "10", label: "Emerald" },
                                ]} />
                            </Section>
                            <Section title="Downloads">
                                <Toggle label="Update third party repositories" description="Check third party repositories for updates on startup." checked={settings.stranger_repo_update_check} onChange={(val) => update("stranger_repo_update_check", val)} />
                                <Input label="Speed limit" description="Maximum download speed in KB/s, 0 means unlimited." type="number" min={0} value={settings.download_speed_limit} onChange={(e) => update("download_speed_limit", Number(e.target.value))} />
                            </Section>
                        </>
                    )}

                    {tab === "files" && (
                        <>
                            <Section title="Games">
                                <PathInput label="Default install location" description="Where new games are installed." value={settings.default_install_path} onChange={(val) => update("default_install_path", val)} onBrowse={browse} />
                            </Section>
                            <Section title="Addons">
                                <PathInput label="Addons location" description="Where addons are installed." value={settings.default_addon_path} onChange={(val) => update("default_addon_path", val)} onBrowse={browse} />
                                <PathInput label="XXMI location" description="Where XXMI is installed." value={settings.xxmi_path} onChange={(val) => update("xxmi_path", val)} onBrowse={browse} />
                                <PathInput label="KeqingUnlock location" description="Where KeqingUnlock is installed." value={settings.keqingunlock_path} onChange={(val) => update("keqingunlock_path", val)} onBrowse={browse} />
                            </Section>
                            {isLinux && (
                                <Section title="Compatibility">
                                    <PathInput label="Runners location" description="Where compatibility runners are installed." value={settings.default_compat_runner_path} onChange={(val) => update("default_compat_runner_path", val)} onBrowse={browse} />
                                    <PathInput label="Prefixes location" description="Where Wine prefixes for games are created." value={settings.default_compat_prefix_path} onChange={(val) => update("default_compat_prefix_path", val)} onBrowse={browse} />
                                    <PathInput label="Runtimes location" description="Where Steam Linux Runtimes are installed." value={settings.compat_runtime_path} onChange={(val) => update("compat_runtime_path", val)} onBrowse={browse} />
                                </Section>
                            )}
                        </>
                    )}

                    {tab === "about" && (
                        <div className="relative flex flex-col items-center justify-center h-full text-center p-8 overflow-hidden">
                            <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-64 h-64 bg-pink-500/10 rounded-full blur-3xl pointer-events-none" />
                            <img src="/launcher-icon.png" className="w-32 h-32 mb-6 rounded-3xl animate-bounce-slow hover:scale-105 transition-transform duration-500" alt="Twintail Launcher" />
                            <h1 className="text-4xl font-black mb-2"><span className="bg-linear-to-r from-pink-300 via-purple-400 to-violet-500 bg-clip-text text-transparent">Twintail</span> <span className="text-white">Launcher</span></h1>
                            <p className="mb-8 text-zinc-300">
                                Version: <span className="text-purple-400 font-bold">{version}</span> | Branch: <span className="text-orange-400 font-bold">{__GIT_BRANCH__}</span> | Commit: <span className="text-cyan-400 font-bold">{__COMMIT_HASH__}</span>
                            </p>
                            <div className="grid grid-cols-1 md:grid-cols-2 gap-4 max-w-lg w-full">
                                <Button variant="surface" className="flex items-center justify-center gap-2" onClick={() => opener.openUrl("https://github.com/TwintailTeam/TwintailLauncher")}>
                                    <GitHubIcon className="w-5 h-5" />
                                    GitHub
                                </Button>
                                <Button variant="surface" className="flex items-center justify-center gap-2" onClick={() => opener.openUrl("https://discord.gg/nDMJDwuj7s")}>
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
