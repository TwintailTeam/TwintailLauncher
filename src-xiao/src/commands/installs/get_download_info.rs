use crate::commands::installs::GetDownloadInfo;
use crate::managers::database_manager::DbInstances;
use crate::managers::repository_manager::Repository;
use serde_json::{Value, json};
use sqlx::Row;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for GetDownloadInfo {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "get_download_info" }

    fn execute(app: &AppHandle, args: Self::Args) -> Result<Self::Output, String> {
        let manifest_id = args["id"].as_str().ok_or("Id must be a string!")?;
        let repositories = Repository::list(&app.path().app_data_dir().ok_or("No app data directory!")?.join("manifests"));
        let (repository, game) = crate::utils::find_game(&repositories, manifest_id).ok_or(format!("No game manifest {manifest_id}!"))?;
        let flags = game.feature_flags.unwrap_or_default();
        let db = app.state::<DbInstances>();
        let settings = db.select("application_settings", &[("id", 1.into())]);
        let settings = settings.first().ok_or("No application settings!")?;

        if matches!(game.status(), crate::proto::GameStatusInfo::GameStatusReserved | crate::proto::GameStatusInfo::GameStatusEos) {
            return Err(format!("{} can't be installed right now!", game.display_name));
        }

        let names = repository.region(manifest_id).map(|region| region["servers"].clone()).unwrap_or_default();
        let mut servers = Vec::new();
        for variant in game.paths.iter().flat_map(|paths| &paths.variants) {
            let name = names.as_array().into_iter().flatten().find(|entry| entry["id"] == variant.key).and_then(|entry| entry["display_name"].as_str()).unwrap_or(&variant.key);
            servers.push(json!({ "id": variant.key, "name": name }));
        }

        let mut versions = Vec::new();
        for entry in game.version_list.iter().filter(|entry| entry.version == game.latest_version).chain(game.version_list.iter().filter(|entry| entry.version != game.latest_version)) {
            let assets = entry.asset_info.clone().unwrap_or_default();
            versions.push(json!({ "version": entry.version, "background": assets.game_background_url, "live_background": assets.game_live_background_url }));
        }

        let scenarios: Vec<Value> = game.scenario_config.iter().filter(|_| flags.scenario_config()).map(|scenario| json!({ "id": scenario.id, "name": scenario.name, "description": scenario.description })).collect();

        let runners = crate::utils::game_runners(app, &repositories, &game, &settings.get::<String, _>("default_compat_runner_path"), "");
        let runner = runners.iter().find(|runner| runner["recommended"] == true).or(runners.first()).map_or(Value::from(""), |runner| runner["value"].clone());

        let assets = game.asset_info.clone().unwrap_or_default();

        // allocate id same how database generate one for existing installs, done this retarded way to show it on popup
        let millis = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e| e.to_string())?.as_millis() as i64;
        let install_id = ((millis - 1767225600000) << 22) | (std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), millis) as i64 & 0x3FFFFF);

        Ok(json!({
            "display_name": game.display_name,
            "icon": assets.game_icon_url,
            "background": assets.game_background_url,
            "live_background": assets.game_live_background_url,
            "versions": versions,
            "servers": servers,
            "scenarios": scenarios,
            "runners": runners,
            "runner": runner,
            "install_path": std::path::Path::new(&settings.get::<String, _>("default_install_path")).join(&game.id),
            // Downloads land in a folder named after the install id, add_install inserts this same id
            "install_id": install_id.to_string(),
            "install_folder": format!("{}{install_id}", std::path::MAIN_SEPARATOR),
            "prefix_path": std::path::Path::new(&settings.get::<String, _>("default_compat_prefix_path")).join(&game.id),
        }))
    }
}
