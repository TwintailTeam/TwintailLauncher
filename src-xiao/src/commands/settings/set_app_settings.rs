use crate::commands::settings::{GetAppSettings, SetAppSettings};
use crate::managers::database_manager::{DbInstances, DbValue};
use serde_json::Value;
use sqlx::Column;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for SetAppSettings {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "set_app_settings" }

    fn execute(app: &AppHandle, args: Self::Args) -> Result<Self::Output, String> {
        let db = app.state::<DbInstances>();
        let key = args["key"].as_str().ok_or("key must be a string")?;
        if key == "id" || !db.select("application_settings", &[("id", 1.into())]).first().is_some_and(|row| sqlx::Row::columns(row).iter().any(|column| column.name() == key)) {
            return Err(format!("Unknown setting `{key}`"));
        }

        let value: DbValue = match &args["value"] {
            Value::Bool(value) => (*value).into(),
            Value::Number(value) => value.as_i64().ok_or(format!("`{key}` must be a whole number"))?.into(),
            Value::String(value) => value.as_str().into(),
            _ => return Err(format!("`{key}` must be a bool, number or string!")),
        };

        if !db.update("application_settings", &[(key, value)], &[("id", 1.into())]) {
            return Err(format!("Failed to save `{key}`"));
        }

        if key == "tray_hide" {
            app.window().set_prevent_close(args["value"].as_bool() == Some(true));
        }
        // Everything as stored now, theme included
        GetAppSettings::execute(app, Value::Null)
    }
}
