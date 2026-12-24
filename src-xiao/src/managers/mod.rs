use sqlx::SqlSafeStr;
use sqlx::migrate::{Migration, MigrationType};

pub mod database_manager;
pub mod network_manager;
pub mod repository_manager;

pub(crate) fn db_migrations() -> Vec<Migration> {
    vec![
        Migration::new(1, "init_application_settings_table".into(), MigrationType::ReversibleUp, r#"CREATE TABLE IF NOT EXISTS application_settings (id integer default 1 not null constraint application_settings_pk primary key autoincrement, boot_startup INT default 0 not null on conflict rollback, tray_hide INT default -1 not null on conflict rollback, download_speed_limit INT default 0 not null on conflict rollback, app_lang TEXT default 'en_US' not null on conflict rollback, stranger_repo_update_check INT default 0 not null on conflict rollback, game_start_action INT default 0 not null on conflict rollback, app_theme INT default 0 not null on conflict rollback, default_install_path TEXT default '%appdata%/installs' not null on conflict rollback, default_compat_runner_path TEXT default '%appdata%/compat/runners' not null on conflict rollback, default_compat_prefix_path TEXT default '%appdata%/compat/prefixes' not null on conflict rollback, compat_runtime_path TEXT default '%appdata%/compat/runtimes' not null on conflict rollback, default_addon_path TEXT default '%appdata%/addons' not null on conflict rollback, xxmi_path TEXT default '%appdata%/addons/xxmi' not null on conflict rollback, keqingunlock_path TEXT default '%appdata%/addons/keqingunlock' not null on conflict rollback, donation_annoy INT default 1 not null on conflict rollback, donation_last_shown INT default 0 not null on conflict rollback, donation_shown_count INT default 0 not null on conflict rollback, disable_live_backgrounds INT default 0 not null on conflict rollback); INSERT OR IGNORE INTO application_settings (id) VALUES (1);"#.into_sql_str(), false),
    ]
}

const MAX_MANIFEST_SIZE: u64 = 1024 * 1024 * 1024; // 1 GiB
const REPOSITORY_VERSION: i64 = 2;
pub(crate) const REPOSITORY_SYNC_INTERVAL: std::time::Duration = std::time::Duration::from_secs(10 * 60);
const NETWORK_CHECK_INTERVAL: std::time::Duration = std::time::Duration::from_secs(15);
const NETWORK_SLOW_LATENCY: std::time::Duration = std::time::Duration::from_secs(5);
const NETWORK_ENDPOINTS: &[&str] = &["https://store.steampowered.com", "https://one.one.one.one", "https://twintaillauncher.app"];

pub(crate) const DEFAULT_REPOSITORIES: &[(&str, &str)] = &[
    ("https://github.com/TwintailTeam/default-games", "main"),
    #[cfg(target_os = "linux")]
    ("https://github.com/TwintailTeam/default-runners", "linux"),
    #[cfg(target_os = "macos")]
    ("https://github.com/TwintailTeam/default-runners", "macos"),
];
