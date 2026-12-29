use crate::commands::installs::GetInstalls;
use crate::managers::database_manager::DbInstances;
use serde_json::{Value, json};
use sqlx::Row;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for GetInstalls {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "get_installs" }

    fn execute(app: &AppHandle, _args: Self::Args) -> Result<Self::Output, String> {
        let db = app.state::<DbInstances>();
        let mut rows = db.select("installs", &[]);
        rows.sort_by_key(|row| (row.get::<i64, _>("sort_order"), row.get::<i64, _>("id")));
        Ok(rows.iter().map(|row| json!({ "id": row.get::<i64, _>("id").to_string(), "name": row.get::<String, _>("name"), "icon": row.get::<String, _>("icon"), "manifest": row.get::<String, _>("manifest") })).collect::<Vec<_>>().into())
    }
}
