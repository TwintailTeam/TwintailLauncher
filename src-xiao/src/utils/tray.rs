use crate::managers::database_manager::DbInstances;
use sqlx::Row;

pub fn init_tray(app: &xiao::AppHandle) {
    app.tray().set_menu(&[xiao::MenuItem::new("toggle", "Hide"), xiao::MenuItem::new("kill", "Exit")]);

    app.tray().on_menu_click(|app, id| match id {
        "toggle" => {
            if app.window().is_visible() {
                app.window().hide();
                app.tray().set_item_text("toggle", "Show");
            } else {
                app.window().show();
                app.window().focus();
                app.tray().set_item_text("toggle", "Hide");
            }
        }
        "kill" => {
            app.exit(0);
        }
        &_ => {}
    });

    app.tray().on_activated(|app, activation| {
        if activation == xiao::TrayActivation::Trigger {
            app.window().show();
            app.window().focus();
            app.tray().set_item_text("toggle", "Hide");
        }
    });

    // get jolly with it (https://klipy.com/gifs/cat-the-voices-2)
    if super::december_start(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |duration| duration.as_secs() as i64)).is_some() {
        app.tray().set_icon("qrc:/xiao/dist/jolly.png");
        app.window().set_icon("qrc:/xiao/dist/jolly.png");
        app.tray().set_tooltip("Jollytail Launcher");
        app.window().set_title("Jollytail Launcher");
    }

    let db = app.state::<DbInstances>();
    let settings = db.select("application_settings", &[("id", 1.into())]);
    // -1 prompt on close, 0 exit, 1 hide to tray
    app.window().set_prevent_close(settings.first().is_some_and(|row| row.get::<i64, _>("tray_hide") != 0));
    log::info!("Loaded application system tray!");
}

pub fn on_close_requested(app: &xiao::AppHandle, payload: serde_json::Value) {
    if payload["prevented"].as_bool() != Some(true) {
        return;
    }
    let db = app.state::<DbInstances>();
    let settings = db.select("application_settings", &[("id", 1.into())]);
    match settings.first().map(|row| row.get::<i64, _>("tray_hide")) {
        Some(1) => {
            app.window().hide();
            app.tray().set_item_text("toggle", "Show");
        }
        Some(-1) => crate::utils::show_dialog(app, "tray", "confirm", "Hide to tray?", "Keep the launcher running in the system tray when you close the window?\nYou can change this later in Application Settings.", &[("Exit", "secondary", "exit"), ("Hide to tray", "primary", "hide")]),
        _ => {}
    }
}
