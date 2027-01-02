import { useEffect, useState } from "react";
import { invoke, listen } from "@xiao/api";
import {
    Background,
    Banner,
    Button,
    DialogOverlay,
    CalendarIcon,
    ClockIcon,
    DiscordIcon,
    DownloadIcon,
    FolderOpenIcon,
    HandHeartIcon,
    HomeIcon,
    IconTile,
    InfoOverlay,
    isLinux,
    KofiIcon,
    LiberapayIcon,
    OpenCollectiveIcon,
    PageBackdrop,
    PageOverlay,
    PlayIcon,
    PopupOverlay,
    SettingsIcon,
    Tooltip,
    SidebarItem,
    type Tone,
    UploadIcon,
    WarningIcon,
    WineIcon,
    formatLastPlayed,
    formatPlaytime
} from "cissia";
import AppSettings from "./pages/app_settings";
import Homepage from "./pages/homepage";
import RunnersPage from "./pages/runners";
import DownloadGame from "./popups/download_game";
import InstallSettings from "./popups/install_settings";
import type { Game, Install, InstallInfo, Page, Popup, Prompt } from "./types";
import EditInstall from "./popups/edit_install";

const DONATE_LINKS = [
    { name: "Open Collective", url: "https://opencollective.com/twintaillauncher", icon: OpenCollectiveIcon },
    { name: "Ko-fi", url: "https://ko-fi.com/twintailteam", icon: KofiIcon },
    { name: "Liberapay", url: "https://liberapay.com/TwintailTeam", icon: LiberapayIcon },
];

