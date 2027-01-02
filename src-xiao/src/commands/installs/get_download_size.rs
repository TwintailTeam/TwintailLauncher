use crate::commands::installs::GetDownloadSize;
use crate::managers::repository_manager::Repository;
use fischl::utils::prettify_bytes;
use serde_json::{Value, json};
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for GetDownloadSize {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "get_download_size" }

    fn execute(app: &AppHandle, args: Self::Args) -> Result<Self::Output, String> {
        let manifest_id = args["id"].as_str().ok_or("Id must be a string!")?;
        let install_path = std::path::PathBuf::from(args["install_path"].as_str().ok_or("Install path must be a string!")?);
        let repositories = Repository::list(&app.path().app_data_dir().ok_or("No app data directory!")?.join("manifests"));
        let (_, game) = crate::utils::find_game(&repositories, manifest_id).ok_or(format!("No game manifest {manifest_id}!"))?;
        let flags = game.feature_flags.unwrap_or_default();

        let (server, paths) = crate::utils::game_server(&game, &args["server"].as_str().filter(|server| !server.is_empty()).map(str::to_owned).or_else(|| crate::utils::installed_server(&game, &install_path)).unwrap_or_default());

        let scenarios = if flags.scenario_config() { game.scenario_config.as_slice() } else { &[] };
        let scenario = scenarios.iter().find(|scenario| args["scenario"].as_str() == Some(scenario.id.as_str())).or_else(|| scenarios.iter().find(|scenario| scenario.default)).or(scenarios.first()).map_or("", |scenario| scenario.id.as_str());

        let entry = game.version_list.iter().find(|entry| args["version"].as_str() == Some(entry.version.as_str())).or_else(|| game.version_list.iter().find(|entry| entry.version == game.latest_version)).or(game.version_list.first());
        let variant = entry.and_then(|entry| entry.game_package.as_ref()).and_then(|package| package.variants.iter().find(|variant| variant.key == server));
        let package = variant.and_then(|variant| variant.game_package.as_ref()).or(entry.and_then(|entry| entry.game_package.as_ref()));
        let audio_packs = match (flags.audio_package_picker(), variant, entry) {
            (false, ..) | (_, _, None) => &[][..],
            (true, Some(variant), _) if !variant.audio_package.is_empty() => &variant.audio_package,
            (true, _, Some(entry)) => &entry.audio_package,
        };
        let audio = audio_packs.iter().find(|pack| args["audio"].as_str() == Some(pack.language.as_str())).or(audio_packs.first());

        let size = |package: &crate::proto::GamePackage| -> u64 { package.full.iter().filter(|full| scenario.is_empty() || full.scenarios.is_empty() || full.scenarios.iter().any(|tag| tag == scenario)).filter_map(|full| full.decompressed_size.parse::<u64>().ok()).sum() };
        let required = package.map_or(0, size) + audio.and_then(|pack| pack.package.as_ref()).map_or(0, size);
        let (free, total) = fischl::utils::get_disk_space(&install_path);
        let percent = |bytes: u64| if total > 0 { bytes as f64 / total as f64 * 100.0 } else { 0.0 };

        Ok(json!({
            "server": server,
            "version": entry.map(|entry| entry.version.as_str()),
            "scenario": scenario,
            "audio_packs": audio_packs.iter().map(|pack| json!({ "language": pack.language, "name": crate::utils::audio_lang_name(&pack.language, false).unwrap_or(&pack.language) })).collect::<Vec<_>>(),
            "audio": audio.map(|pack| pack.language.as_str()),
            "disk": {
                "variant": if total > 0 { "segmented" } else { "simple" },
                "total": (total > 0).then(|| prettify_bytes(total)),
                "free": prettify_bytes(free),
                "used": prettify_bytes(total.saturating_sub(free)),
                "required": prettify_bytes(required),
                "free_after": prettify_bytes(free.saturating_sub(required)),
                "need_more": prettify_bytes(required.saturating_sub(free)),
                "enough": free > required,
                "used_percent": percent(total.saturating_sub(free)),
                "game_percent": percent(required.min(free)),
                "fill_percent": if free > 0 { required as f64 / free as f64 * 100.0 } else { 0.0 },
            },
            "exe_exists": !paths.main_executable.is_empty() && install_path.join(&paths.main_executable).is_file(),
        }))
    }
}
