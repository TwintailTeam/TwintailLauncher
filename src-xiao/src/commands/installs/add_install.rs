use crate::commands::installs::AddInstall;
use crate::managers::database_manager::DbInstances;
use crate::managers::repository_manager::Repository;
use serde_json::{Value, json};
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
        let repositories = Repository::list(&app.path().app_data_dir().ok_or("No app data directory!")?.join("manifests"));
        let (repository, game) = crate::utils::find_game(&repositories, manifest_id).ok_or(format!("No game manifest {manifest_id}!"))?;
        let region = repository.region(manifest_id).and_then(|region| region["display_name"].as_str().map(str::to_owned)).ok_or(format!("{manifest_id} is not listed in its repository index!"))?;
        let flags = game.feature_flags.unwrap_or_default();

        if matches!(game.status(), crate::proto::GameStatusInfo::GameStatusReserved | crate::proto::GameStatusInfo::GameStatusEos) {
            return Err(format!("{} can't be installed right now!", game.display_name));
        }

        let steam_files = game.steam_info.as_ref().map(|steam| [steam.appid_txt_path.as_str(), steam.steamapi64_dll_path.as_str()]).unwrap_or_default();
        if !flags.steam_importable() && steam_files.iter().any(|path| !path.is_empty() && std::path::Path::new(install_path).join(path).exists()) {
            return Err(format!("{} can't be imported from a Steam install!", game.display_name));
        }

        let (server, paths) = crate::utils::game_server(&game, &args["server"].as_str().filter(|server| !server.is_empty()).map(str::to_owned).or_else(|| crate::utils::installed_server(&game, std::path::Path::new(install_path))).unwrap_or_default());
        if paths.main_executable.is_empty() || !std::path::Path::new(install_path).join(&paths.main_executable).is_file() {
            return Err(format!("{} was not found in {install_path}!", paths.main_executable));
        }

        let version = args["version"].as_str().filter(|version| !version.is_empty()).unwrap_or(&game.latest_version);
        let assets = game.asset_info.clone().unwrap_or_default();
        let version_assets = game.version_list.iter().find(|entry| entry.version == version).and_then(|entry| entry.asset_info.clone()).unwrap_or_default();
        let icon = if version_assets.game_icon_url.is_empty() { assets.game_icon_url } else { version_assets.game_icon_url };
        let background = if version_assets.game_background_url.is_empty() { assets.game_background_url } else { version_assets.game_background_url };

        let db = app.state::<DbInstances>();
        let mut values = vec![("name", game.display_name.as_str().into()), ("version", version.into()), ("manifest", manifest_id.into()), ("region", region.into()), ("server", server.into()), ("icon", icon.into()), ("background", background.into()), ("install_path", install_path.into()), ("prefix_path", args["prefix_path"].as_str().unwrap_or_default().into())];
        // Downloads pass the id get_download_info showed, imports let the table pick one
        if let Some(id) = args["id"].as_str().and_then(|id| id.parse::<i64>().ok()) {
            values.push(("id", id.into()));
        }
        let install = db.insert("installs", &values).ok_or("Failed to add the install!")?;
        let install_id: i64 = install.get("id");
        let template = db.insert("install_templates", &[("install_id", install_id.into())]).ok_or("Failed to add the install template!")?;
        let template_id: i64 = template.get("id");

        let mut settings: Value = serde_json::from_str(&template.get::<String, _>("settings")).map_err(|e| e.to_string())?;
        let (runner_id, runner_version) = args["runner"].as_str().and_then(|runner| runner.split_once('|')).unwrap_or_default();
        settings["runner"] = json!({ "id": runner_id, "version": runner_version });
        settings["ignore_updates"] = args["ignore_updates"].as_bool().unwrap_or(false).into();

        if let Some(api) = game.graphics_api_config.first().filter(|_| flags.graphics_api()) {
            settings["graphics_api"] = api.engine_argument.clone().into();
        }

        if let Some(fps) = game.keqing_unlock_options.first().filter(|_| flags.keqing_unlock()) {
            settings["keqing_unlock"]["fps"] = fps.clone().into();
        }

        db.update("install_templates", &[("settings", settings.to_string().into())], &[("id", template_id.into())]);
        db.update("installs", &[("install_template_id", template_id.into())], &[("id", install_id.into())]);

        log::info!("Added install {install_id} for {manifest_id} at {install_path}");
        Ok(json!({ "id": install_id.to_string(), "name": install.get::<String, _>("name"), "icon": install.get::<String, _>("icon"), "manifest": manifest_id }))
    }
}
