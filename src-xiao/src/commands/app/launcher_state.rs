use crate::commands::app::GetLauncherState;
use serde_json::Value;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for GetLauncherState {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "get_launcher_state" }

    fn execute(_app: &AppHandle, _args: Self::Args) -> Result<Self::Output, String> { Ok(serde_json::json!({ "offline": false, "update_available": false })) }
}
