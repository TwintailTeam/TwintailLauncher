use crate::managers::database_manager::DbInstances;
use sqlx::Row;

pub mod tray;

const DONATION_REMINDERS: i64 = 3;
const DONATION_SPACING_SECS: i64 = 7 * 24 * 60 * 60;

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
        11 => "normal",
        _ => "accent",
    }
}

// TODO: needs to be wired up in game session end or something like that...
/// Up to 3 reminders 7 days apart, then once a year in December.
pub fn check_donation_reminder(app: &xiao::AppHandle) {
    let db = app.state::<DbInstances>();
    let rows = db.select("application_settings", &[("id", 1.into())]);
    let Some(row) = rows.first() else { return };
    let (annoy, last_shown, shown_count): (i64, i64, i64) = (row.get("donation_annoy"), row.get("donation_last_shown"), row.get("donation_shown_count"));
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |duration| duration.as_secs() as i64);

    if annoy == 0 {
        return;
    }

    if last_shown == 0 {
        db.update("application_settings", &[("donation_last_shown", now.into())], &[("id", 1.into())]);
        return;
    }

    let due = now - last_shown >= DONATION_SPACING_SECS && (shown_count < DONATION_REMINDERS || december_start(now).is_some_and(|start| last_shown < start));
    if due && db.update("application_settings", &[("donation_last_shown", now.into()), ("donation_shown_count", (shown_count + 1).into())], &[("id", 1.into())]) {
        app.emit("launcher://prompt", serde_json::json!({ "kind": "donation" }));
    }
}

pub fn december_start(now: i64) -> Option<i64> {
    let days = now.div_euclid(86400);
    let doe = (days + 719468).rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    (275..306).contains(&doy).then(|| (days - (doy - 275)) * 86400)
}

pub fn https_url(url: &str) -> String {
    if let Some(rest) = url.strip_prefix("ssh://") {
        let rest = rest.split_once('@').map_or(rest, |(_, rest)| rest);
        let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
        return format!("https://{}/{path}", host.split(':').next().unwrap_or(host));
    }
    match url.split_once(':') {
        Some((host, path)) if !url.contains("://") => format!("https://{}/{}", host.rsplit('@').next().unwrap_or(host), path.trim_start_matches('/')),
        _ => url.to_owned(),
    }
}

pub fn audio_lang_code(name: &str) -> Option<&'static str> {
    match name.trim() {
        "Chinese" | "Chinese(PRC)" | "Cn" => Some("zh-cn"),
        "English(US)" | "English" | "En" => Some("en-us"),
        "Japanese" | "Jp" => Some("ja-jp"),
        "Korean" | "Kr" => Some("ko-kr"),
        _ => None,
    }
}

pub fn audio_lang_name(code: &str, short: bool) -> Option<&'static str> {
    match (code, short) {
        ("zh-cn", false) => Some("Chinese"),
        ("en-us", false) => Some("English(US)"),
        ("ja-jp", false) => Some("Japanese"),
        ("ko-kr", false) => Some("Korean"),
        ("zh-cn", true) => Some("Cn"),
        ("en-us", true) => Some("En"),
        ("ja-jp", true) => Some("Jp"),
        ("ko-kr", true) => Some("Kr"),
        _ => None,
    }
}

pub fn scenario_id(record: &str) -> Option<&'static str> {
    match serde_json::from_str::<serde_json::Value>(record).ok()?["packageType"].as_str()? {
        "FULL" => Some("CATEGORY_SCENARIO_FULL"),
        "BASE" => Some("CATEGORY_SCENARIO_BASE"),
        _ => None,
    }
}

pub fn scenario_record(id: &str) -> Option<&'static str> {
    match id {
        "CATEGORY_SCENARIO_FULL" => Some(r#"{"packageType":"FULL"}"#),
        "CATEGORY_SCENARIO_BASE" => Some(r#"{"packageType":"BASE"}"#),
        _ => None,
    }
}
