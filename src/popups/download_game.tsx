import { useEffect, useState } from "react";
import { dialog, invoke } from "@xiao/api";
import { Button, Card, CloseIcon, DownloadCloudIcon, DownloadIcon, Dropdown, FolderIcon, formatBytes, isLinux, Panel, PathInput, Section, Select, ServerIcon, SlidersIcon, StorageBar, Toggle, type Tone, WineIcon } from "cissia";
import type { DownloadInfo } from "../types";

export default function DownloadGame({ gameId, settings, existing, theme, onClose, onAdded, onManageRunners }: { gameId: string; settings: Record<string, any>; existing: boolean; theme: Tone; onClose: () => void; onAdded: (id: string) => void; onManageRunners: () => void }) {
    const [closing, setClosing] = useState(false);
    const [version, setVersion] = useState("");
    const [installPath, setInstallPath] = useState(`${settings.default_install_path}/${gameId}`);
    const [prefixPath, setPrefixPath] = useState(`${settings.default_compat_prefix_path}/${gameId}`);
    const [ignoreUpdates, setIgnoreUpdates] = useState(false);
    const [runner, setRunner] = useState("");
    const [server, setServer] = useState("");
    const [scenarios, setScenarios] = useState<string[]>([]);
    const [audio, setAudio] = useState("");
    const [info, setInfo] = useState<DownloadInfo | null>(null);
    const live = settings.disable_live_backgrounds === 0;

    const versions = (info?.versions ?? []).map((entry) => ({ value: entry.version, label: entry.version, background: (live && entry.live_background) || entry.background, size: entry.size + ((entry.audio.find((pack) => pack.language === audio) ?? entry.audio[0])?.size ?? 0), audio: entry.audio }));
    const selectedVersion = versions.find((entry) => entry.value === version) ?? versions[0];
    const disk = info && { ...info.disk, required: selectedVersion?.size ?? 0 };
    const runners = info?.runners ?? [];

    useEffect(() => { invoke<DownloadInfo>("get_download_info", { id: gameId, install_path: installPath, server, scenarios }).then(setInfo).catch(console.error); }, [gameId, installPath, server, scenarios]);
    useEffect(() => { if (info && !runners.some((entry) => entry.value === runner)) setRunner((runners.find((entry) => entry.recommended) ?? runners[0])?.value ?? ""); }, [info]);

    return (
        <Panel variant="popup" size="md" tone="deep" closing={closing} onClose={() => { setClosing(true); setTimeout(onClose, 200); }} closeLabel="Close" banner={selectedVersion?.background || (live && info?.live_background) || info?.background} icon={info?.icon} title={existing ? "Add Installation" : "Install Game"} subtitle={info?.display_name} subtitleAction={
            <Dropdown variant="chip" tone={theme} value={selectedVersion?.value ?? ""} options={versions} onChange={(option) => setVersion(option.value)} />
        } footer={<>
            <Button variant="ghost" onClick={() => { setClosing(true); setTimeout(onClose, 200); }}>Cancel</Button>
            {/* TODO: New installs also need to queue the download */}
            <Button variant="action" tone={theme} disabled={existing ? info?.exe_exists === false : !!disk && disk.free <= disk.required} onClick={() => {
                if (existing) invoke<string>("add_install", { manifest: gameId, version: selectedVersion?.value ?? "", server: info?.server ?? "", install_path: installPath, prefix_path: prefixPath, runner, ignore_updates: ignoreUpdates }).then((id) => { onAdded(id); setClosing(true); setTimeout(onClose, 300); }).catch(console.error); }}>
                <span className="flex items-center gap-3">
                    {existing ? <DownloadIcon className="w-5 h-5" /> : <DownloadCloudIcon className="w-5 h-5" />}
                    <span>{existing ? "Locate Game" : "Install Game"}</span>
                </span>
            </Button>
        </>}>
            <Section variant="popup" title="Installation Destination" icon={<ServerIcon className="w-5 h-5 text-purple-400" />}>
                <Card className="p-0! overflow-hidden">
                    <div className="p-4 flex items-center gap-4">
                        <div className="w-12 h-12 rounded-lg bg-black/40 flex items-center justify-center shrink-0 border border-white/5">
                            <FolderIcon className="w-6 h-6 text-white/50" />
                        </div>
                        <div className="flex-1 min-w-0">
                            <div className="text-xs text-white/40 uppercase font-bold tracking-wider mb-1">Install Path</div>
                            <div className="text-white/90 font-medium truncate font-mono text-sm" title={installPath}>{installPath}</div>
                        </div>
                        <Button variant="small" onClick={() => dialog.folder({ defaultPath: installPath }).then((picked) => { if (picked) setInstallPath(picked); })}>Change</Button>
                    </div>
                    {!existing && disk && (
                        <StorageBar label="Storage" hasEnoughSpace={disk.free > disk.required} total={`${formatBytes(disk.total)} drive`} usedPercent={disk.total ? ((disk.total - disk.free) / disk.total) * 100 : 0} gamePercent={disk.total ? (Math.min(disk.required, disk.free) / disk.total) * 100 : 0}
                            used={{ label: "Used", value: formatBytes(disk.total - disk.free) }}
                            game={{ label: "Game", value: formatBytes(disk.required) }}
                            freeAfter={{ label: "Free after", value: formatBytes(Math.max(0, disk.free - disk.required)) }}
                            needMoreText={`Need ${formatBytes(disk.required - disk.free)} more`} />
                    )}
                    {existing && info?.exe_exists === false && (
                        <div className="bg-red-500/10 px-4 pb-4 border-t border-white/5">
                            <p className="text-red-400 text-xs mt-2 flex items-center gap-1">
                                <CloseIcon className="w-3 h-3" /> Game executable not found in this path, please pick a directory containing game executable.
                            </p>
                        </div>
                    )}
                </Card>
            </Section>

            {(!!info?.servers.length || (!existing && (!!info?.scenarios.length || !!selectedVersion?.audio.length))) && (
                <Section variant="popup" title="Game options" icon={<DownloadCloudIcon className="w-5 h-5 text-emerald-400" />}>
                    {!!info?.servers.length && <Select tone={theme} label="Server" description="Game server this installation connects to." value={info.server} options={info.servers.map((entry) => ({ value: entry.id, label: entry.name }))} onChange={setServer} />}
                    {!existing && !!info?.scenarios.length && (info.feature_flags.multiple_scenarios_allowed
                        ? info.scenarios.map((scenario) => <Toggle key={scenario.id} tone={theme} label={scenario.name} description={scenario.description} checked={info.picked_scenarios.includes(scenario.id)} onChange={(val) => setScenarios(val ? [...info.picked_scenarios, scenario.id] : info.picked_scenarios.filter((id) => id !== scenario.id))} />)
                        : <Select tone={theme} label="Download Scenario" description={info.scenarios.find((scenario) => scenario.id === info.picked_scenarios[0])?.description ?? ""} value={info.picked_scenarios[0] ?? ""} options={info.scenarios.map((scenario) => ({ value: scenario.id, label: scenario.name }))} onChange={(val) => setScenarios([val])} />)}
                    {!existing && !!selectedVersion?.audio.length && <Select tone={theme} label="Voice Pack" description="Voice language downloaded with the game." value={selectedVersion.audio.some((pack) => pack.language === audio) ? audio : selectedVersion.audio[0].language} options={selectedVersion.audio.map((pack) => ({ value: pack.language, label: pack.name }))} onChange={setAudio} />}
                </Section>
            )}

            {isLinux && (
                <Section variant="popup" title="Linux options" icon={<WineIcon className="w-5 h-5 text-orange-400" />}>
                    <div className="flex flex-col gap-2">
                        <Select tone={theme} label="Runner Version" description="Select the Wine/Proton version to use." value={runner} options={runners} onChange={setRunner} />
                        <Button variant="link" tone={theme} className="text-left px-1" onClick={onManageRunners}>→ Manage Runners</Button>
                    </div>
                    <PathInput tone={theme} label="Prefix Path" description="Path to the Wine/Proton prefix." value={prefixPath} onChange={setPrefixPath} onBrowse={() => dialog.folder({ defaultPath: prefixPath })} />
                </Section>
            )}

            <Section variant="popup" title="Advanced options" icon={<SlidersIcon className="w-5 h-5 text-blue-400" />}>
                <Toggle tone={theme} label="Skip Version Checks" description="Don't check for game updates." checked={ignoreUpdates} onChange={setIgnoreUpdates} />
            </Section>
        </Panel>
    );
}
