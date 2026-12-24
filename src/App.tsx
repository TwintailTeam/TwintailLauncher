import { useEffect, useState } from "react";
import { invoke, listen } from "@xiao/api";
import {
    Background,
    Banner,
    Button,
    DialogOverlay,
    DiscordIcon,
    DownloadIcon,
    FolderOpenIcon,
    HandHeartIcon,
    HomeIcon,
    InfoOverlay,
    isLinux,
    KofiIcon,
    LiberapayIcon,
    OpenCollectiveIcon,
    PageBackdrop,
    PageOverlay,
    PlayIcon,
    SettingsIcon,
    SidebarItem,
    type Tone,
    UploadIcon,
    WarningIcon,
    WineIcon
} from "cissia";
import AppSettings from "./pages/app_settings";
import Homepage, { type Game } from "./pages/homepage";
import RunnersPage from "./pages/runners";

type Page = "" | "home" | "downloads" | "runners" | "app_settings";

const DONATE_LINKS = [
    { name: "Open Collective", url: "https://opencollective.com/twintaillauncher", icon: OpenCollectiveIcon },
    { name: "Ko-fi", url: "https://ko-fi.com/twintailteam", icon: KofiIcon },
    { name: "Liberapay", url: "https://liberapay.com/TwintailTeam", icon: LiberapayIcon },
];

