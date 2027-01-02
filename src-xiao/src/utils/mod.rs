use crate::managers::database_manager::DbInstances;
use sqlx::Row;

pub mod tray;

const DONATION_REMINDERS: i64 = 3;
const DONATION_SPACING_SECS: i64 = 7 * 24 * 60 * 60;

const ADDON_RUNNERS: [&str; 2] = ["proton_twintail", "proton_anime"];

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
        show_dialog(app, "donation", "info", "Support Twintail Launcher", "Twintail Launcher is free and built by volunteers in their spare time. If it's useful to you, a donation helps keep it going.\nYou can turn these reminders off in Application Settings.", &[("Don't remind me", "secondary", "never"), ("Not now", "secondary", ""), ("Donate", "primary", "donate")]);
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

fn audio_lang_code(name: &str) -> Option<&'static str> {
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

fn scenario_id(record: &str) -> Option<&'static str> {
    match serde_json::from_str::<serde_json::Value>(record).ok()?["packageType"].as_str()? {
        "FULL" => Some("CATEGORY_SCENARIO_FULL"),
        "BASE" => Some("CATEGORY_SCENARIO_BASE"),
        _ => None,
    }
}

fn scenario_record(id: &str) -> Option<&'static str> {
    match id {
        "CATEGORY_SCENARIO_FULL" => Some(r#"{"packageType":"FULL"}"#),
        "CATEGORY_SCENARIO_BASE" => Some(r#"{"packageType":"BASE"}"#),
        _ => None,
    }
}

pub fn installed_audio_langs(manifest: &crate::proto::GameManifest, install_path: &std::path::Path) -> Vec<&'static str> {
    let mut langs = Vec::new();
    let Some(paths) = manifest.paths.as_ref().filter(|paths| manifest.feature_flags.and_then(|flags| flags.audio_package_picker).unwrap_or(false) && !paths.audio_lang_record_path.is_empty()) else { return langs };
    for code in std::fs::read_to_string(install_path.join(&paths.audio_lang_record_path)).unwrap_or_default().lines().filter_map(audio_lang_code) {
        if !langs.contains(&code) {
            langs.push(code);
        }
    }
    langs
}

pub fn installed_scenarios(manifest: &crate::proto::GameManifest, install_path: &std::path::Path) -> Vec<String> {
    if !manifest.feature_flags.and_then(|flags| flags.scenario_config).unwrap_or(false) {
        return Vec::new();
    }
    match manifest.paths.as_ref().map(|paths| paths.scenario_record_path.as_str()).filter(|path| !path.is_empty()) {
        Some(path) => match std::fs::read_to_string(install_path.join(path)).ok().as_deref().and_then(scenario_id) {
            Some(id) => vec![id.to_owned()],
            None => manifest.scenario_config.iter().filter(|scenario| scenario.default).map(|scenario| scenario.id.clone()).collect(),
        },
        None => manifest.scenario_config.iter().filter(|scenario| !scenario.marker_path.is_empty() && install_path.join(&scenario.marker_path).is_dir()).map(|scenario| scenario.id.clone()).collect(),
    }
}

pub fn write_audio_langs(manifest: &crate::proto::GameManifest, install_path: &std::path::Path, codes: &[&str]) -> Result<(), String> {
    let Some(paths) = manifest.paths.as_ref().filter(|paths| manifest.feature_flags.and_then(|flags| flags.audio_package_picker).unwrap_or(false) && !paths.audio_lang_record_path.is_empty()) else { return Ok(()) };
    let mut lines: Vec<String> = std::fs::read_to_string(install_path.join(&paths.audio_lang_record_path)).unwrap_or_default().lines().map(|line| line.trim().to_owned()).filter(|line| !line.is_empty()).collect();
    for name in codes.iter().filter_map(|code| audio_lang_name(code, false)) {
        if !lines.iter().any(|line| audio_lang_code(line) == audio_lang_code(name)) {
            lines.push(name.to_owned());
        }
    }
    let files = fischl::utils::files::FileManager::new(install_path, &[&paths.audio_lang_record_path], false, true, false).map_err(|e| e.to_string())?;
    run_async_command(files.write(&paths.audio_lang_record_path, lines.iter().map(|line| format!("{line}\r\n")).collect::<String>())).map(|_| ()).map_err(|e| e.to_string())
}

