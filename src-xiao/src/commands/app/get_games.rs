use crate::commands::app::GetGames;
use crate::managers::repository_manager::Repository;
use crate::proto::twintail_manifest::Manifest;
use serde_json::{Value, json};
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for GetGames {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "get_games" }

    fn execute(app: &AppHandle, _args: Self::Args) -> Result<Self::Output, String> {
        let manifests_dir = app.path().app_data_dir().ok_or("No app data directory!")?.join("manifests");
        let mut repositories = Repository::discover(&manifests_dir);
        repositories.sort_by(|a, b| a.id.cmp(&b.id));

        let mut games = Vec::new();
        for repository in &repositories {
            let index = match repository.index() {
                Ok(index) => index,
                Err(e) => {
                    log::warn!("Skipping repository {}: {e}", repository.id);
                    continue;
                }
            };

            for entry in index.entries.as_array().into_iter().flatten().filter(|entry| entry["regions"].is_array()) {
                let regions: Vec<Value> = entry["regions"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|region| {
                        let id = region["id"].as_str()?;
                        match repository.manifest(id) {
                            Ok(manifest) => match manifest.manifest {
                                Some(Manifest::GameManifest(game)) => {
                                    let assets = game.asset_info.unwrap_or_default();
                                    let developer = game.developer_info.unwrap_or_default();
                                    Some(json!({
                                        "id": id,
                                        "region": region["display_name"],
                                        "display_name": game.display_name,
                                        "description": game.description,
                                        "status": crate::proto::GameStatusInfo::try_from(game.status).unwrap_or(crate::proto::GameStatusInfo::GameStatusUnknown).as_str_name(),
                                        "latest_version": game.latest_version,
                                        "icon": assets.game_icon_url,
                                        "hero": assets.game_hero_url,
                                        "background": assets.game_background_url,
                                        "live_background": assets.game_live_background_url,
                                        "developer": developer.developer_name,
                                        "publisher": developer.publisher_name,
                                    }))
                                }
                                _ => None,
                            },
                            Err(e) => {
                                log::warn!("Skipping {id} from {}: {e}", repository.id);
                                None
                            }
                        }
                    })
                    .collect();

                if !regions.is_empty() {
                    games.push(json!({ "key": entry["key"], "name": entry["name"], "repo": repository.id, "regions": regions }));
                }
            }
        }
        Ok(games.into())
    }
}
