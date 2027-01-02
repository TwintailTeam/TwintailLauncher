use crate::commands::app::AnswerPrompt;
use crate::managers::database_manager::DbInstances;
use serde_json::Value;
use sqlx::{Column, Row};
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for AnswerPrompt {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "answer_prompt" }

    fn execute(app: &AppHandle, args: Self::Args) -> Result<Self::Output, String> {
        let db = app.state::<DbInstances>();
        let kind = args["kind"].as_str().ok_or("Kind must be a string!")?;
        let choice = args["choice"].as_str().ok_or("Choice must be a string!")?;

        let settings_changed = || -> Result<(), String> {
            let rows = db.select("application_settings", &[("id", 1.into())]);
            let row = rows.first().ok_or("application settings row is missing")?;
            let mut settings = row.columns().iter().filter(|column| column.name() != "id").map(|column| (column.name().to_owned(), row.try_get::<i64, _>(column.ordinal()).map(Into::into).unwrap_or_else(|_| row.get::<String, _>(column.ordinal()).into()))).collect::<serde_json::Map<_, _>>();
            settings.insert("theme".into(), crate::utils::app_theme_to_color(row.get("app_theme")).into());
            app.emit("launcher://application-settings", settings);
            Ok(())
        };

        match kind {
            "tray" => {
                let hide = match choice {
                    "hide" => true,
                    "exit" => false,
                    _ => return Err(format!("Unknown choice `{choice}` for prompt `{kind}`")),
                };

                if !db.update("application_settings", &[("tray_hide", hide.into())], &[("id", 1.into())]) {
                    return Err("Failed to save `tray_hide`".into());
                }
                settings_changed()?;

                if hide {
                    app.window().hide();
                    app.tray().set_item_text("toggle", "Show");
                } else {
                    app.exit(0);
                }
            }
            "donation" => match choice {
                "never" => {
                    if !db.update("application_settings", &[("donation_annoy", false.into())], &[("id", 1.into())]) {
                        return Err("Failed to save `donation_annoy`".into());
                    }
                    settings_changed()?;
                }
                "donate" => app.emit("launcher://donate", serde_json::json!({})),
                _ => return Err(format!("Unknown choice `{choice}` for prompt `{kind}`")),
            },
            _ => return Err(format!("Unknown prompt `{kind}`")),
        }
        Ok(Value::Null)
    }
}