pub fn write_scenario(manifest: &crate::proto::GameManifest, install_path: &std::path::Path, id: &str) -> Result<(), String> {
    let Some(paths) = manifest.paths.as_ref().filter(|paths| manifest.feature_flags.and_then(|flags| flags.scenario_config).unwrap_or(false) && !paths.scenario_record_path.is_empty()) else { return Ok(()) };
    let record = scenario_record(id).ok_or_else(|| format!("unknown scenario {id}"))?;
    let files = fischl::utils::files::FileManager::new(install_path, &[&paths.scenario_record_path], false, true, false).map_err(|e| e.to_string())?;
    run_async_command(files.write(&paths.scenario_record_path, record)).map(|_| ()).map_err(|e| e.to_string())
}

pub fn installed_server(manifest: &crate::proto::GameManifest, install_path: &std::path::Path) -> Option<String> {
    let variants = &manifest.paths.as_ref()?.variants;
    let executable = variants.first()?.paths.as_ref()?.main_executable.as_str();
    let server = std::fs::read_to_string(install_path.join(executable).with_file_name("pkg_area_name")).ok()?.trim().to_owned();
    variants.iter().any(|variant| variant.key == server).then_some(server)
}

pub fn find_runners(app: &xiao::AppHandle, repositories: &[crate::managers::repository_manager::Repository], runners_path: &str, wanted: impl Fn(&str) -> bool, installed_only: bool) -> (Vec<serde_json::Value>, Vec<std::path::PathBuf>) {
    let mut dirs = vec![std::path::PathBuf::from(runners_path)];
    for steam in [".steam/root/compatibilitytools.d", ".local/share/Steam/compatibilitytools.d"] {
        if let Some(dir) = app.path().home_dir().and_then(|home| home.join(steam).canonicalize().ok())
            && !dirs.contains(&dir)
        {
            dirs.push(dir);
        }
    }

    // Runtimes are not runners
    let mut folders: Vec<std::path::PathBuf> = if cfg!(target_os = "linux") { dirs.iter().flat_map(|dir| std::fs::read_dir(dir).into_iter().flatten().flatten()).filter(|entry| entry.file_name().to_str().is_some_and(|name| name != "steamrt" && !name.starts_with("SteamLinuxRuntime"))).map(|entry| entry.path()).filter(|path| path.is_dir()).collect() } else { Vec::new() };

    let mut runners = Vec::new();
    for repository in repositories {
        if installed_only && folders.is_empty() {
            break;
        }
        let index = match repository.index() {
            Ok(index) => index,
            Err(e) => {
                log::warn!("Skipping repository {}: {e}", repository.id);
                continue;
            }
        };
        for id in index.entries.as_array().into_iter().flatten().filter(|entry| !entry["regions"].is_array()).filter_map(|entry| entry["id"].as_str()).filter(|id| wanted(id)) {
            let runner = match repository.manifest(id) {
                Ok(manifest) => match manifest.manifest {
                    Some(crate::proto::twintail_manifest::Manifest::RunnerManifest(runner)) => runner,
                    _ => continue,
                },
                Err(e) => {
                    log::warn!("Skipping {id} from {}: {e}", repository.id);
                    continue;
                }
            };

            if cfg!(target_arch = "aarch64") && !runner.aarch64_supported {
                continue;
            }

            let paths = runner.paths.unwrap_or_default();
            let required = [paths.main_binary, paths.tool_manifest_file, paths.compatibility_tool_file, paths.version_file, paths.tracked_files_file];
            let (mut installed, mut downloadable) = (Vec::new(), Vec::new());
            for entry in runner.version_list {
                let Some(source) = (if cfg!(target_arch = "aarch64") { entry.aarch64 } else { entry.x86_64 }) else { continue };
                let archive = source.archive_url.rsplit('/').next().unwrap_or_default();
                let archive = [".tar.gz", ".tar.xz", ".tar.zst", ".zip"].iter().find_map(|extension| archive.strip_suffix(extension)).unwrap_or(archive);
                let claimed: Vec<std::path::PathBuf> = folders.extract_if(.., |folder| folder.file_name().is_some_and(|name| *name == *entry.name || *name == *archive)).collect();
                if let Some(path) = claimed.iter().find(|folder| required.iter().filter(|path| !path.is_empty()).all(|path| folder.join(path).exists())) {
                    installed.push(serde_json::json!({ "name": entry.name, "path": path, "binary": (!required[0].is_empty()).then(|| path.join(&required[0])) }));
                } else if !installed_only {
                    downloadable.push(serde_json::json!({ "name": entry.name, "size": source.archive_size.parse::<u64>().ok().map(fischl::utils::prettify_bytes) }));
                }
            }
            runners.push(serde_json::json!({ "id": runner.id, "display_name": runner.display_name, "custom": false, "maintainer_info": runner.maintainer_info, "feature_flags": runner.feature_flags, "installed": installed, "downloadable": downloadable }));
        }
    }
    (runners, folders)
}

