use crate::commands::app::Opener;
use serde_json::Value;
use xiao::{AppHandle, OpenMode, XiaoCommand};

impl XiaoCommand for Opener {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "opener" }

    fn execute(app: &AppHandle, args: Self::Args) -> Result<Self::Output, String> {
        let target = args["target"].as_str().ok_or("Target must be a string!")?;
        match args["type"].as_str() {
            Some("url") => app.opener().open_url(target),
            Some("folder") if std::path::Path::new(target).is_dir() => app.opener().open_path(target, OpenMode::Open),
            Some("reveal") => app.opener().open_path(target, OpenMode::Reveal),
            Some(kind) => Err(format!("Cannot open {target} as {kind}")),
            None => Err("Type must be a string!".to_owned()),
        }?;
        Ok(Value::Null)
    }
}
