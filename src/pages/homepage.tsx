import { useEffect, useState } from "react";
import { invoke, listen } from "@xiao/api";
import { FOCUS_RING, HomeIcon, PageHeader, type Tone } from "cissia";

export type GameRegion = Record<string, any>;
type Game = { key: string; name: string; repo: string; regions: GameRegion[] };

// TODO: temp UI ugly as fuck remake...
export default function Homepage({ theme, onSelect, onBack }: { theme: Tone; onSelect: (region: GameRegion) => void; onBack?: () => void }) {
    const [games, setGames] = useState<Game[]>([]);
    const [search, setSearch] = useState("");
    const query = search.trim().toLowerCase();
    const shown = games.filter((game) => !query || [game.name, ...game.regions.flatMap((region) => [region.display_name, region.region, region.developer, region.publisher])].some((text) => text.toLowerCase().includes(query)));

    useEffect(() => {
        const load = () => invoke<Game[]>("get_games").then(setGames);
        load();
        const unlisten = listen("launcher://repository-sync", load);
        return () => { unlisten.then((stop) => stop()); };
    }, []);

    return (
        <div className="flex-1 flex flex-col h-full overflow-hidden">
            <div className={onBack ? "" : "[&>div>button:first-child]:hidden"}>
                <PageHeader icon={HomeIcon} tone={theme} title="Home" subtitle={`${games.length} games available`} onBack={() => onBack?.()} backLabel="Back" />
            </div>
            <div className="px-8 pt-6">
                <input type="search" value={search} onChange={(e) => setSearch(e.target.value)} placeholder="Search games, developers or publishers..." className={`w-full rounded-xl bg-zinc-900/60 border border-white/10 px-4 py-3 text-sm text-white placeholder:text-zinc-500 outline-none ${FOCUS_RING[theme]}`} />
            </div>
            <div className="flex-1 overflow-y-auto p-8 scrollbar-thin scrollbar-thumb-white/20 hover:scrollbar-thumb-white/30 scrollbar-track-transparent">
                {shown.length === 0 ? (
                    <p className="text-center text-zinc-500 py-16">{query ? `No games match "${search}"` : "No games yet, repositories are still syncing..."}</p>
                ) : (
                    <div className="grid grid-cols-[repeat(auto-fill,minmax(18rem,1fr))] gap-5">
                        {shown.map((game) => {
                            const main = game.regions.find((region) => region.id.endsWith("_global")) ?? game.regions[0];
                            const banner = main.hero || main.background;
                            return (
                                <div key={game.key} className="group relative overflow-hidden rounded-2xl border border-white/10 bg-zinc-900/60 transition-all duration-200 hover:border-white/20 hover:shadow-2xl">
                                    <div className="relative aspect-video overflow-hidden bg-zinc-950">
                                        {banner && <img src={banner} alt="" loading="lazy" className="w-full h-full object-cover transition-transform duration-500 group-hover:scale-105" />}
                                        <div className="absolute inset-0 bg-linear-to-t from-zinc-950 via-zinc-950/30 to-transparent" />
                                        {main.status === 2 && <div className="absolute top-3 right-3"><span className="px-3 py-1.5 rounded-lg text-xs font-semibold bg-amber-500 text-amber-950 shadow-lg">Coming soon</span></div>}
                                        <div className="absolute bottom-3 left-3 right-3 flex items-end gap-3">
                                            {main.icon && <img src={main.icon} alt="" loading="lazy" className="w-14 h-14 rounded-xl ring-1 ring-white/20 shadow-lg" />}
                                            <div className="min-w-0">
                                                <h3 className="text-lg font-bold text-white truncate">{game.name}</h3>
                                                <p className="text-xs text-zinc-400 truncate">{main.developer}{main.publisher && main.publisher !== main.developer ? ` · ${main.publisher}` : ""}</p>
                                            </div>
                                        </div>
                                    </div>
                                    <div className="p-4 flex flex-col gap-3">
                                        <p className="text-sm text-zinc-400 line-clamp-3 min-h-15">{main.description}</p>
                                        <div className="flex flex-wrap gap-2">
                                            {game.regions.map((region) => (
                                                <button key={region.id} disabled={region.status === 2} onClick={() => onSelect(region)} className="px-3 py-1.5 rounded-lg text-xs font-medium bg-white/5 border border-white/10 text-zinc-200 enabled:hover:bg-white/10 enabled:hover:border-white/20 enabled:hover:text-white disabled:opacity-40 disabled:cursor-not-allowed transition-colors">
                                                    {region.region}
                                                    <span className="ml-1.5 text-zinc-500">{region.latest_version}</span>
                                                </button>
                                            ))}
                                        </div>
                                    </div>
                                </div>
                            );
                        })}
                    </div>
                )}
            </div>
        </div>
    );
}
