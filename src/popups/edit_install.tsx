import { useState } from "react";
import { dialog, invoke } from "@xiao/api";
import { Button, ImageIcon, Input, Panel, PathInput, Section, type Tone } from "cissia";
import type { InstallInfo } from "../types";

export default function EditInstall({ info, theme, onClose, onSaved }: { info: InstallInfo; theme: Tone; onClose: () => void; onSaved: (saved: Pick<InstallInfo, "install" | "template">) => void }) {
    const [closing, setClosing] = useState(false);
    const install = info.install;
    // TODO: Custom icons and backgrounds need proper handling this is temporary
    const save = (key: string, value: string) => invoke<Pick<InstallInfo, "install" | "template">>("set_install", { id: install.id, key, value }).then(onSaved).catch(console.error);

    return (
        <Panel variant="popup" size="md" tone="deep" closing={closing} onClose={() => { setClosing(true); setTimeout(onClose, 200); }} closeLabel="Close" banner={install.background} icon={install.icon} title={install.name} subtitle="Edit Installation" footer={
            <Button variant="ghost" onClick={() => { setClosing(true); setTimeout(onClose, 200); }}>Done</Button>
        }>
            <Section variant="popup" title="Appearance" icon={<ImageIcon className="w-5 h-5 text-pink-400" />}>
                <Input tone={theme} label="Name" description="Name shown for this installation, up to 80 characters." maxLength={80} value={install.name ?? ""} onChange={(e) => { const name = e.target.value.trim().slice(0, 80); if (name) save("name", name); }} />
                <PathInput tone={theme} label="Icon" description="Image shown as this installation's icon." folder={false} extensions={["png", "jpg", "jpeg", "webp", "gif"]} value={install.icon ?? ""} onChange={(val) => save("icon", val)} onBrowse={({ extensions }) => dialog.open({ filters: extensions }).then((paths) => paths[0] ?? null)} />
                <PathInput tone={theme} label="Background" description="Image or video shown behind this installation." folder={false} extensions={["png", "jpg", "jpeg", "webp", "gif", "mp4", "webm"]} value={install.background ?? ""} onChange={(val) => save("background", val)} onBrowse={({ extensions }) => dialog.open({ filters: extensions }).then((paths) => paths[0] ?? null)} />
            </Section>
        </Panel>
    );
}
