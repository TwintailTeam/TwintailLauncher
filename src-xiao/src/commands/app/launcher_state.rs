use crate::commands::app::GetLauncherState;
use crate::managers::network_manager::LauncherState;
use serde_json::Value;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for GetLauncherState {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "get_launcher_state" }

    fn execute(app: &AppHandle, _args: Self::Args) -> Result<Self::Output, String> {
        let state = app.state::<LauncherState>();
        Ok(serde_json::json!({ "offline": state.offline.load(std::sync::atomic::Ordering::Relaxed), "slow": state.slow.load(std::sync::atomic::Ordering::Relaxed), "update_available": state.update_available.load(std::sync::atomic::Ordering::Relaxed) }))
    }
}