export default function App() {
    const installed = false;
    const [page, setPage] = useState<Page>(installed ? "" : "home");

    const togglePage = (next: Page) => changePage(page === next ? "" : next);
    const changePage = (next: Page) => {
        (document.activeElement as HTMLElement | null)?.blur();
        if (next) setDonateOpen(false);
        setPage(next || selected ? next : "home");
    };

    // === App important states ===
    const [launcherState, setLauncherState] = useState<Record<string, any>>({});
    const [prompt, setPrompt] = useState("");
    useEffect(() => {
        const unlisten = listen<Record<string, any>>("launcher://state", setLauncherState);
        invoke<Record<string, any>>("get_launcher_state").then(setLauncherState);
        return () => { unlisten.then((stop) => stop()); };
    }, []);
    useEffect(() => {
        const unlisten = listen<{ kind: string }>("launcher://prompt", ({ kind }) => setPrompt(kind));
        return () => { unlisten.then((stop) => stop()); };
    }, []);
    // === App important states ===

    // === Donation reminder ===
    const [donateOpen, setDonateOpen] = useState(false);
    const [donatePing, setDonatePing] = useState(false);
    useEffect(() => { if (!donateOpen) setDonatePing(false); }, [donateOpen]);
    useEffect(() => {
        if (!donateOpen) return;
        const onKey = (event: KeyboardEvent) => { if (event.key === "Escape") setDonateOpen(false); };
        window.addEventListener("keydown", onKey);
        return () => window.removeEventListener("keydown", onKey);
    }, [donateOpen]);
    // === Donation reminder ===

    // === Application settings ===
    const [settings, setSettings] = useState<Record<string, any>>({});
    const theme: Tone = settings.theme ?? "accent";
    useEffect(() => { invoke<Record<string, any>>("get_app_settings").then(setSettings); }, []);
    const updateSetting = (key: string, value: boolean | number | string) => {
        setSettings({ ...settings, [key]: value });
        invoke<Record<string, any>>("set_app_settings", { key, value }).then(setSettings).catch((e) => {
            console.error(e);
            invoke<Record<string, any>>("get_app_settings").then(setSettings);
        });
    };
    // === Application settings ===

    // === Games list ===
    const [games, setGames] = useState<Game[]>([]);
    const [selectedId, setSelectedId] = useState("");
    const selected = games.flatMap((game) => game.regions).find((region) => region.id === selectedId);
    useEffect(() => {
        const load = () => invoke<Game[]>("get_games").then(setGames);
        load();
        const unlisten = listen("launcher://repository-sync", load);
        return () => { unlisten.then((stop) => stop()); };
    }, []);
    useEffect(() => preconnectAssetHosts(games), [games]);
    const background = page === "home" ? undefined : selected;
    // === Games list ===

    return (
        <main className="group/main relative isolate w-full h-screen flex flex-row overflow-hidden select-none">
            <Background live={settings.disable_live_backgrounds === 0 ? background?.live_background : undefined} still={background?.background} tone={theme} pageOpen={page !== ""} />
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
                <div className="flex flex-col shrink items-center gap-3 py-2 overflow-y-auto scrollbar-none">{/* Installs */}</div>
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

            {/* TODO: Installed games show their installed version and an update available badge */}
            <InfoOverlay visible={!!selected && page === ""} title={selected?.display_name} icon={selected?.icon} subtitle={selected && [selected.region, selected.developer, selected.publisher !== selected.developer && selected.publisher].filter(Boolean).join(" | ")} />

            <div className={`absolute bottom-8 right-16 flex flex-row gap-4 transition-[opacity,translate] duration-200 ${page === "" ? "opacity-100 translate-y-0" : "opacity-0 translate-y-2 pointer-events-none"}`} aria-hidden={page !== ""}>
                <div className="flex flex-col items-center gap-1">
                    <Button variant="hero" tone={theme} shimmer>
                        {installed ? <PlayIcon className="w-5 h-5 md:w-6 md:h-6 text-white/90 ml-1" fill="currentColor" /> : <DownloadIcon className="w-5 h-5 md:w-6 md:h-6 text-white/90" />}
                        <span className="font-semibold text-lg md:text-xl text-white tracking-wide">{installed ? "Play" : "Download"}</span>
                    </Button>
                    {!installed && (
                        <Button variant="overlayChip" style={{ textShadow: "0 1px 3px rgba(0,0,0,0.8)" }}>
                            <FolderOpenIcon className="w-3.5 h-3.5" />
                            <span className="uppercase tracking-wider group-hover:underline underline-offset-2">Use existing install</span>
                        </Button>
                    )}
                </div>
            </div>

            <DialogOverlay open={prompt === "tray"} tone={theme} type="confirm" title="Hide to tray?" message={"Keep the launcher running in the system tray when you close the window?\nYou can change this later in Application Settings."} onClose={() => setPrompt("")} buttons={[
                { label: "Exit", variant: "secondary", onClick: () => { invoke<Record<string, any>>("answer_prompt", { kind: "tray", choice: "exit" }); } },
                { label: "Hide to tray", variant: "primary", onClick: () => { invoke<Record<string, any>>("answer_prompt", { kind: "tray", choice: "hide" }).then(setSettings); } },
            ]} />

            <DialogOverlay open={prompt === "donation"} tone={theme} type="info" title="Support Twintail Launcher" message={"Twintail Launcher is free and built by volunteers in their spare time. If it's useful to you, a donation helps keep it going.\nYou can turn these reminders off in Application Settings."} onClose={() => setPrompt("")} buttons={[
                { label: "Don't remind me", variant: "secondary", onClick: () => { invoke<Record<string, any>>("answer_prompt", { kind: "donation", choice: "never" }).then(setSettings); } },
                { label: "Not now", variant: "secondary" },
                { label: "Donate", variant: "primary", onClick: () => { changePage(""); setDonateOpen(true); setDonatePing(true); } },
            ]} />

            <PageOverlay open={page === "home"} onClose={() => changePage("")}>
                <Homepage games={games} theme={theme} onSelect={(region) => { setSelectedId(region.id); setPage(""); }} onBack={selected ? () => changePage("") : undefined} />
            </PageOverlay>

            <PageOverlay open={page === "runners"} onClose={() => changePage("")}>
                <RunnersPage open={page === "runners"} theme={theme} onBack={() => changePage("")} />
            </PageOverlay>

            <PageOverlay open={page === "app_settings"} onClose={() => changePage("")}>
                <AppSettings settings={settings} theme={theme} update={updateSetting} onBack={() => changePage("")} />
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
