use crate::commands::app::Repair;
use crate::managers::database_manager::DbInstances;
use serde_json::Value;
use sqlx::Row;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for Repair {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "repair" }

    fn execute(app: &AppHandle, args: Self::Args) -> Result<Self::Output, String> {
        match args["type"].as_str() {
            Some("prefix") => {
                let id = args["id"].as_str().and_then(|id| id.parse::<i64>().ok()).ok_or("Id must be an install id string!")?;
                let db = app.state::<DbInstances>();
                let rows = db.select("installs", &[("id", id.into())]);
                let prefix = std::path::PathBuf::from(rows.first().ok_or(format!("No install {id}!"))?.get::<String, _>("prefix_path"));
                if !prefix.is_dir() {
                    return Ok(Value::Null);
                }
                let (Some(parent), Some(name)) = (prefix.parent(), prefix.file_name().and_then(|name| name.to_str())) else { return Err(format!("{} is not a prefix folder!", prefix.display())) };
                let target = format!("{name}/");
                let files = fischl::utils::files::FileManager::new(parent, &[&target], false, true, false).map_err(|e| e.to_string())?;
                crate::utils::run_async_command(async {
                    files.remove(&target).await?;
                    files.create_dir(name).await
                })
                .map_err(|e| e.to_string())?;
                log::info!("Repaired prefix {}", prefix.display());
                Ok(Value::Null)
            }
            Some(kind) => Err(format!("Cannot repair a {kind}")),
            None => Err("Type must be a string!".to_owned()),
        }
    }
}
