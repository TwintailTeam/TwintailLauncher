use crate::commands::app::GetRunners;
use crate::managers::database_manager::DbInstances;
use crate::managers::repository_manager::Repository;
use serde_json::{Value, json};
use sqlx::Row;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for GetRunners {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "get_runners" }

    fn execute(app: &AppHandle, _args: Self::Args) -> Result<Self::Output, String> {
        let db = app.state::<DbInstances>();
        let settings = db.select("application_settings", &[("id", 1.into())]);
        let runners_path = settings.first().map(|row| row.get::<String, _>("default_compat_runner_path")).ok_or("No application settings!")?;
        let repositories = Repository::list(&app.path().app_data_dir().ok_or("No app data directory!")?.join("manifests"));
        let (mut runners, folders) = crate::utils::find_runners(app, &repositories, &runners_path, |_| true, false);

        // Unknown runner detection
        let mut unknown: Vec<Value> = folders
            .into_iter()
            .filter_map(|folder| {
                let tool = crate::utils::run_async_command(fischl::utils::vdf_parser::VdfParser::new(folder.join("compatibilitytool.vdf"), false, false).read()).ok()?.compat_tools().into_iter().next()?;
                let binary = crate::utils::run_async_command(fischl::utils::vdf_parser::VdfParser::new(folder.join("toolmanifest.vdf"), false, false).read()).ok().and_then(|vdf| vdf.tool_manifest()).and_then(|manifest| manifest.commandline.split_whitespace().next().map(|binary| folder.join(binary.trim_start_matches('/'))));
                Some(json!({ "name": tool.display_name, "path": folder, "binary": binary }))
            })
            .collect();
        if !unknown.is_empty() {
            unknown.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
            runners.push(json!({ "id": "unknown", "display_name": "Unknown", "custom": true, "type": "Unknown", "maintainer_info": { "name": "Various Contributors", "source_url": "", "website_url": "", "community_url": "" }, "installed": unknown, "downloadable": [] }));
        }
        Ok(runners.into())
    }
}
