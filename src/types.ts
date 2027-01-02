export type GameRegion = Record<string, any>;
export type Game = { key: string; name: string; repo: string; regions: GameRegion[] };
export type RunnerVersion = { name: string; size?: string; path?: string; binary?: string };
export type RunnerMaintainer = { name: string; source_url: string; website_url: string; community_url: string };
export type Runner = { id: string; display_name: string; custom: boolean; type?: string; maintainer_info?: RunnerMaintainer; installed: RunnerVersion[]; downloadable: RunnerVersion[] };
export type RunnerOption = { value: string; label: string; recommended: boolean };
export type DownloadInfo = { display_name: string; icon: string; background: string; live_background: string; versions: { version: string; background?: string; live_background?: string }[]; servers: { id: string; name: string }[]; scenarios: { id: string; name: string; description: string }[]; runners: RunnerOption[]; runner: string; install_path: string; install_id: string; install_folder: string; prefix_path: string };
export type DownloadSize = { server: string; version: string; audio_packs: { language: string; name: string }[]; audio: string | null; scenario: string; disk: { variant: "segmented" | "simple"; total: string | null; free: string; fill_percent: number; used: string; required: string; free_after: string; need_more: string; enough: boolean; used_percent: number; game_percent: number }; exe_exists: boolean };
export type InstallInfo = {
    install: Record<string, any>;
    template: { id: string; name: string; settings: Record<string, any>; runner_settings: Record<string, any> };
    manifest: { feature_flags: Record<string, boolean>; keqing_unlock_options: string[]; graphics_api_config: { display_name: string; engine_argument: string }[]; paths: Record<string, string>; live_background: string; audio_langs: string[]; scenarios: string[]; scenario_config: { id: string; name: string; description: string }[] };
    steam_imported: boolean;
    templates: { id: string; name: string }[];
    update_available: boolean;
    mods_path: string;
    runners: (RunnerOption & { display_name: string; feature_flags: Record<string, boolean | null>; addons: boolean; path: string })[];
};
export type Page = "" | "home" | "downloads" | "runners" | "app_settings";
export type Popup = "" | "install_game" | "install_settings" | "edit_install";
export type Install = { id: string; name: string; icon: string; manifest: string };

export type Prompt = { kind: string; type: "error" | "warning" | "info" | "confirm"; title: string; message: string; buttons: { label: string; variant: "primary" | "secondary" | "danger"; choice: string }[] };
