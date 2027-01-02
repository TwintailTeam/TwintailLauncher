mod commands;
mod managers;
#[allow(dead_code)]
mod proto;
mod utils;

xiao::include_config!();

pub fn run() {
    let logger =
        xiao::Logger::new().filter(|metadata| !metadata.target().contains("h2")).filter(|metadata| !metadata.target().contains("tracing")).filter(|metadata| !metadata.target().contains("hyper")).max_file_size(8000000).clear_targets().targets([xiao::LogTarget::LogDir { file_name: Some("twintaillauncher".to_string()) }]).rotation_strategy(xiao::RotationStrategy::KeepSome(5)).timezone_strategy(xiao::TimezoneStrategy::UseLocal).level(if cfg!(debug_assertions) { log::LevelFilter::Trace } else { if std::env::var("TTL_DEBUG").is_ok() { log::LevelFilter::Debug } else { log::LevelFilter::Info } });
    let shell = xiao::Shell::new(CONFIG_JSON, QML_ENTRY);

    let on_ready: xiao::EventHandler = Box::new(|app, _payload| {
        static READY: std::sync::Once = std::sync::Once::new();
        READY.call_once(|| {
            // UGLY ASS HACK: fedora atomic garbage distros doing /home -> var/home symlink
            #[cfg(target_os = "linux")]
            let data_dir = {
                let d = app.path().app_data_dir().unwrap();
                if utils::is_flatpak() && std::fs::symlink_metadata("/home").map(|m| m.file_type().is_symlink()).unwrap_or(false) { std::fs::canonicalize(&d).unwrap_or(d) } else { d }
            };
            #[cfg(not(target_os = "linux"))]
            let data_dir = app.path().app_data_dir().unwrap();

            let manifests_dir = data_dir.join("manifests");
            app.manage(utils::run_async_command(managers::database_manager::DbInstances::setup_database(data_dir)));
            app.manage(managers::network_manager::LauncherState::default());
            managers::repository_manager::auto_sync(app.clone(), manifests_dir);
            managers::network_manager::monitor(app.clone());
            utils::tray::init_tray(app);
        });
    });

    let on_close: xiao::EventHandler = Box::new(utils::tray::on_close_requested);

    shell
        .logger(logger)
        .listeners(std::collections::HashMap::from([("app://ready", on_ready), ("window://close-requested", on_close)]))
        .commands(xiao::commands![commands::settings::GetAppSettings, commands::settings::SetAppSettings, commands::app::AnswerPrompt, commands::app::GetLauncherState, commands::app::GetGames, commands::app::GetRunners, commands::app::Opener, commands::app::Repair, commands::app::Uninstall, commands::installs::GetInstalls, commands::installs::GetInstall, commands::installs::SetInstall, commands::installs::AddInstall, commands::installs::GetDownloadInfo, commands::installs::GetDownloadSize])
        .on_exit(|app| {
            if let Some(db) = app.try_state::<managers::database_manager::DbInstances>() {
                utils::run_async_command(async { db.0.lock().await.get("db").unwrap().close().await });
            }
        })
        .run();
}
