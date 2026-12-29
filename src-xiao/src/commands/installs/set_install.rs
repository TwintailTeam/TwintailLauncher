use crate::commands::installs::SetInstall;
use crate::managers::database_manager::{DbInstances, DbValue};
use serde_json::{Value, json};
use sqlx::{Column, Row};
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for SetInstall {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "set_install" }

    fn execute(app: &AppHandle, args: Self::Args) -> Result<Self::Output, String> {
        let id = args["id"].as_str().and_then(|id| id.parse::<i64>().ok()).ok_or("Id must be an install id string!")?;
        let key = args["key"].as_str().ok_or("key must be a string")?;
        let value = &args["value"];
        let db = app.state::<DbInstances>();
        let rows = db.select("installs", &[("id", id.into())]);
        let row = rows.first().ok_or(format!("No install {id}!"))?;

        match key.split_once('.') {
            Some((column @ ("settings" | "runner_settings"), path)) => {
                let template_id = row.get::<Option<i64>, _>("install_template_id").ok_or(format!("Install {id} has no template!"))?;
                let templates = db.select("install_templates", &[("id", template_id.into())]);
                let template = templates.first().ok_or(format!("No install template {template_id}!"))?;
                let mut json: Value = serde_json::from_str(&template.get::<String, _>(column)).map_err(|e| e.to_string())?;
                let current = json.pointer_mut(&format!("/{}", path.replace('.', "/"))).ok_or(format!("Unknown setting `{key}`"))?;
                let same_shape = match (&*current, value) {
                    (Value::Object(current), Value::Object(value)) => current.len() == value.len() && current.keys().all(|key| value.contains_key(key)),
                    (current, value) => std::mem::discriminant(current) == std::mem::discriminant(value),
                };
                if !same_shape {
                    return Err(format!("`{key}` must be the same type as {current}!"));
                }
                *current = value.clone();
                if !db.update("install_templates", &[(column, json.to_string().into())], &[("id", template_id.into())]) {
                    return Err(format!("Failed to save `{key}`"));
                }
            }
            None if key == "install_template_id" => {
                let template_id = value.as_str().and_then(|template_id| template_id.parse::<i64>().ok()).ok_or("Template id must be a template id string!")?;
                if db.select("install_templates", &[("id", template_id.into()), ("install_id", id.into())]).is_empty() {
                    return Err(format!("Template {template_id} doesn't belong to install {id}!"));
                }
                if !db.update("installs", &[(key, template_id.into())], &[("id", id.into())]) {
                    return Err(format!("Failed to save `{key}`"));
                }
            }
            None if key != "id" && row.columns().iter().any(|column| column.name() == key) => {
                let value: DbValue = match value {
                    Value::Null => DbValue::Null,
                    Value::Bool(value) => (*value).into(),
                    Value::Number(value) => value.as_i64().ok_or(format!("`{key}` must be a whole number"))?.into(),
                    Value::String(value) => value.as_str().into(),
                    _ => return Err(format!("`{key}` must be a bool, number or string!")),
                };
                if !db.update("installs", &[(key, value)], &[("id", id.into())]) {
                    return Err(format!("Failed to save `{key}`"));
                }
            }
            _ => return Err(format!("Unknown setting `{key}`")),
        }

        let rows = db.select("installs", &[("id", id.into())]);
        let row = rows.first().ok_or(format!("No install {id}!"))?;
        let templates = db.select("install_templates", &[("id", row.get::<Option<i64>, _>("install_template_id").into())]);
        let template = templates.first().map_or(Value::Null, |template| {
            json!({
                "id": template.get::<i64, _>("id").to_string(),
                "name": template.get::<String, _>("name"),
                "settings": serde_json::from_str::<Value>(&template.get::<String, _>("settings")).unwrap_or_default(),
                "runner_settings": serde_json::from_str::<Value>(&template.get::<String, _>("runner_settings")).unwrap_or_default(),
            })
        });
        Ok(json!({
            "install": {
                "id": id.to_string(),
                "name": row.get::<String, _>("name"),
                "version": row.get::<String, _>("version"),
                "manifest": row.get::<String, _>("manifest"),
                "region": row.get::<String, _>("region"),
                "server": row.get::<String, _>("server"),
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
        }))
    }
}
