use crate::commands::installs::GetDownloadInfo;
use crate::managers::database_manager::DbInstances;
use crate::managers::repository_manager::Repository;
use crate::proto::twintail_manifest::Manifest;
use serde_json::{Value, json};
use sqlx::Row;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for GetDownloadInfo {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "get_download_info" }

    fn execute(app: &AppHandle, args: Self::Args) -> Result<Self::Output, String> {
        let manifest_id = args["id"].as_str().ok_or("Id must be a string!")?;
        let install_path = std::path::PathBuf::from(args["install_path"].as_str().ok_or("Install path must be a string!")?);
        let mut repositories = Repository::discover(&app.path().app_data_dir().ok_or("No app data directory!")?.join("manifests"));
        let game = repositories
            .iter()
            .find_map(|repository| match repository.manifest(manifest_id).ok()?.manifest {
                Some(Manifest::GameManifest(game)) => Some(game),
                _ => None,
            })
            .ok_or(format!("No game manifest {manifest_id}!"))?;
        repositories.sort_by(|a, b| a.id.cmp(&b.id));
        let db = app.state::<DbInstances>();
        let settings = db.select("application_settings", &[("id", 1.into())]);
        let settings = settings.first().ok_or("No application settings!")?;

        let flags = game.feature_flags.clone().unwrap_or_default();
        if [crate::proto::GameStatusInfo::GameStatusReserved as i32, crate::proto::GameStatusInfo::GameStatusEos as i32].contains(&game.status) {
            return Err(format!("{} can't be installed right now!", game.display_name));
        }
        // Servers are the manifest's path variants, the chosen one picks the paths and packages
        let servers: Vec<&str> = game.paths.iter().flat_map(|paths| &paths.variants).map(|variant| variant.key.as_str()).collect();
        // Friendly server names come from the repository index region
        let named: Vec<Value> = repositories.iter().filter_map(|repository| repository.index().ok()).find_map(|index| index.entries.as_array().into_iter().flatten().flat_map(|entry| entry["regions"].as_array().into_iter().flatten()).find(|region| region["id"] == manifest_id).map(|region| region["servers"].as_array().cloned().unwrap_or_default())).unwrap_or_default();
        let server = args["server"].as_str().filter(|server| servers.contains(server)).or(servers.first().copied()).unwrap_or_default();
        let paths = game.paths.iter().flat_map(|paths| &paths.variants).find(|variant| variant.key == server).and_then(|variant| variant.paths.clone()).or_else(|| game.paths.clone()).unwrap_or_default();
        let scenarios: Vec<&crate::proto::GameScenarioConfig> = game.scenario_config.iter().filter(|_| flags.scenario_config.unwrap_or(false)).collect();
        let picked: Vec<&str> = args["scenarios"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id| scenarios.iter().any(|scenario| scenario.id == *id)).collect();
        let picked = if picked.is_empty() { scenarios.iter().find(|scenario| scenario.default).or(scenarios.first()).map(|scenario| vec![scenario.id.as_str()]).unwrap_or_default() } else { picked };
        let size = |package: &crate::proto::GamePackage| -> u64 { package.full.iter().filter(|full| picked.is_empty() || full.scenarios.is_empty() || full.scenarios.iter().any(|tag| picked.contains(&tag.as_str()))).filter_map(|full| full.decompressed_size.parse::<u64>().ok()).sum() };
        let assets = game.asset_info.clone().unwrap_or_default();
        let mut versions: Vec<_> = game.version_list.iter().collect();
        versions.sort_by_key(|entry| entry.version != game.latest_version);
        let versions: Vec<Value> = versions
            .into_iter()
            .map(|entry| {
                let variant = entry.game_package.iter().flat_map(|package| &package.variants).find(|variant| variant.key == server);
                let package = variant.and_then(|variant| variant.game_package.as_ref()).or(entry.game_package.as_ref());
                let audio = if flags.audio_package_picker.unwrap_or(false) { variant.map(|variant| &variant.audio_package).filter(|audio| !audio.is_empty()).unwrap_or(&entry.audio_package).as_slice() } else { &[] };
                json!({
                    "version": entry.version,
                    "background": entry.asset_info.as_ref().map(|assets| assets.game_background_url.as_str()).filter(|url| !url.is_empty()),
                    "live_background": entry.asset_info.as_ref().map(|assets| assets.game_live_background_url.as_str()).filter(|url| !url.is_empty()),
                    "size": package.map_or(0, size),
                    "audio": audio.iter().map(|audio| json!({ "language": audio.language, "name": crate::utils::audio_lang_name(&audio.language, false).unwrap_or(&audio.language), "size": audio.package.as_ref().map_or(0, size) })).collect::<Vec<_>>(),
                })
            })
            .collect();
        let (free, total) = fischl::utils::get_disk_space(&install_path);
        let main_executable = paths.main_executable.as_str();
        let arch = if cfg!(target_arch = "aarch64") { crate::proto::Architecture::ArchAarch64 } else { crate::proto::Architecture::ArchX8664 } as i32;
        let recommends: Vec<Value> = game
            .runner_recommend_info
            .iter()
            .filter(|_| flags.runner_recommendations.unwrap_or(false))
            .filter(|info| [crate::proto::OperatingSystem::OsUnknown as i32, crate::proto::OperatingSystem::OsLinux as i32].contains(&info.target_os) && [crate::proto::Architecture::ArchUnknown as i32, arch].contains(&info.target_arch))
            .map(|info| {
                // Minimum recommends allow every version from the newest down to the oldest recommended one
                let versions = if flags.runner_recommends_minimum.unwrap_or(false) {
                    repositories
                        .iter()
                        .find_map(|repository| match repository.manifest(&info.runner_id).ok()?.manifest {
                            Some(Manifest::RunnerManifest(runner)) => Some(runner),
                            _ => None,
                        })
                        .and_then(|runner| {
                            let names: Vec<String> = runner.version_list.into_iter().map(|entry| entry.name).collect();
                            let oldest = names.iter().rposition(|name| info.recommended_versions.contains(name))?;
                            Some(names[..=oldest].to_vec())
                        })
                        .unwrap_or_else(|| info.recommended_versions.clone())
                } else {
                    info.recommended_versions.clone()
                };
                json!({ "runner_id": info.runner_id, "recommended_versions": versions })
            })
            .collect();

        let mut dirs = vec![std::path::PathBuf::from(settings.get::<String, _>("default_compat_runner_path"))];
        for steam in [".steam/root/compatibilitytools.d", ".local/share/Steam/compatibilitytools.d"] {
            if let Some(dir) = app.path().home_dir().and_then(|home| home.join(steam).canonicalize().ok())
                && !dirs.contains(&dir)
            {
                dirs.push(dir);
            }
        }
        let mut folders: Vec<std::path::PathBuf> = if cfg!(target_os = "linux") { dirs.iter().flat_map(|dir| std::fs::read_dir(dir).into_iter().flatten().flatten()).filter(|entry| entry.file_name().to_str().is_some_and(|name| name != "steamrt" && !name.starts_with("SteamLinuxRuntime"))).map(|entry| entry.path()).filter(|path| path.is_dir()).collect() } else { Vec::new() };
        let required_only = flags.runner_recommends_required.unwrap_or(false) && !recommends.is_empty();
        let is_recommended = |id: &str, name: &str| recommends.iter().any(|recommend| recommend["runner_id"] == id && recommend["recommended_versions"].as_array().is_some_and(|versions| versions.is_empty() || versions.iter().any(|version| version == name)));
        let mut runners = Vec::new();
        for repository in &repositories {
            if folders.is_empty() {
                break;
            }
            let Ok(index) = repository.index() else { continue };
            for id in index.entries.as_array().into_iter().flatten().filter(|entry| !entry["regions"].is_array()).filter_map(|entry| entry["id"].as_str()) {
                if required_only && !recommends.iter().any(|recommend| recommend["runner_id"] == id) {
                    continue;
                }
                let Some(Manifest::RunnerManifest(runner)) = repository.manifest(id).ok().and_then(|manifest| manifest.manifest) else { continue };
                if cfg!(target_arch = "aarch64") && !runner.aarch64_supported {
                    continue;
                }
                let paths = runner.paths.unwrap_or_default();
                let required = [paths.main_binary, paths.tool_manifest_file, paths.compatibility_tool_file, paths.version_file, paths.tracked_files_file];
                for entry in runner.version_list {
                    let Some(source) = (if cfg!(target_arch = "aarch64") { entry.aarch64 } else { entry.x86_64 }) else { continue };
                    let archive = source.archive_url.rsplit('/').next().unwrap_or_default();
                    let archive = [".tar.gz", ".tar.xz", ".tar.zst", ".zip"].iter().find_map(|extension| archive.strip_suffix(extension)).unwrap_or(archive);
                    let claimed: Vec<std::path::PathBuf> = folders.extract_if(.., |folder| folder.file_name().is_some_and(|name| *name == *entry.name || *name == *archive)).collect();
                    if !claimed.iter().any(|folder| required.iter().filter(|path| !path.is_empty()).all(|path| folder.join(path).exists())) {
                        continue;
                    }
                    if !required_only || is_recommended(id, &entry.name) {
                        runners.push(json!({ "value": format!("{id}|{}", entry.name), "label": entry.name, "recommended": is_recommended(id, &entry.name) }));
                    }
                }
            }
        }

        Ok(json!({
            "id": game.id,
            "display_name": game.display_name,
            "icon": assets.game_icon_url,
            "background": assets.game_background_url,
            "live_background": assets.game_live_background_url,
            "versions": versions,
            "servers": servers.iter().map(|key| json!({ "id": key, "name": named.iter().find(|entry| entry["id"] == *key).and_then(|entry| entry["display_name"].as_str()).unwrap_or(key) })).collect::<Vec<_>>(),
            "scenarios": scenarios.iter().map(|scenario| json!({ "id": scenario.id, "name": scenario.name, "description": scenario.description })).collect::<Vec<_>>(),
            "picked_scenarios": picked,
            "server": server,
            "feature_flags": game.feature_flags,
            "disk": { "free": free, "total": total },
            "exe_exists": !main_executable.is_empty() && install_path.join(main_executable).is_file(),
            "runners": runners,
        }))
    }
}
