use crate::managers::database_manager::DbInstances;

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

    let db = app.state::<DbInstances>();
    let settings = db.select("application_settings", &[("id", 1.into())]);
    // -1 prompt on close, 0 exit, 1 hide to tray
    app.window().set_prevent_close(settings.first().is_some_and(|row| sqlx::Row::get::<i64, _>(row, "tray_hide") != 0));
    log::info!("Loaded application system tray!");
}

pub fn on_close_requested(app: &xiao::AppHandle, payload: serde_json::Value) {
    if payload["prevented"].as_bool() != Some(true) {
        return;
    }
    let db = app.state::<DbInstances>();
    let settings = db.select("application_settings", &[("id", 1.into())]);
    match settings.first().map(|row| sqlx::Row::get::<i64, _>(row, "tray_hide")) {
        Some(1) => {
            app.window().hide();
            app.tray().set_item_text("toggle", "Show");
        }
        Some(-1) => app.emit("launcher://prompt", serde_json::json!({ "kind": "tray" })),
        _ => {}
    }
}
