use crate::commands::app::AnswerPrompt;
use crate::commands::settings::GetAppSettings;
use crate::managers::database_manager::DbInstances;
use serde_json::Value;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for AnswerPrompt {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "answer_prompt" }

    fn execute(app: &AppHandle, args: Self::Args) -> Result<Self::Output, String> {
        let kind = args["kind"].as_str().ok_or("Kind must be a string!")?;
        let choice = args["choice"].as_str().ok_or("Choice must be a string!")?;

        match kind {
            "tray" => {
                let hide = match choice {
                    "hide" => true,
                    "exit" => false,
                    _ => return Err(format!("Unknown choice `{choice}` for prompt `{kind}`")),
                };

                if !app.state::<DbInstances>().update("application_settings", &[("tray_hide", hide.into())], &[("id", 1.into())]) {
                    return Err("Failed to save `tray_hide`".into());
                }

                if hide {
                    app.window().hide();
                    app.tray().set_item_text("toggle", "Show");
                } else {
                    app.exit(0);
                }
            }
            "donation" => {
                if choice != "never" {
                    return Err(format!("Unknown choice `{choice}` for prompt `{kind}`"));
                }

                if !app.state::<DbInstances>().update("application_settings", &[("donation_annoy", false.into())], &[("id", 1.into())]) {
                    return Err("Failed to save `donation_annoy`".into());
                }
            }
            _ => return Err(format!("Unknown prompt `{kind}`")),
        }
        GetAppSettings::execute(app, Value::Null)
    }
}