pub fn find_game<'a>(repositories: &'a [crate::managers::repository_manager::Repository], id: &str) -> Option<(&'a crate::managers::repository_manager::Repository, crate::proto::GameManifest)> {
    repositories.iter().find_map(|repository| match repository.manifest(id).ok()?.manifest {
        Some(crate::proto::twintail_manifest::Manifest::GameManifest(game)) => Some((repository, game)),
        _ => None,
    })
}

pub fn game_server<'a>(game: &'a crate::proto::GameManifest, server: &str) -> (&'a str, crate::proto::GamePathsInfo) {
    let variants = game.paths.as_ref().map_or(&[][..], |paths| paths.variants.as_slice());
    let variant = variants.iter().find(|variant| variant.key == server).or(variants.first());
    let paths = variant.and_then(|variant| variant.paths.clone()).or_else(|| game.paths.clone()).unwrap_or_default();
    (variant.map_or("", |variant| variant.key.as_str()), paths)
}

pub fn game_runners(app: &xiao::AppHandle, repositories: &[crate::managers::repository_manager::Repository], game: &crate::proto::GameManifest, runners_path: &str, keep: &str) -> Vec<serde_json::Value> {
    use crate::proto::{Architecture, OperatingSystem};
    let flags = game.feature_flags.unwrap_or_default();
    let arch = if cfg!(target_arch = "aarch64") { Architecture::ArchAarch64 } else { Architecture::ArchX8664 };
    let mut recommends: Vec<(&str, Vec<String>)> = Vec::new();
    for info in game.runner_recommend_info.iter().filter(|_| flags.runner_recommendations()) {
        if !matches!(info.target_os(), OperatingSystem::OsUnknown | OperatingSystem::OsLinux) || ![Architecture::ArchUnknown, arch].contains(&info.target_arch()) {
            continue;
        }
        let mut versions = info.recommended_versions.clone();
        // Minimum recommends allow every version from the newest down to the oldest recommended one
        if flags.runner_recommends_minimum()
            && let Some(Some(crate::proto::twintail_manifest::Manifest::RunnerManifest(runner))) = repositories.iter().find_map(|repository| repository.manifest(&info.runner_id).ok()).map(|manifest| manifest.manifest)
        {
            let names: Vec<String> = runner.version_list.into_iter().map(|entry| entry.name).collect();
            if let Some(oldest) = names.iter().rposition(|name| info.recommended_versions.contains(name)) {
                versions = names[..=oldest].to_vec();
            }
        }
        recommends.push((info.runner_id.as_str(), versions));
    }
    let required = flags.runner_recommends_required() && !recommends.is_empty();
    let recommended = |id: &str, name: &str| recommends.iter().any(|(runner, versions)| *runner == id && (versions.is_empty() || versions.iter().any(|version| version == name)));
    let keep_id = keep.split('|').next().unwrap_or_default();

    let (found, _) = find_runners(app, repositories, runners_path, |id| !required || id == keep_id || recommends.iter().any(|(runner, _)| *runner == id), true);
    let mut options = Vec::new();
    for runner in &found {
        let id = runner["id"].as_str().unwrap_or_default();
        for version in runner["installed"].as_array().into_iter().flatten() {
            let name = version["name"].as_str().unwrap_or_default();
            let value = format!("{id}|{name}");
            if !required || recommended(id, name) || value == keep {
                options.push(serde_json::json!({ "value": value, "label": name, "recommended": recommended(id, name), "display_name": runner["display_name"], "feature_flags": runner["feature_flags"], "addons": ADDON_RUNNERS.contains(&id), "path": version["path"] }));
            }
        }
    }
    options
}

pub fn show_dialog(app: &xiao::AppHandle, kind: &str, dialog_type: &str, title: &str, message: &str, buttons: &[(&str, &str, &str)]) {
    let buttons: Vec<serde_json::Value> = buttons.iter().map(|(label, variant, choice)| serde_json::json!({ "label": label, "variant": variant, "choice": choice })).collect();
    app.emit("launcher://prompt", serde_json::json!({ "kind": kind, "type": dialog_type, "title": title, "message": message, "buttons": buttons }));
}