export default function App() {
    const [page, setPage] = useState<Page>("");
    const [popup, setPopup] = useState<Popup>("");

    const togglePage = (next: Page) => changePage(page === next ? "" : next);
    const changePage = (next: Page) => {
        (document.activeElement as HTMLElement | null)?.blur();
        if (next) setDonateOpen(false);
        setPage(next || selectedRegion ? next : "home");
    };

    // === App important states ===
    const [launcherState, setLauncherState] = useState<Record<string, any>>({});
    const [prompt, setPrompt] = useState<Prompt | null>(null);
    useEffect(() => {
        const unlisten = listen<Record<string, any>>("launcher://state", setLauncherState);
        invoke<Record<string, any>>("get_launcher_state").then(setLauncherState);
        return () => { unlisten.then((stop) => stop()); };
    }, []);
    useEffect(() => {
        const unlisten = listen<Prompt>("launcher://prompt", setPrompt);
        return () => { unlisten.then((stop) => stop()); };
    }, []);
    useEffect(() => {
        const unlisten = listen<typeof applicationSettings>("launcher://application-settings", setApplicationSettings);
        return () => { unlisten.then((stop) => stop()); };
    }, []);
    // === App important states ===

    // === Donation reminder ===
    const [donateOpen, setDonateOpen] = useState(false);
    const [donatePing, setDonatePing] = useState(false);
    useEffect(() => { if (!donateOpen) setDonatePing(false); }, [donateOpen]);
    useEffect(() => {
        const unlisten = listen("launcher://donate", () => { setDonateOpen(true); setDonatePing(true); });
        return () => { unlisten.then((stop) => stop()); };
    }, []);
    useEffect(() => {
        if (!donateOpen) return;
        const onKey = (event: KeyboardEvent) => { if (event.key === "Escape") setDonateOpen(false); };
        window.addEventListener("keydown", onKey);
        return () => window.removeEventListener("keydown", onKey);
    }, [donateOpen]);
    // === Donation reminder ===

    // === Application settings ===
    const [applicationSettings, setApplicationSettings] = useState<Record<string, any>>({});
    const theme: Tone = applicationSettings.theme ?? "accent";
    useEffect(() => { invoke<Record<string, any>>("get_app_settings").then(setApplicationSettings); }, []);
    const updateSetting = (key: string, value: boolean | number | string) => {
        setApplicationSettings({ ...applicationSettings, [key]: value });
        invoke<Record<string, any>>("set_app_settings", { key, value }).then(setApplicationSettings).catch((e) => {
            console.error(e);
            setApplicationSettings(applicationSettings);
        });
    };
    // === Application settings ===

    // === Games list ===
    const [games, setGames] = useState<Game[]>([]);
    const [selectedManifest, setSelectedManifest] = useState("");
    const selectedRegion = games.flatMap((game) => game.regions).find((region) => region.id === selectedManifest);
    useEffect(() => {
        const load = () => invoke<Game[]>("get_games").then(setGames);
        load();
        const unlisten = listen("launcher://repository-sync", load);
        return () => { unlisten.then((stop) => stop()); };
    }, []);
    useEffect(() => preconnectAssetHosts(games), [games]);
    const background = page === "home" ? undefined : selectedRegion;
    // === Games list ===

    // === Installs ===
    const [installs, setInstalls] = useState<Install[]>([]);
    const [existingInstall, setExistingInstall] = useState(false);
    const [install, setInstall] = useState<InstallInfo | null>(null);
    const selectInstall = (id: string) => invoke<InstallInfo>("get_install", { id }).then((info) => { setInstall(info); setSelectedManifest(info.install.manifest); }).catch(console.error);
    useEffect(() => { invoke<Install[]>("get_installs").then((list) => { setInstalls(list); if (list[0]) selectInstall(list[0].id); else setPage("home"); }).catch(console.error); }, []);
    // === Installs ===

    return (
        <main className="group/main relative isolate w-full h-screen flex flex-row overflow-hidden select-none">
            <Background live={applicationSettings.disable_live_backgrounds === 0 ? background?.live_background : undefined} still={install && background ? install.install.background || background.background : background?.background} tone={theme} pageOpen={page !== "" || popup !== ""} />
            <PageBackdrop open={page !== ""} />

            {launcherState.offline || launcherState.slow ? (
                <Banner tone="warning" icon={<WarningIcon className="w-4 h-4 text-amber-900" />}>
                    {launcherState.offline ? "Offline mode" : "Limited mode"}, downloads unavailable
                </Banner>
            ) : launcherState.update_available ? (
                <Banner variant="solid" tone={theme} icon={<UploadIcon className="w-4 h-4 text-white shrink-0" />}>
                    A new version of the launcher is available
                </Banner>
            ) : null}

            <nav className="relative z-40 h-full w-16 p-2 bg-black/50 flex flex-col items-center">
                <div className="flex items-center justify-center h-16">
                    <SidebarItem icon={HomeIcon} tone={theme} label="Home" active={page === "home"} onClick={() => togglePage("home")} />
                </div>
                <div className="w-full h-px bg-linear-to-r from-transparent via-white/20 to-transparent" />
                <div className="flex flex-col shrink items-center gap-3 py-2 overflow-y-auto scrollbar-none">
                    {installs.map((entry) => (
                        <IconTile key={entry.id} id={entry.id} icon={entry.icon} name={entry.name} tone={theme} onSelect={() => { selectInstall(entry.id); setPage(""); }} />
                    ))}
                </div>
                <div className="mt-auto flex flex-col items-center gap-4">
                    <div className="w-full h-px bg-linear-to-r from-transparent via-white/20 to-transparent" />
                    <SidebarItem variant="queue" icon={DownloadIcon} tone={theme} label="Downloads" active={page === "downloads"} onClick={() => togglePage("downloads")} />
                    {isLinux && (
                        <SidebarItem icon={WineIcon} tone={theme} label="Runner Manager" active={page === "runners"} onClick={() => togglePage("runners")} />
                    )}
                    <SidebarItem icon={SettingsIcon} tone={theme} label="Application Settings" active={page === "app_settings"} onClick={() => togglePage("app_settings")} />
                    <SidebarItem icon={DiscordIcon} tone={theme} label="Discord" onClick={() => invoke("opener", { type: "url", target: "https://discord.gg/nDMJDwuj7s" })} />
                    <div className="relative">
                        <SidebarItem variant="queue" icon={HandHeartIcon} tone={theme} label="Donate" hasActivity={donatePing} tooltipDisabled={donateOpen} active={donateOpen} onClick={() => { if (!donateOpen) changePage(""); setDonateOpen(!donateOpen); }} />
                        <div className={`absolute left-full top-1/2 -translate-y-1/2 ml-5 flex flex-row items-center gap-2 px-3 py-2 rounded-2xl border border-white/10 bg-black/50 shadow-2xl transition-[opacity,clip-path] duration-300 ease-out ${donateOpen ? "opacity-100 [clip-path:inset(0_0%_0_-10px)]" : "opacity-0 [clip-path:inset(0_100%_0_-10px)] pointer-events-none"}`}>
                            <div className="absolute right-full top-1/2 -translate-y-1/2 w-2 h-4 bg-black/50 [clip-path:polygon(100%_0,0_50%,100%_100%)]" />
                            {DONATE_LINKS.map(({ name, url, icon }) => (
                                <SidebarItem key={name} icon={icon} tone={theme} label={name} tooltipDisabled onClick={() => { setDonateOpen(false); invoke("opener", { type: "url", target: url }); }} />
                            ))}
                        </div>
                    </div>
                </div>
            </nav>

            <InfoOverlay visible={selectedRegion !== undefined && page === "" && popup === ""} title={install ? install.install.name : selectedRegion?.display_name} icon={install ? install.install.icon || selectedRegion?.icon : selectedRegion?.icon}
                subtitle={selectedRegion && (install ? [`v${install.install.version}`, selectedRegion.region] : [`v${selectedRegion.latest_version}`, selectedRegion.region, selectedRegion.developer, selectedRegion.publisher !== selectedRegion.developer && selectedRegion.publisher]).filter(Boolean).join(" | ")}
                badge={install?.update_available && !install.template.settings.ignore_updates && !install.steam_imported ? "Update Available" : undefined} />
            <InfoOverlay variant="stats" visible={install !== null && page === "" && popup === ""} items={[
                { icon: ClockIcon, label: "Play Time", value: formatPlaytime(install?.install.total_play_time, { hour: "hour", hours: "hours", minute: "minute", minutes: "minutes" }) },
                { icon: CalendarIcon, label: "Last Played", value: formatLastPlayed(install?.install.last_play_time, { never: "Never", today: "Today", yesterday: "Yesterday" }) },
            ]} />

            <div className={`absolute bottom-8 right-16 flex flex-row gap-4 transition-[opacity,translate] duration-200 ${page === "" && popup === "" && selectedRegion ? "opacity-100 translate-y-0" : "opacity-0 translate-y-2 pointer-events-none"}`} aria-hidden={page !== "" || !selectedRegion}>
                {install && (
                    <Tooltip text="Game Settings" side="top" asChild>
                        <Button variant="round" tone={theme} className="self-start" onClick={() => setPopup("install_settings")}>
                            <SettingsIcon className="w-8 h-8 text-white" />
                        </Button>
                    </Tooltip>
                )}
                <div className="flex flex-col items-center gap-1">
                    <Button variant="hero" tone={theme} shimmer onClick={() => { if (!install) { setExistingInstall(false); setPopup("install_game"); } }}>
                        {install ? <PlayIcon className="w-5 h-5 md:w-6 md:h-6 text-white/90 ml-1" fill="currentColor" /> : <DownloadIcon className="w-5 h-5 md:w-6 md:h-6 text-white/90" />}
                        <span className="font-semibold text-lg md:text-xl text-white tracking-wide">{install ? "Play" : "Download"}</span>
                    </Button>
                    {!install && (
                        <Button variant="overlayChip" style={{ textShadow: "0 1px 3px rgba(0,0,0,0.8)" }} onClick={() => { setExistingInstall(true); setPopup("install_game"); }}>
                            <FolderOpenIcon className="w-3.5 h-3.5" />
                            <span className="uppercase tracking-wider group-hover:underline underline-offset-2">Use existing install</span>
                        </Button>
                    )}
                </div>
            </div>

            <PopupOverlay open={popup !== ""} onClose={() => setPopup("")}>
                {selectedRegion && popup === "install_game" && (
                    <DownloadGame key={`${existingInstall}-${selectedRegion.id}`} regionId={selectedRegion.id} applicationSettings={applicationSettings} isExistingInstall={existingInstall} theme={theme} onClose={() => setPopup("")} onInstallAdd={(entry) => { setInstalls([...installs, entry]); selectInstall(entry.id); requestAnimationFrame(() => document.getElementById(entry.id)?.focus()); }} onManageRunners={() => { setPopup(""); changePage("runners"); }} />
                )}
                {install && popup === "install_settings" && (
                    <InstallSettings key={install.install.id} info={install} liveBackgrounds={applicationSettings.disable_live_backgrounds === 0} theme={theme} onClose={() => setPopup("")} onSaved={setInstall} onUninstalled={() => { setPopup(""); const rest = installs.filter((entry) => entry.id !== install.install.id); setInstalls(rest); if (rest[0]) { selectInstall(rest[0].id); requestAnimationFrame(() => document.getElementById(rest[0].id)?.focus()); } else { setInstall(null); setSelectedManifest(games[0]?.regions[0]?.id ?? ""); } }} onEdit={() => setPopup("edit_install")} onManageRunners={() => { setPopup(""); changePage("runners"); }} />
                )}
                {install && popup === "edit_install" && (
                    <EditInstall key={install.install.id} info={install} theme={theme} onClose={() => setPopup("install_settings")} onSaved={(saved) => { setInstall({ ...install, ...saved }); setInstalls(installs.map((entry) => entry.id === install.install.id ? { ...entry, name: saved.install.name, icon: saved.install.icon } : entry)); }} />
                )}
            </PopupOverlay>

            {prompt !== null && (
                <DialogOverlay open tone={theme} type={prompt.type} title={prompt.title} message={prompt.message} onClose={() => setPrompt(null)} buttons={prompt.buttons.map((button) => ({ label: button.label, variant: button.variant, onClick: button.choice === "" ? undefined : () => { invoke("answer_prompt", { kind: prompt.kind, choice: button.choice }).catch(console.error); } }))} />
            )}

            <PageOverlay open={page === "home"} onClose={() => changePage("")}>
                <Homepage games={games} theme={theme} onSelect={(region) => { setSelectedManifest(region.id); setInstall(null); setPage(""); }} onBack={selectedRegion ? () => changePage("") : undefined} />
            </PageOverlay>

            <PageOverlay open={page === "runners"} onClose={() => changePage("")}>
                <RunnersPage open={page === "runners"} theme={theme} onBack={() => changePage("")} />
            </PageOverlay>

            <PageOverlay open={page === "app_settings"} onClose={() => changePage("")}>
                <AppSettings applicationSettings={applicationSettings} theme={theme} update={updateSetting} onBack={() => changePage("")} />
            </PageOverlay>
        </main>
    );
}

function preconnectAssetHosts(games: Game[]) {
    const urls: string[] = games.flatMap((game) => game.regions.flatMap((region) => [region.icon, region.hero, region.background, region.live_background])).filter(Boolean);
    const origins = new Set(urls.flatMap((url) => { try { return [new URL(url).origin]; } catch { return []; } }));
    for (const origin of origins) {
        if (document.head.querySelector(`link[rel="preconnect"][href="${origin}"]`)) continue;
        for (const rel of ["dns-prefetch", "preconnect"]) {
            const link = document.createElement("link");
            link.rel = rel;
            link.href = origin;
            document.head.appendChild(link);
        }
    }
}
