import { useEffect, useState } from "react";
import { invoke } from "@xiao/api";
import { Button, DownloadIcon, EmptyState, FolderOpenIcon, ListRow, PageHeader, STAT_TILE_VALUE, type Tab, Tabs, type Tone, TrashIcon, WineIcon } from "cissia";

export type RunnerVersion = { name: string; size?: string; path?: string; binary?: string };
export type RunnerMaintainer = { name: string; source_url: string; website_url: string; community_url: string };
export type Runner = { id: string; display_name: string; custom: boolean; type?: string; maintainer_info?: RunnerMaintainer; installed: RunnerVersion[]; downloadable: RunnerVersion[] };

export default function RunnersPage({ open, theme, onBack }: { open: boolean; theme: Tone; onBack: () => void }) {
    const [runners, setRunners] = useState<Runner[]>([]);
    const [activeId, setActiveId] = useState("");
    const [view, setView] = useState<"installed" | "downloadable">("installed");
    const [tabAnim, setTabAnim] = useState("animate-fadeIn");

    useEffect(() => {
        if (open) invoke<Runner[]>("get_runners").then(setRunners).catch((e) => console.error(e));
    }, [open]);

    const tabs: Tab[] = runners.map((runner) => ({ id: runner.id, label: runner.custom ? `Proton (${runner.type})` : runner.display_name, icon: WineIcon, color: theme }));
    const runner = runners.find((candidate) => candidate.id === activeId) ?? runners[0];
    const links = runner?.maintainer_info ? [["Source", runner.maintainer_info.source_url], ["Website", runner.maintainer_info.website_url], ["Community", runner.maintainer_info.community_url]].filter(([, url]) => url) : [];
    const shownView = runner?.custom ? "installed" : view;
    const versions = shownView === "installed" ? runner?.installed ?? [] : runner?.downloadable ?? [];
    const totalInstalled = runners.reduce((sum, candidate) => sum + candidate.installed.length, 0);

    // TODO: Hook these up to the runner commands
    const download = (_runner: Runner, _version: RunnerVersion) => {};
    const remove = (_runner: Runner, version: RunnerVersion) => { invoke("uninstall", { type: "runner", path: version.path }).then(() => invoke<Runner[]>("get_runners")).then(setRunners).catch((e) => console.error(e)); };
    const openFolder = (_runner: Runner, version: RunnerVersion) => { invoke("opener", { type: "reveal", target: version.binary ?? version.path }).catch((e) => console.error(e)); };

    return (
        <div className="flex-1 flex flex-col h-full overflow-hidden">
            <PageHeader icon={WineIcon} tone={theme} title="Runner Manager" subtitle={`${totalInstalled} installed`} onBack={onBack} backLabel="Back" />
            {runner ? (
                <div className="flex flex-1 overflow-hidden">
                    <Tabs tabs={tabs} activeTab={runner.id} onTabChange={(id: string) => {
                        setTabAnim(tabs.findIndex((tab) => tab.id === id) > tabs.findIndex((tab) => tab.id === runner.id) ? "animate-slideUp" : "animate-slideDown");
                        setActiveId(id);
                        setView(runners.find((candidate) => candidate.id === id)?.installed.length ? "installed" : "downloadable");
                    }} />
                    <div key={runner.id} className={`flex-1 overflow-y-auto p-8 scrollbar-thin scrollbar-thumb-white/20 hover:scrollbar-thumb-white/30 scrollbar-track-transparent ${tabAnim}`}>
                        {runner.maintainer_info && (
                            <div className="flex flex-wrap items-center gap-2 text-sm text-zinc-400">
                                <span className="mr-2">Maintained by: <span className={`font-medium ${STAT_TILE_VALUE[theme]}`}>{runner.maintainer_info.name}</span></span>
                                {links.map(([label, url]) => (
                                    <Button key={label} variant="small" onClick={() => invoke("opener", { type: "url", target: url! })}>{label}</Button>
                                ))}
                            </div>
                        )}
                        <div className="flex gap-2 mt-5">
                            <Button variant="outline" tone={shownView === "installed" ? theme : "normal"} onClick={() => setView("installed")}>Installed {runner.installed.length}</Button>
                            {!runner.custom && <Button variant="outline" tone={shownView === "downloadable" ? theme : "normal"} onClick={() => setView("downloadable")}>Downloadable {runner.downloadable.length}</Button>}
                        </div>
                        <div className="h-px my-5 bg-linear-to-r from-transparent via-white/20 to-transparent" />
                        {versions.length === 0 ? (
                            <EmptyState variant="inline" title={shownView === "installed" ? "No versions installed yet" : "Every version is installed"} />
                        ) : (
                            <div className="flex flex-col gap-2">
                                {versions.map((version) => shownView === "installed" ? (
                                    <ListRow key={version.name} variant="panel" title={version.name} dot="success" actions={<>
                                        <Button variant="icon" size="md" tone={theme} title="Open folder" onClick={() => openFolder(runner, version)}><FolderOpenIcon className="w-4 h-4" /></Button>
                                        <Button variant="icon" size="md" tone="danger" title={totalInstalled <= 1 ? "The last installed runner cannot be removed" : "Remove"} disabled={totalInstalled <= 1} onClick={() => remove(runner, version)}><TrashIcon className="w-4 h-4" /></Button>
                                    </>} />
                                ) : (
                                    <ListRow key={version.name} variant="panel" title={version.name} dot="muted" actions={<>
                                        {version.size ? <span className="text-xs text-zinc-500">{version.size}</span> : null}
                                        <Button variant="chip" size="md" tone={theme} onClick={() => download(runner, version)}><DownloadIcon className="w-4 h-4" /><span className="text-xs font-medium">Download</span></Button>
                                    </>} />
                                ))}
                            </div>
                        )}
                    </div>
                </div>
            ) : (
                <div className="flex flex-1 items-center justify-center">
                    <EmptyState icon={<WineIcon className="w-16 h-16 mx-auto mb-4 text-white/20" />} title="No runners available" description="Runner repositories are still syncing, or none are configured." />
                </div>
            )}
        </div>
    );
}
