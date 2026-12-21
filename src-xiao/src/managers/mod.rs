pub mod database_manager;
pub mod repository_manager;

// Migration::new(1, "init_repository_table".into(), MigrationType::ReversibleUp, r#"CREATE TABLE IF NOT EXISTS "repository" ("id" string PRIMARY KEY,"github_id" string);"#.into_sql_str(), false),
pub(crate) const DB_MIGRATIONS: Vec<sqlx::migrate::Migration> = vec![];

// (url, branch) synced on startup
pub(crate) const DEFAULT_REPOSITORIES: &[(&str, &str)] = &[
    ("https://github.com/TwintailTeam/default-games", "main"),
    #[cfg(target_os = "linux")]
    ("https://github.com/TwintailTeam/default-runners", "linux"),
    #[cfg(target_os = "macos")]
    ("https://github.com/TwintailTeam/default-runners", "macos"),
];
