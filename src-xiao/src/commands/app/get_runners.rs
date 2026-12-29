use crate::commands::app::GetRunners;
use crate::managers::database_manager::DbInstances;
use crate::managers::repository_manager::Repository;
use crate::proto::twintail_manifest::Manifest;
use serde_json::{Value, json};
use sqlx::Row;
use xiao::{AppHandle, XiaoCommand};

impl XiaoCommand for GetRunners {
    type Args = Value;
    type Output = Value;

    fn name() -> &'static str { "get_runners" }

    fn execute(app: &AppHandle, _args: Self::Args) -> Result<Self::Output, String> {
        let db = app.state::<DbInstances>();
        let settings = db.select("application_settings", &[("id", 1.into())]);
        let runners_dir = std::path::PathBuf::from(settings.first().map(|row| row.get::<String, _>("default_compat_runner_path")).ok_or("No application settings!")?);
        let mut dirs = vec![runners_dir];
        for steam in [".steam/root/compatibilitytools.d", ".local/share/Steam/compatibilitytools.d"] {
            if let Some(dir) = app.path().home_dir().and_then(|home| home.join(steam).canonicalize().ok())
                && !dirs.contains(&dir)
            {
                dirs.push(dir);
            }
        }

        // Runtimes are not runners
        let mut folders: Vec<std::path::PathBuf> = dirs.iter().flat_map(|dir| std::fs::read_dir(dir).into_iter().flatten().flatten()).filter(|entry| entry.file_name().to_str().is_some_and(|name| name != "steamrt" && !name.starts_with("SteamLinuxRuntime"))).map(|entry| entry.path()).filter(|path| path.is_dir()).collect();

        let mut repositories = Repository::discover(&app.path().app_data_dir().ok_or("No app data directory!")?.join("manifests"));
        repositories.sort_by(|a, b| a.id.cmp(&b.id));

        let mut runners = Vec::new();
        for repository in &repositories {
            let index = match repository.index() {
                Ok(index) => index,
                Err(e) => {
                    log::warn!("Skipping repository {}: {e}", repository.id);
                    continue;
                }
            };
            for id in index.entries.as_array().into_iter().flatten().filter(|entry| !entry["regions"].is_array()).filter_map(|entry| entry["id"].as_str()) {
                let runner = match repository.manifest(id) {
                    Ok(manifest) => match manifest.manifest {
                        Some(Manifest::RunnerManifest(runner)) => runner,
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
                        installed.push(json!({ "name": entry.name, "path": path, "binary": (!required[0].is_empty()).then(|| path.join(&required[0])) }));
                    } else {
                        downloadable.push(json!({ "name": entry.name, "size": source.archive_size.parse::<u64>().ok().map(fischl::utils::prettify_bytes) }));
                    }
                }
                runners.push(json!({ "id": runner.id, "display_name": runner.display_name, "custom": false, "maintainer_info": runner.maintainer_info, "installed": installed, "downloadable": downloadable }));
            }
        }

        // Unknown runner detection
        let mut unknown: Vec<Value> = folders
            .into_iter()
            .filter_map(|folder| {
                let tool = crate::utils::run_async_command(fischl::utils::vdf_parser::VdfParser::new(folder.join("compatibilitytool.vdf"), false, false).read()).ok()?.compat_tools().into_iter().next()?;
                let binary = crate::utils::run_async_command(fischl::utils::vdf_parser::VdfParser::new(folder.join("toolmanifest.vdf"), false, false).read()).ok().and_then(|vdf| vdf.tool_manifest()).and_then(|manifest| manifest.commandline.split_whitespace().next().map(|binary| folder.join(binary.trim_start_matches('/'))));
                Some(json!({ "name": tool.display_name, "path": folder, "binary": binary }))
            })
            .collect();
        if !unknown.is_empty() {
            unknown.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
            runners.push(json!({ "id": "unknown", "display_name": "Unknown", "custom": true, "type": "Unknown", "maintainer_info": { "name": "Various Contributors", "source_url": "", "website_url": "", "community_url": "" }, "installed": unknown, "downloadable": [] }));
        }
        Ok(runners.into())
    }
}
