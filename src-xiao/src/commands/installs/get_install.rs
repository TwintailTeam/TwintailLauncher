use crate::commands::installs::GetInstall;
use crate::managers::database_manager::DbInstances;
use crate::managers::repository_manager::Repository;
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
        let install_path = std::path::PathBuf::from(row.get::<String, _>("install_path"));
        let version: String = row.get("version");

        let repositories = Repository::list(&app.path().app_data_dir().ok_or("No app data directory!")?.join("manifests"));
        let game = crate::utils::find_game(&repositories, &row.get::<String, _>("manifest")).map(|(_, game)| game).unwrap_or_default();
        let flags = game.feature_flags.unwrap_or_default();

        let templates = db.select("install_templates", &[("id", row.get::<Option<i64>, _>("install_template_id").into())]);
        let mut template = templates.first().map_or(Value::Null, |template| {
            json!({
                "id": template.get::<i64, _>("id").to_string(),
                "name": template.get::<String, _>("name"),
                "settings": serde_json::from_str::<Value>(&template.get::<String, _>("settings")).unwrap_or_default(),
                "runner_settings": serde_json::from_str::<Value>(&template.get::<String, _>("runner_settings")).unwrap_or_default(),
            })
        });

        let graphics_api_config = if flags.graphics_api() { game.graphics_api_config.as_slice() } else { &[] };
        if let Some(api) = graphics_api_config.first().filter(|_| template["settings"]["graphics_api"] == "") {
            template["settings"]["graphics_api"] = api.engine_argument.clone().into();
        }

        let keqing_unlock_options = if flags.keqing_unlock() { game.keqing_unlock_options.as_slice() } else { &[] };
        if let Some(fps) = keqing_unlock_options.first().filter(|_| template["settings"]["keqing_unlock"]["fps"] == "") {
            template["settings"]["keqing_unlock"]["fps"] = fps.clone().into();
        }

        let steam_files = game.steam_info.as_ref().map(|steam| [steam.appid_txt_path.as_str(), steam.steamapi64_dll_path.as_str()]).unwrap_or_default();
        let steam_imported = flags.steam_importable() && steam_files.iter().any(|path| !path.is_empty() && install_path.join(path).exists());

        let segments = |version: &str| {
            let mut parts: Vec<u64> = version.split('.').map(|part| part.parse().unwrap_or(0)).collect();
            while parts.last() == Some(&0) {
                parts.pop();
            }
            parts
        };
        let update_available = flags.enable_patch() && segments(&game.latest_version) > segments(&version);

        let mi_name = game.xxmi_config.as_ref().map(|xxmi| xxmi.mi_name.as_str()).unwrap_or_default();
        let mods_path = if flags.xxmi() && !mi_name.is_empty() { std::path::Path::new(&settings.get::<String, _>("xxmi_path")).join(mi_name).join("Mods").to_string_lossy().into_owned() } else { String::new() };

        // rust rover is stupid mark as unused so it does not trip
        #[allow(unused)]
        let (server, paths) = crate::utils::game_server(&game, &crate::utils::installed_server(&game, &install_path).unwrap_or_else(|| row.get("server")));

        let version_assets = game.version_list.iter().find(|entry| entry.version == version).and_then(|entry| entry.asset_info.clone()).unwrap_or_default();
        let live_background = if version_assets.game_live_background_url.is_empty() { game.asset_info.as_ref().map(|assets| assets.game_live_background_url.clone()).unwrap_or_default() } else { version_assets.game_live_background_url };

        let scenario_config: Vec<Value> = game.scenario_config.iter().filter(|_| flags.scenario_config() && flags.multiple_scenarios_allowed()).map(|scenario| json!({ "id": scenario.id, "name": scenario.name, "description": scenario.description })).collect();

        let selected = format!("{}|{}", template["settings"]["runner"]["id"].as_str().unwrap_or_default(), template["settings"]["runner"]["version"].as_str().unwrap_or_default());
        // rust rover is stupid mark as unused so it does not trip
        #[allow(unused)]
        let runners = crate::utils::game_runners(app, &repositories, &game, &settings.get::<String, _>("default_compat_runner_path"), &selected);

        Ok(json!({
            "install": {
                "id": id.to_string(),
                "name": row.get::<String, _>("name"),
                "version": version,
                "manifest": row.get::<String, _>("manifest"),
                "region": row.get::<String, _>("region"),
                "server": server,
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
            "manifest": {
                "feature_flags": game.feature_flags,
                "keqing_unlock_options": keqing_unlock_options,
                "graphics_api_config": graphics_api_config,
                "paths": paths,
                "live_background": live_background,
                "audio_langs": crate::utils::installed_audio_langs(&game, &install_path),
                "scenarios": crate::utils::installed_scenarios(&game, &install_path),
                "scenario_config": scenario_config,
            },
            "steam_imported": steam_imported,
            "mods_path": mods_path,
            "templates": db.select("install_templates", &[("install_id", id.into())]).iter().map(|template| json!({ "id": template.get::<i64, _>("id").to_string(), "name": template.get::<String, _>("name") })).collect::<Vec<_>>(),
            "update_available": update_available,
            "runners": runners,
        }))
    }
}
