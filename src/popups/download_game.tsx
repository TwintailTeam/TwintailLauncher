import { useEffect, useState } from "react";
import { dialog, invoke } from "@xiao/api";
import { Button, Card, CloseIcon, DownloadCloudIcon, DownloadIcon, Dropdown, FolderIcon, isLinux, Panel, PathInput, Section, Select, ServerIcon, StorageBar, Toggle, type Tone } from "cissia";
import type { DownloadInfo, DownloadSize, Install } from "../types";

export default function DownloadGame({ regionId, applicationSettings, isExistingInstall, theme, onClose, onInstallAdd, onManageRunners }: { regionId: string; applicationSettings: Record<string, any>; isExistingInstall: boolean; theme: Tone; onClose: () => void; onInstallAdd: (entry: Install) => void; onManageRunners: () => void }) {
    const [downloadInfo, setDownloadInfo] = useState<DownloadInfo | null>(null);
    const [downloadSize, setDownloadSize] = useState<DownloadSize | null>(null);
    const [downloadForm, setDownloadForm] = useState({ install_path: "", prefix_path: "", server: "", version: "", audio: "", scenario: "", runner: "", ignore_updates: false });
    const update = (patch: Partial<typeof downloadForm>) => setDownloadForm({ ...downloadForm, ...patch });

    const versions = (downloadInfo?.versions ?? []).map((entry) => ({ value: entry.version, label: entry.version, background: (applicationSettings.disable_live_backgrounds === 0 && entry.live_background) || entry.background }));
    const selectedVersion = versions.find((entry) => entry.value === downloadSize?.version);

    useEffect(() => { invoke<DownloadInfo>("get_download_info", { id: regionId }).then((next) => { setDownloadInfo(next); setDownloadForm({ ...downloadForm, install_path: next.install_path, prefix_path: next.prefix_path, runner: next.runner }); }).catch(console.error); }, [regionId]);
    useEffect(() => { if (downloadForm.install_path) invoke<DownloadSize>("get_download_size", { id: regionId, install_path: downloadForm.install_path, server: downloadForm.server, scenario: downloadForm.scenario, version: downloadForm.version, audio: downloadForm.audio }).then(setDownloadSize).catch(console.error); }, [regionId, downloadForm.install_path, downloadForm.server, downloadForm.scenario, downloadForm.version, downloadForm.audio]);

    return (
        <Panel variant="popup" size="md" tone="deep" onClose={onClose} closeLabel="Close" banner={selectedVersion?.background || (applicationSettings.disable_live_backgrounds === 0 && downloadInfo?.live_background) || downloadInfo?.background} icon={downloadInfo?.icon} title={isExistingInstall ? "Add Installation" : "Install Game"} subtitle={downloadInfo?.display_name} subtitleAction={
            <Dropdown variant="chip" tone={theme} value={selectedVersion?.value ?? ""} options={versions} onChange={(option) => update({ version: option.value })} />
        } footer={<>
            <Button variant="ghost" onClick={onClose}>Cancel</Button>
            {/* TODO: queue damn downloads, PS: pass downloadInfo.id so it matches generated id shown by the UI */}
            <Button variant="action" tone={theme} disabled={isExistingInstall ? downloadSize?.exe_exists === false : downloadSize?.disk.enough === false} onClick={() => {
                if (isExistingInstall) invoke<Install>("add_install", { manifest: regionId, version: downloadSize?.version ?? "", server: downloadSize?.server ?? "", install_path: downloadForm.install_path, prefix_path: downloadForm.prefix_path, runner: downloadForm.runner, ignore_updates: downloadForm.ignore_updates }).then((entry) => { onInstallAdd(entry); onClose(); }).catch(console.error); }}>
                <span className="flex items-center gap-3">
                    {isExistingInstall ? <DownloadIcon className="w-5 h-5" /> : <DownloadCloudIcon className="w-5 h-5" />}
                    <span>{isExistingInstall ? "Locate Game" : "Download Game"}</span>
                </span>
            </Button>
        </>}>
            <Section variant="popup" title="Installation Location" icon={<ServerIcon className="w-5 h-5 text-purple-400" />}>
                <Card className="p-0! overflow-hidden">
                    <div className="p-4 flex items-center gap-4">
                        <div className="w-12 h-12 rounded-lg bg-black/40 flex items-center justify-center shrink-0 border border-white/5">
                            <FolderIcon className="w-6 h-6 text-white/50" />
                        </div>
                        <div className="flex-1 min-w-0">
                            <div className="text-xs text-white/40 uppercase font-bold tracking-wider mb-1">Install location</div>
                            <div className="text-white/90 font-medium truncate font-mono text-sm" title={downloadForm.install_path}>{downloadForm.install_path}{!isExistingInstall && <span className="text-white/40">{downloadInfo?.install_folder}</span>}</div>
                        </div>
                        <Button variant="small" onClick={() => dialog.folder({ defaultPath: downloadForm.install_path }).then((picked) => { if (picked) update({ install_path: picked }); })}>Change</Button>
                    </div>
                    {!isExistingInstall && downloadSize !== null && (
                        <StorageBar label="Storage" variant={downloadSize.disk.variant} hasEnoughSpace={downloadSize.disk.enough} total={downloadSize.disk.total === null ? undefined : `${downloadSize.disk.total} drive`} usedPercent={downloadSize.disk.used_percent} gamePercent={downloadSize.disk.game_percent}
                            used={{ label: "Used", value: downloadSize.disk.used }}
                            game={{ label: "Game", value: downloadSize.disk.required }}
                            freeAfter={{ label: "Free after", value: downloadSize.disk.free_after }}
                            needMoreText={`Need ${downloadSize.disk.need_more} more`}
                            fillPercent={downloadSize.disk.fill_percent} requiredText={`${downloadSize.disk.required} required`} freeText={`${downloadSize.disk.free} free`} insufficientText="Insufficient disk space" />
                    )}
                    {isExistingInstall && downloadSize?.exe_exists === false && (
                        <div className="bg-red-500/10 px-4 pb-4 border-t border-white/5">
                            <p className="text-red-400 text-xs mt-2 flex items-center gap-1">
                                <CloseIcon className="w-3 h-3" /> Game executable not found in this location, please pick a directory containing game executable.
                            </p>
                        </div>
                    )}
                </Card>
            </Section>

            <Section variant="popup" title="Game Options" icon={<DownloadCloudIcon className="w-5 h-5 text-emerald-400" />}>
                {!isExistingInstall && downloadInfo !== null && downloadInfo.servers.length > 0 && <Select tone={theme} label="Server" description="Game server this installation connects to." value={downloadSize?.server ?? ""} options={downloadInfo.servers.map((entry) => ({ value: entry.id, label: entry.name }))} onChange={(val) => update({ server: val })} />}
                {!isExistingInstall && downloadInfo !== null && downloadInfo.scenarios.length > 0 && <Select tone={theme} label="Download scenario" description={downloadInfo.scenarios.find((scenario) => scenario.id === downloadSize?.scenario)?.description ?? ""} value={downloadSize?.scenario ?? ""} options={downloadInfo.scenarios.map((scenario) => ({ value: scenario.id, label: scenario.name }))} onChange={(val) => update({ scenario: val })} />}
                {!isExistingInstall && downloadSize !== null && downloadSize.audio_packs.length > 0 && <Select tone={theme} label="Voice package" description="Voice language downloaded with the game." value={downloadSize.audio ?? ""} options={downloadSize.audio_packs.map((pack) => ({ value: pack.language, label: pack.name }))} onChange={(val) => update({ audio: val })} />}
                {isLinux && (
                    <>
                        <div className="flex flex-col gap-2">
                            <Select tone={theme} label="Runner version" description="Select the Wine/Proton version to use." value={downloadForm.runner} options={downloadInfo?.runners ?? []} onChange={(val) => update({ runner: val })} />
                            <Button variant="link" tone={theme} className="text-left px-1" onClick={onManageRunners}>→ Manage Runners</Button>
                        </div>
                        <PathInput tone={theme} label="Prefix location" description="Path to the Wine/Proton prefix." value={downloadForm.prefix_path} onChange={(val) => update({ prefix_path: val })} onBrowse={() => dialog.folder({ defaultPath: downloadForm.prefix_path })} />
                    </>
                )}
                <Toggle tone={theme} label="Skip version checks" description="Don't check for game updates." checked={downloadForm.ignore_updates} onChange={(val) => update({ ignore_updates: val })} />
            </Section>
        </Panel>
    );
}
