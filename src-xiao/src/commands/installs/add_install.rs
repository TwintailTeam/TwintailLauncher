use crate::commands::installs::AddInstall;
use crate::managers::database_manager::DbInstances;
use crate::managers::repository_manager::Repository;
use crate::proto::twintail_manifest::Manifest;
use serde_json::Value;
use sqlx::Row;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for AddInstall {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "add_install" }

    // TODO: wire up fucking downloading when time comes
    fn execute(app: &AppHandle, args: Self::Args) -> Result<Self::Output, String> {
        let manifest_id = args["manifest"].as_str().ok_or("Manifest must be a string!")?;
        let install_path = args["install_path"].as_str().ok_or("Install path must be a string!")?;
        let (game, region) = Repository::discover(&app.path().app_data_dir().ok_or("No app data directory!")?.join("manifests"))
            .iter()
            .find_map(|repository| match repository.manifest(manifest_id).ok()?.manifest {
                Some(Manifest::GameManifest(game)) => {
                    let index = repository.index().ok()?;
                    let region = index.entries.as_array().into_iter().flatten().flat_map(|entry| entry["regions"].as_array().into_iter().flatten()).find(|region| region["id"] == manifest_id).and_then(|region| region["display_name"].as_str()).map(str::to_owned)?;
                    Some((game, region))
                }
                _ => None,
            })
            .ok_or(format!("No game manifest {manifest_id} listed in a repository index!"))?;

        if [crate::proto::GameStatusInfo::GameStatusReserved as i32, crate::proto::GameStatusInfo::GameStatusEos as i32].contains(&game.status) {
            return Err(format!("{} can't be installed right now!", game.display_name));
        }

        let servers: Vec<&str> = game.paths.iter().flat_map(|paths| &paths.variants).map(|variant| variant.key.as_str()).collect();
        let server = args["server"].as_str().filter(|server| servers.contains(server)).or(servers.first().copied()).unwrap_or_default();
        let paths = game.paths.iter().flat_map(|paths| &paths.variants).find(|variant| variant.key == server).and_then(|variant| variant.paths.clone()).or_else(|| game.paths.clone()).unwrap_or_default();
        if !game.feature_flags.and_then(|flags| flags.steam_importable).unwrap_or(false) && game.steam_info.as_ref().is_some_and(|steam| [&steam.appid_txt_path, &steam.steamapi64_dll_path].into_iter().any(|path| !path.is_empty() && std::path::Path::new(install_path).join(path).exists())) {
            return Err(format!("{} can't be imported from a Steam install!", game.display_name));
        }
        let main_executable = paths.main_executable.as_str();
        if main_executable.is_empty() || !std::path::Path::new(install_path).join(main_executable).is_file() {
            return Err(format!("{main_executable} was not found in {install_path}!"));
        }

        let db = app.state::<DbInstances>();
        let version = args["version"].as_str().filter(|version| !version.is_empty()).unwrap_or(&game.latest_version);
        let (assets, version_assets) = (game.asset_info.clone().unwrap_or_default(), game.version_list.iter().find(|entry| entry.version == version).and_then(|entry| entry.asset_info.clone()).unwrap_or_default());
        let icon = if version_assets.game_icon_url.is_empty() { assets.game_icon_url } else { version_assets.game_icon_url };
        let background = if version_assets.game_background_url.is_empty() { assets.game_background_url } else { version_assets.game_background_url };
        let (runner_id, runner_version) = args["runner"].as_str().and_then(|runner| runner.split_once('|')).unwrap_or_default();
        let install = db.insert("installs", &[("name", game.display_name.as_str().into()), ("version", version.into()), ("manifest", manifest_id.into()), ("region", region.into()), ("server", server.into()), ("icon", icon.into()), ("background", background.into()), ("install_path", install_path.into()), ("prefix_path", args["prefix_path"].as_str().unwrap_or_default().into())]).ok_or("Failed to add the install!")?;
        let install_id: i64 = install.get("id");
        let template = db.insert("install_templates", &[("install_id", install_id.into())]).ok_or("Failed to add the install template!")?;
        let template_id: i64 = template.get("id");
        let mut settings: Value = serde_json::from_str(&template.get::<String, _>("settings")).map_err(|e| e.to_string())?;
        settings["runner"] = serde_json::json!({ "id": runner_id, "version": runner_version });
        settings["ignore_updates"] = args["ignore_updates"].as_bool().unwrap_or(false).into();
        let flags = game.feature_flags.clone().unwrap_or_default();
        if let Some(api) = game.graphics_api_config.first().filter(|_| flags.graphics_api.unwrap_or(false)) {
            settings["graphics_api"] = api.engine_argument.clone().into();
        }
        if let Some(fps) = game.keqing_unlock_options.first().filter(|_| flags.keqing_unlock.unwrap_or(false)) {
            settings["keqing_unlock"]["fps"] = fps.clone().into();
        }
        db.update("install_templates", &[("settings", settings.to_string().into())], &[("id", template_id.into())]);
        db.update("installs", &[("install_template_id", template_id.into())], &[("id", install_id.into())]);

        log::info!("Added install {install_id} for {manifest_id} at {install_path}");
        Ok(install_id.to_string().into())
    }
}
