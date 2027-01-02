use crate::commands::app::Uninstall;
use crate::managers::database_manager::DbInstances;
use serde_json::Value;
use sqlx::Row;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for Uninstall {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "uninstall" }

    fn execute(app: &AppHandle, args: Self::Args) -> Result<Self::Output, String> {
        match args["type"].as_str() {
            Some("runner") => {
                let path = std::path::PathBuf::from(args["path"].as_str().ok_or("Path must be a string!")?);
                let db = app.state::<DbInstances>();
                let settings = db.select("application_settings", &[("id", 1.into())]);
                let roots: Vec<std::path::PathBuf> = settings.first().map(|row| std::path::PathBuf::from(row.get::<String, _>("default_compat_runner_path"))).into_iter().chain([".steam/root/compatibilitytools.d", ".local/share/Steam/compatibilitytools.d"].into_iter().filter_map(|steam| app.path().home_dir().map(|home| home.join(steam)))).filter_map(|root| root.canonicalize().ok()).collect();
                let (Some(parent), Some(name)) = (path.parent(), path.file_name().and_then(|name| name.to_str())) else { return Err(format!("{} is not a runner folder!", path.display())) };
                let parent = parent.canonicalize().map_err(|e| format!("{}: {e}", parent.display()))?;
                if !roots.contains(&parent) {
                    return Err(format!("{} is not inside a runner folder!", path.display()));
                }

                let target = format!("{name}/");
                let files = fischl::utils::files::FileManager::new(&parent, &[&target], false, true, false).map_err(|e| e.to_string())?;
                crate::utils::run_async_command(files.remove(&target)).map_err(|e| e.to_string())?;
                log::info!("Uninstalled runner {}", path.display());

                let id = args["id"].as_str().unwrap_or_default();
                let repositories = crate::managers::repository_manager::Repository::list(&app.path().app_data_dir().ok_or("No app data directory!")?.join("manifests"));
                let runners_path = settings.first().map(|row| row.get::<String, _>("default_compat_runner_path")).unwrap_or_default();
                Ok(crate::utils::find_runners(app, &repositories, &runners_path, |runner| runner == id, false).0.into_iter().next().unwrap_or(Value::Null))
            }
            Some("install") => {
                let id = args["id"].as_str().and_then(|id| id.parse::<i64>().ok()).ok_or("Id must be an install id string!")?;
                let db = app.state::<DbInstances>();
                let rows = db.select("installs", &[("id", id.into())]);
                let row = rows.first().ok_or(format!("No install {id}!"))?;
                let targets = [(!args["keep_game_data"].as_bool().unwrap_or(false)).then(|| row.get::<String, _>("install_path")), args["wipe_prefix"].as_bool().unwrap_or(false).then(|| row.get::<String, _>("prefix_path"))];
                for path in targets.iter().flatten().filter(|path| !path.is_empty()).map(std::path::Path::new).filter(|path| path.exists()) {
                    let (Some(parent), Some(name)) = (path.parent(), path.file_name().and_then(|name| name.to_str())) else { return Err(format!("{} cannot be removed!", path.display())) };
                    let target = format!("{name}/");
                    let files = fischl::utils::files::FileManager::new(parent, &[&target], false, true, false).map_err(|e| e.to_string())?;
                    crate::utils::run_async_command(files.remove(&target)).map_err(|e| e.to_string())?;
                }
                db.delete("installs", &[("id", id.into())]);
                log::info!("Uninstalled install {id}");
                Ok(Value::Null)
            }
            Some(kind) => Err(format!("Cannot uninstall a {kind}")),
            None => Err("Type must be a string!".to_owned()),
        }
    }
}
