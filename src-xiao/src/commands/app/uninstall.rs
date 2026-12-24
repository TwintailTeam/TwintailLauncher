use crate::commands::app::Uninstall;
use crate::managers::database_manager::DbInstances;
use serde_json::Value;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for Uninstall {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "uninstall" }

    fn execute(app: &AppHandle, args: Self::Args) -> Result<Self::Output, String> {
        let path = std::path::PathBuf::from(args["path"].as_str().ok_or("Path must be a string!")?);
        match args["type"].as_str() {
            Some("runner") => {
                let db = app.state::<DbInstances>();
                let settings = db.select("application_settings", &[("id", 1.into())]);
                let roots: Vec<std::path::PathBuf> = settings.first().map(|row| std::path::PathBuf::from(sqlx::Row::get::<String, _>(row, "default_compat_runner_path"))).into_iter().chain([".steam/root/compatibilitytools.d", ".local/share/Steam/compatibilitytools.d"].into_iter().filter_map(|steam| app.path().home_dir().map(|home| home.join(steam)))).filter_map(|root| root.canonicalize().ok()).collect();
                let (Some(parent), Some(name)) = (path.parent(), path.file_name().and_then(|name| name.to_str())) else { return Err(format!("{} is not a runner folder!", path.display())) };
                let parent = parent.canonicalize().map_err(|e| format!("{}: {e}", parent.display()))?;
                if !roots.contains(&parent) {
                    return Err(format!("{} is not inside a runner folder!", path.display()));
                }
                let target = format!("{name}/");
                let files = fischl::utils::files::FileManager::new(&parent, &[&target], false, true, false).map_err(|e| e.to_string())?;
                crate::utils::run_async_command(files.remove(&target)).map_err(|e| e.to_string())?;
                log::info!("Uninstalled runner {}", path.display());
                Ok(Value::Null)
            }
            Some(kind) => Err(format!("Cannot uninstall a {kind}")),
            None => Err("Type must be a string!".to_owned()),
        }
    }
}
