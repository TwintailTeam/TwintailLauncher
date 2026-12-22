pub mod tray;

static RUNTIME: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();

pub fn run_async_command<F: Future>(cmd: F) -> F::Output { if tokio::runtime::Handle::try_current().is_ok() { tokio::task::block_in_place(|| tokio::runtime::Handle::current().block_on(cmd)) } else { RUNTIME.get_or_init(|| tokio::runtime::Runtime::new().expect("cannot start the tokio runtime")).block_on(cmd) } }

pub fn is_flatpak() -> bool { std::env::var("FLATPAK_ID").is_ok() }

pub fn app_theme_to_color(app_theme: i64) -> &'static str {
    match app_theme {
        0 => "accent",
        1 => "info",
        2 => "success",
        3 => "warning",
        4 => "caution",
        5 => "danger",
        6 => "soft",
        7 => "deep",
        8 => "discord",
        9 => "pink",
        10 => "emerald",
        _ => "accent",
    }
}
