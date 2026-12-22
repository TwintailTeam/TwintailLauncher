import { useState } from "react";
import { opener } from "@xiao/api";
import {
    Banner,
    Button,
    DiscordIcon,
    DownloadIcon,
    FolderOpenIcon,
    HeartIcon,
    HomeIcon,
    isLinux,
    KofiIcon,
    LiberapayIcon,
    OpenCollectiveIcon,
    PageOverlay,
    PlayIcon,
    SettingsIcon,
    SidebarItem,
    UploadIcon,
    WarningIcon,
    WineIcon
} from "cissia";
import AppSettings from "./pages/app_settings";

type Page = "" | "home" | "downloads" | "runners" | "app_settings";

const DONATE_LINKS = [
    { name: "Open Collective", url: "https://opencollective.com/twintaillauncher", icon: OpenCollectiveIcon },
    { name: "Ko-fi", url: "https://ko-fi.com/twintailteam", icon: KofiIcon },
    { name: "Liberapay", url: "https://liberapay.com/TwintailTeam", icon: LiberapayIcon },
];

function App() {
    const [page, setPage] = useState<Page>("");
    const [donateOpen, setDonateOpen] = useState(false);
    const [hover, setHover] = useState("");
    // Placeholders until the backend provides them
    const offline = false;
    const updateAvailable = false;
    const installed = false;
    const background = "";

    const togglePage = (next: Page) => setPage(page === next ? "" : next);
    const hoverProps = (id: string) => ({ onMouseEnter: () => setHover(id), onMouseLeave: () => setHover("") });

    return (
        <main className="relative w-full h-screen flex flex-row overflow-hidden select-none">
            <div className="absolute inset-0 -z-10 pointer-events-none bg-zinc-950">
                {background && <img src={background} alt="" className="w-full h-full object-cover" />}
            </div>

            {offline ? (
                <Banner tone="warning" icon={<WarningIcon className="w-4 h-4 text-amber-900" />}>
                    Offline mode, downloads unavailable
                </Banner>
            ) : updateAvailable ? (
                <Banner variant="solid" tone="accent" icon={<UploadIcon className="w-4 h-4 text-white shrink-0" />}>
                    A new version of the launcher is available
                </Banner>
            ) : null}

            <nav className="relative z-30 h-full w-16 p-2 bg-black/50 flex flex-col items-center">
                <div className="flex items-center justify-center h-16" {...hoverProps("home")}>
                    <SidebarItem icon={HomeIcon} label="Home" active={page === "home" || hover === "home"} onClick={() => togglePage("home")} />
                </div>
                <div className="w-full h-px bg-linear-to-r from-transparent via-white/20 to-transparent" />
                <div className="flex flex-col shrink items-center gap-3 py-2 overflow-y-auto scrollbar-none">{/* Installs */}</div>
                <div className="mt-auto flex flex-col items-center gap-4">
                    <div className="w-full h-px bg-linear-to-r from-transparent via-white/20 to-transparent" />
                    <div {...hoverProps("downloads")}>
                        <SidebarItem variant="queue" icon={DownloadIcon} label="Downloads" active={page === "downloads" || hover === "downloads"} onClick={() => togglePage("downloads")} />
                    </div>
                    {isLinux && (
                        <div {...hoverProps("runners")}>
                            <SidebarItem icon={WineIcon} label="Runner Manager" active={page === "runners" || hover === "runners"} onClick={() => togglePage("runners")} />
                        </div>
                    )}
                    <div {...hoverProps("app_settings")}>
                        <SidebarItem icon={SettingsIcon} label="Application Settings" active={page === "app_settings" || hover === "app_settings"} onClick={() => togglePage("app_settings")} />
                    </div>
                    <div {...hoverProps("discord")}>
                        <SidebarItem icon={DiscordIcon} label="Discord" active={hover === "discord"} onClick={() => opener.openUrl("https://discord.gg/nDMJDwuj7s")} />
                    </div>
                    <div className="relative">
                        <div {...hoverProps("donate")}>
                            <SidebarItem icon={HeartIcon} label="Donate" tooltipDisabled={donateOpen} active={donateOpen || hover === "donate"} onClick={() => setDonateOpen(!donateOpen)} />
                        </div>
                        <div className={`absolute left-full top-1/2 -translate-y-1/2 ml-5 flex flex-row items-center gap-2 px-3 py-2 rounded-2xl border border-white/10 bg-black/50 shadow-2xl transition-all duration-300 ease-out ${donateOpen ? "opacity-100 [clip-path:inset(0_0%_0_-10px)]" : "opacity-0 [clip-path:inset(0_100%_0_-10px)] pointer-events-none"}`}>
                            <div className="absolute right-full top-1/2 -translate-y-1/2 w-2 h-4 bg-black/50 [clip-path:polygon(100%_0,0_50%,100%_100%)]" />
                            {DONATE_LINKS.map(({ name, url, icon }) => (
                                <div key={name} {...hoverProps(name)}>
                                    <SidebarItem icon={icon} label={name} tooltipDisabled active={hover === name} onClick={() => { setDonateOpen(false); setHover(""); opener.openUrl(url); }} />
                                </div>
                            ))}
                        </div>
                    </div>
                </div>
            </nav>

            <div className={`absolute bottom-8 right-16 flex flex-row gap-4 transition-all duration-200 ${page === "" ? "opacity-100 translate-y-0" : "opacity-0 translate-y-2 pointer-events-none"}`} aria-hidden={page !== ""}>
                <div className="flex flex-col items-center gap-1">
                    <Button variant="hero" tone={installed ? "accent" : "info"} shimmer>
                        {installed ? <PlayIcon className="w-5 h-5 md:w-6 md:h-6 text-white/90 ml-1" fill="currentColor" /> : <DownloadIcon className="w-5 h-5 md:w-6 md:h-6 text-white/90" />}
                        <span className="font-semibold text-lg md:text-xl text-white tracking-wide">{installed ? "Play" : "Install"}</span>
                    </Button>
                    {!installed && (
                        <Button variant="overlayChip" style={{ textShadow: "0 1px 3px rgba(0,0,0,0.8)" }}>
                            <FolderOpenIcon className="w-3.5 h-3.5" />
                            <span className="uppercase tracking-wider group-hover:underline underline-offset-2">Use existing install</span>
                        </Button>
                    )}
                </div>
            </div>

            <PageOverlay open={page === "app_settings"} onClose={() => setPage("")}>
                <AppSettings onBack={() => setPage("")} />
            </PageOverlay>
        </main>
    );
}

export default App;
