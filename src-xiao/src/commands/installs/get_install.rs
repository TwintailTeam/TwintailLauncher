use crate::commands::installs::GetInstall;
use crate::managers::database_manager::DbInstances;
use crate::managers::repository_manager::Repository;
use crate::proto::twintail_manifest::Manifest;
use serde_json::{Value, json};
use sqlx::Row;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for GetInstall {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "get_install" }

    fn execute(app: &AppHandle, args: Self::Args) -> Result<Self::Output, String> {
        let id = args["id"].as_str().and_then(|id| id.parse::<i64>().ok()).ok_or("Id must be an install id string!")?;
        let db = app.state::<DbInstances>();
        let rows = db.select("installs", &[("id", id.into())]);
        let row = rows.first().ok_or(format!("No install {id}!"))?;
        let settings = db.select("application_settings", &[("id", 1.into())]);
        let settings = settings.first().ok_or("No application settings!")?;
        let templates = db.select("install_templates", &[("id", row.get::<Option<i64>, _>("install_template_id").into())]);
        let mut template = templates.first().map_or(Value::Null, |template| {
            json!({
                "id": template.get::<i64, _>("id").to_string(),
                "name": template.get::<String, _>("name"),
                "settings": serde_json::from_str::<Value>(&template.get::<String, _>("settings")).unwrap_or_default(),
                "runner_settings": serde_json::from_str::<Value>(&template.get::<String, _>("runner_settings")).unwrap_or_default(),
            })
        });

        let mut repositories = Repository::discover(&app.path().app_data_dir().ok_or("No app data directory!")?.join("manifests"));
        repositories.sort_by(|a, b| a.id.cmp(&b.id));
        let install_path = std::path::PathBuf::from(row.get::<String, _>("install_path"));
        let game = repositories.iter().find_map(|repository| match repository.manifest(&row.get::<String, _>("manifest")).ok()?.manifest {
            Some(Manifest::GameManifest(game)) => Some(game),
            _ => None,
        });
        let flags = game.as_ref().and_then(|game| game.feature_flags.clone()).unwrap_or_default();
        if let Some(api) = game.as_ref().and_then(|game| game.graphics_api_config.first()).filter(|_| flags.graphics_api.unwrap_or(false) && template["settings"]["graphics_api"] == "") {
            template["settings"]["graphics_api"] = api.engine_argument.clone().into();
        }
        if let Some(fps) = game.as_ref().and_then(|game| game.keqing_unlock_options.first()).filter(|_| flags.keqing_unlock.unwrap_or(false) && template["settings"]["keqing_unlock"]["fps"] == "") {
            template["settings"]["keqing_unlock"]["fps"] = fps.clone().into();
        }

        let steam_imported = flags.steam_importable.unwrap_or(false) && game.as_ref().and_then(|game| game.steam_info.as_ref()).is_some_and(|steam| [&steam.appid_txt_path, &steam.steamapi64_dll_path].into_iter().any(|path| !path.is_empty() && install_path.join(path).exists()));
        let mi_name = game.as_ref().and_then(|game| game.xxmi_config.as_ref()).map(|xxmi| xxmi.mi_name.as_str()).unwrap_or_default();
        let segments = |version: &str| {
            let mut parts: Vec<u64> = version.split('.').map(|part| part.parse().unwrap_or(0)).collect();
            while parts.last() == Some(&0) {
                parts.pop();
            }
            parts
        };
        let update_available = flags.enable_patch.unwrap_or(false) && game.as_ref().is_some_and(|game| segments(&game.latest_version) > segments(&row.get::<String, _>("version")));
        let mods_path = if flags.xxmi.unwrap_or(false) && !mi_name.is_empty() { std::path::Path::new(&settings.get::<String, _>("xxmi_path")).join(mi_name).join("Mods").to_string_lossy().into_owned() } else { String::new() };
        let arch = if cfg!(target_arch = "aarch64") { crate::proto::Architecture::ArchAarch64 } else { crate::proto::Architecture::ArchX8664 } as i32;
        let recommends: Vec<Value> = game
            .iter()
            .filter(|_| flags.runner_recommendations.unwrap_or(false))
            .flat_map(|game| &game.runner_recommend_info)
            .filter(|info| [crate::proto::OperatingSystem::OsUnknown as i32, crate::proto::OperatingSystem::OsLinux as i32].contains(&info.target_os) && [crate::proto::Architecture::ArchUnknown as i32, arch].contains(&info.target_arch))
            .map(|info| {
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
        let manifest = match &game {
            Some(game) => json!({
                "feature_flags": game.feature_flags,
                "keqing_unlock_options": if flags.keqing_unlock.unwrap_or(false) { game.keqing_unlock_options.as_slice() } else { &[] },
                "graphics_api_config": if flags.graphics_api.unwrap_or(false) { game.graphics_api_config.as_slice() } else { &[] },
                "paths": game.paths.iter().flat_map(|paths| &paths.variants).find(|variant| variant.key == row.get::<String, _>("server")).and_then(|variant| variant.paths.clone()).or_else(|| game.paths.clone()).unwrap_or_default(),
                "live_background": game.version_list.iter().find(|entry| entry.version == row.get::<String, _>("version")).and_then(|entry| entry.asset_info.as_ref()).map(|assets| assets.game_live_background_url.as_str()).filter(|url| !url.is_empty()).or_else(|| game.asset_info.as_ref().map(|assets| assets.game_live_background_url.as_str())).unwrap_or_default(),
                "audio_langs": crate::utils::installed_audio_langs(game, &install_path),
                "scenarios": crate::utils::installed_scenarios(game, &install_path),
                "scenario_config": game.scenario_config.iter().filter(|_| flags.scenario_config.unwrap_or(false)).map(|scenario| json!({ "id": scenario.id, "name": scenario.name, "description": scenario.description })).collect::<Vec<_>>(),
            }),
            None => json!({ "feature_flags": {}, "keqing_unlock_options": [], "graphics_api_config": [], "paths": {}, "live_background": "", "audio_langs": [], "scenarios": [], "scenario_config": [] }),
        };

        let (runner_id, runner_version) = (template["settings"]["runner"]["id"].as_str().unwrap_or_default(), template["settings"]["runner"]["version"].as_str().unwrap_or_default());
        let mut runner_path = String::new();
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
                    let Some(path) = claimed.into_iter().find(|folder| required.iter().filter(|path| !path.is_empty()).all(|path| folder.join(path).exists())) else { continue };
                    if id == runner_id && entry.name == runner_version {
                        runner_path = path.to_string_lossy().into_owned();
                    }
                    if !required_only || is_recommended(id, &entry.name) {
                        runners.push(json!({ "value": format!("{id}|{}", entry.name), "label": entry.name, "recommended": is_recommended(id, &entry.name), "display_name": runner.display_name, "feature_flags": runner.feature_flags }));
                    }
                }
            }
        }

        Ok(json!({
            "install": {
                "id": id.to_string(),
                "name": row.get::<String, _>("name"),
                "version": row.get::<String, _>("version"),
                "manifest": row.get::<String, _>("manifest"),
                "region": row.get::<String, _>("region"),
                "server": row.get::<String, _>("server"),
                "icon": row.get::<String, _>("icon"),
                "background": row.get::<String, _>("background"),
                "steam_shortcut_id": row.get::<Option<i64>, _>("steam_shortcut_id"),
                "desktop_shortcut_path": row.get::<String, _>("desktop_shortcut_path"),
                "install_path": row.get::<String, _>("install_path"),
                "prefix_path": row.get::<String, _>("prefix_path"),
                "last_play_time": row.get::<i64, _>("last_play_time"),
                "total_play_time": row.get::<i64, _>("total_play_time"),
            },
            "template": template,
            "manifest": manifest,
            "steam_imported": steam_imported,
            "mods_path": mods_path,
            "templates": db.select("install_templates", &[("install_id", id.into())]).iter().map(|template| json!({ "id": template.get::<i64, _>("id").to_string(), "name": template.get::<String, _>("name") })).collect::<Vec<_>>(),
            "update_available": update_available,
            "runner_path": runner_path,
            "runners": runners,
        }))
    }
}
