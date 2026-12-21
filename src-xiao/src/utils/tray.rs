pub fn init_tray(app: &xiao::AppHandle) {
    let tray = app.tray();
    tray.set_menu(&[xiao::MenuItem::new("toggle", "Hide")]);

    tray.on_menu_click(|app, id| {
        if id != "toggle" {
            return;
        }
        let window = app.window();
        if window.is_visible() {
            window.hide();
            app.tray().set_item_text("toggle", "Show");
        } else {
            window.show();
            window.focus();
            app.tray().set_item_text("toggle", "Hide");
        }
    });

    tray.on_activated(|app, activation| {
        if activation == xiao::TrayActivation::Trigger {
            let window = app.window();
            window.show();
            window.focus();
            app.tray().set_item_text("toggle", "Hide");
        }
    });
    log::info!("Loaded application system tray!");
}
