use crate::commands::settings::GetAppSettings;
use crate::managers::database_manager::DbInstances;
use sqlx::{Column, Row};
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for GetAppSettings {
    type Args = serde_json::Value;
    type Output = serde_json::Value;

    fn name() -> &'static str { "get_app_settings" }

    fn execute(app: &AppHandle, _args: Self::Args) -> Result<Self::Output, String> {
        let db = app.state::<DbInstances>();
        let rows = db.select("application_settings", &[("id", 1.into())]);
        let row = rows.first().ok_or("application settings row is missing")?;
        let mut settings = row.columns().iter().filter(|column| column.name() != "id").map(|column| (column.name().to_owned(), row.try_get::<i64, _>(column.ordinal()).map(Into::into).unwrap_or_else(|_| row.get::<String, _>(column.ordinal()).into()))).collect::<serde_json::Map<_, _>>();
        settings.insert("theme".into(), crate::utils::app_theme_to_color(row.get("app_theme")).into());
        Ok(settings.into())
    }
}
