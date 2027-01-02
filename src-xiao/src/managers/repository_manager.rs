use crate::managers::database_manager::DbInstances;
use crate::managers::network_manager::LauncherState;
use git2::Binding;
use sqlx::Row;

#[derive(Debug, Clone)]
pub struct Repository {
    pub id: String,
    pub url: String,
    pub branch: String,
    pub path: std::path::PathBuf,
}

#[derive(Debug, Default, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct RepositoryIndex {
    pub version: i64,
    pub name: String,
    pub description: String,
    pub authors: Vec<String>,
    pub manifests: Vec<String>,
    pub entries: serde_json::Value,
}

impl Repository {
    pub fn new(manifests_dir: &std::path::Path, url: &str, branch: &str) -> Result<Self, git2::Error> {
        let mut segments = url.trim_end_matches('/').trim_end_matches(".git").rsplit('/');
        let (Some(name), Some(owner)) = (segments.next(), segments.next()) else { return Err(git2::Error::from_str(&format!("invalid repository url: {url}"))) };
        Ok(Self { id: format!("{owner}/{name}"), url: crate::utils::https_url(url), branch: branch.to_owned(), path: manifests_dir.join(owner).join(name) })
    }

    pub fn discover(manifests_dir: &std::path::Path) -> Vec<Self> {
        std::fs::read_dir(manifests_dir)
            .into_iter()
            .flatten()
            .flatten()
            .flat_map(|owner| std::fs::read_dir(owner.path()).into_iter().flatten().flatten().map(move |repo| (owner.file_name(), repo)))
            .filter_map(|(owner, entry)| {
                let repo = git2::Repository::open(entry.path()).ok()?;
                let url = crate::utils::https_url(&repo.config().ok()?.get_string("remote.origin.url").ok()?);
                let branch = repo.head().ok()?.shorthand().ok()?.to_owned();
                Some(Self { id: format!("{}/{}", owner.to_string_lossy(), entry.file_name().to_string_lossy()), url, branch, path: entry.path() })
            })
            .collect()
    }

    pub fn sync(&self) -> Result<bool, git2::Error> {
        static SYNC_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = SYNC_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let local_branch = format!("refs/heads/{}", self.branch);
        let remote_branch = format!("refs/remotes/origin/{}", self.branch);

        for attempt in 0..2 {
            let repo = match git2::Repository::open(&self.path) {
                Ok(repo) => repo,
                Err(_) => {
                    let _ = fischl::utils::files::FileManager::new(self.path.parent().unwrap_or(&self.path), &[format!("{}/", self.path.file_name().unwrap_or_default().to_string_lossy())], false, true, false).map(|files| crate::utils::run_async_command(files.remove(&format!("{}/", self.path.file_name().unwrap_or_default().to_string_lossy()))));
                    git2::Repository::init(&self.path)?
                }
            };
            if repo.find_remote("origin").is_ok() {
                repo.remote_set_url("origin", &self.url)?
            } else {
                repo.remote("origin", &self.url).map(|_| ())?
            }

            let mut helper_tried = false;
            let mut callbacks = git2::RemoteCallbacks::new();
            callbacks.credentials(|url, username, allowed| {
                if allowed.contains(git2::CredentialType::USER_PASS_PLAINTEXT) && !helper_tried {
                    helper_tried = true;
                    return git2::Cred::credential_helper(&git2::Config::open_default()?, url, username);
                }
                Err(git2::Error::from_str("No credentials left to try!"))
            });

            let mut fetch_options = git2::FetchOptions::new();
            fetch_options.remote_callbacks(callbacks).download_tags(git2::AutotagOption::None).prune(git2::FetchPrune::On);
            let fetched = https_remote(&repo, &self.url)?.fetch(&[format!("+{local_branch}:{remote_branch}")], Some(&mut fetch_options), None);
            if let Err(e) = fetched {
                if repo.head().is_err() {
                    drop(repo);
                    let _ = fischl::utils::files::FileManager::new(self.path.parent().unwrap_or(&self.path), &[format!("{}/", self.path.file_name().unwrap_or_default().to_string_lossy())], false, true, false).map(|files| crate::utils::run_async_command(files.remove(&format!("{}/", self.path.file_name().unwrap_or_default().to_string_lossy()))));
                }
                return Err(e);
            }

            let commit = match repo.refname_to_id(&remote_branch) {
                Ok(oid) => repo.find_commit(oid)?,
                Err(e) => {
                    if repo.head().is_err() {
                        drop(repo);
                        let _ = fischl::utils::files::FileManager::new(self.path.parent().unwrap_or(&self.path), &[format!("{}/", self.path.file_name().unwrap_or_default().to_string_lossy())], false, true, false).map(|files| crate::utils::run_async_command(files.remove(&format!("{}/", self.path.file_name().unwrap_or_default().to_string_lossy()))));
                    }
                    return Err(e);
                }
            };

            let previous = repo.refname_to_id(&local_branch).ok();
            let index = commit.tree().and_then(|tree| tree.get_path(std::path::Path::new("repository.json"))).and_then(|entry| entry.to_object(&repo)).and_then(|object| object.peel_to_blob()).map_err(|e| e.to_string()).and_then(|blob| serde_json::from_slice::<RepositoryIndex>(blob.content()).map_err(|e| e.to_string())).and_then(|index| if index.version == super::REPOSITORY_VERSION { Ok(()) } else { Err(format!("repository.json version {} is not supported, only version {} manifests are accepted!", index.version, super::REPOSITORY_VERSION)) });
            if let (Err(e), Some(previous)) = (index, previous.filter(|previous| *previous != commit.id())) {
                return Err(git2::Error::from_str(&format!("{} ({}) {} is not a valid repository, keeping {previous}: {e}", self.id, self.branch, commit.id())));
            }

            let synced = repo.cleanup_state().and_then(|_| repo.reference(&local_branch, commit.id(), true, "")).and_then(|_| repo.set_head(&local_branch)).and_then(|_| repo.reset(commit.as_object(), git2::ResetType::Hard, None)).and_then(|_| repo.checkout_head(Some(git2::build::CheckoutBuilder::new().force().remove_untracked(true).remove_ignored(true))));
            match synced {
                Ok(()) => {
                    return match self.index() {
                        Ok(_) => {
                            let changed = previous != Some(commit.id());
                            if changed {
                                log::info!("Synced {} ({}) to {}", self.id, self.branch, commit.id());
                            }
                            Ok(changed)
                        }
                        Err(e) => {
                            drop(commit);
                            drop(repo);
                            let _ = fischl::utils::files::FileManager::new(self.path.parent().unwrap_or(&self.path), &[format!("{}/", self.path.file_name().unwrap_or_default().to_string_lossy())], false, true, false).map(|files| crate::utils::run_async_command(files.remove(&format!("{}/", self.path.file_name().unwrap_or_default().to_string_lossy()))));
                            Err(git2::Error::from_str(&format!("{} ({}) is not a valid repository, it has been removed: {e}", self.id, self.branch)))
                        }
                    };
                }
                Err(e) if attempt == 0 => {
                    log::warn!("Local copy of {} is broken, recloning: {e}", self.id);
                    drop(commit);
                    drop(repo);
                    let _ = fischl::utils::files::FileManager::new(self.path.parent().unwrap_or(&self.path), &[format!("{}/", self.path.file_name().unwrap_or_default().to_string_lossy())], false, true, false).map(|files| crate::utils::run_async_command(files.remove(&format!("{}/", self.path.file_name().unwrap_or_default().to_string_lossy()))));
                }
                Err(e) => return Err(e),
            }
        }
        unreachable!()
    }

    pub fn list(manifests_dir: &std::path::Path) -> Vec<Self> {
        let mut repositories: Vec<Self> = std::fs::read_dir(manifests_dir).into_iter().flatten().flatten().flat_map(|owner| std::fs::read_dir(owner.path()).into_iter().flatten().flatten().map(move |repo| (owner.file_name(), repo))).filter(|(_, entry)| entry.path().join("repository.json").is_file()).map(|(owner, entry)| Self { id: format!("{}/{}", owner.to_string_lossy(), entry.file_name().to_string_lossy()), url: String::new(), branch: String::new(), path: entry.path() }).collect();
        repositories.sort_by(|a, b| a.id.cmp(&b.id));
        repositories
    }

    pub fn index(&self) -> std::io::Result<RepositoryIndex> {
        let index: RepositoryIndex = serde_json::from_reader(std::io::BufReader::new(std::fs::File::open(self.path.join("repository.json"))?))?;
        if index.version != super::REPOSITORY_VERSION {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("repository.json version {} is not supported, only version {} manifests are accepted!", index.version, super::REPOSITORY_VERSION)));
        }
        Ok(index)
    }

    /// The index region for a manifest id, holding its display name and servers
    pub fn region(&self, id: &str) -> Option<serde_json::Value> { self.index().ok()?.entries.as_array()?.iter().flat_map(|entry| entry["regions"].as_array().into_iter().flatten()).find(|region| region["id"] == id).cloned() }

    pub fn manifest(&self, id: &str) -> std::io::Result<crate::proto::TwintailManifest> {
        if id.is_empty() || id.contains(['/', '\\']) || id.contains("..") {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("Invalid manifest id: {id}")));
        }
        let bytes = crate::utils::run_async_command(fischl::utils::read_zstd(self.path.join(format!("{id}.ttm")), super::MAX_MANIFEST_SIZE)).map_err(std::io::Error::other)?;
        prost::Message::decode(bytes.as_slice()).map_err(std::io::Error::other)
    }
}

pub fn auto_sync(app: xiao::AppHandle, manifests_dir: std::path::PathBuf) {
    let launcher = app.state::<LauncherState>();
    let sync = std::thread::spawn(move || {
        // (repository id, failures in a row, rounds left to skip)
        let db = app.state::<DbInstances>();
        let mut backoff: Vec<(String, u32, u32)> = Vec::new();
        std::thread::park();
        loop {
            if launcher.offline.load(std::sync::atomic::Ordering::Relaxed) {
                backoff.clear();
                std::thread::park();
                continue;
            }
            let mut repositories: Vec<_> = super::DEFAULT_REPOSITORIES.iter().filter_map(|(url, branch)| Repository::new(&manifests_dir, url, branch).inspect_err(|e| log::error!("Invalid default repository {url}: {e}")).ok()).collect();
            let strangers = db.select("application_settings", &[("id", 1.into())]).first().is_some_and(|row| row.get::<i64, _>("stranger_repo_update_check") != 0);
            if strangers {
                for repository in Repository::discover(&manifests_dir) {
                    if !repositories.iter().any(|known| known.id == repository.id) {
                        repositories.push(repository);
                    }
                }
            }

            let mut changed = false;
            for repository in &repositories {
                let state = match backoff.iter().position(|(id, ..)| *id == repository.id) {
                    Some(index) => &mut backoff[index],
                    None => {
                        backoff.push((repository.id.clone(), 0, 0));
                        backoff.last_mut().unwrap()
                    }
                };
                if state.1 > 3 {
                    continue;
                }
                if state.2 > 0 {
                    state.2 -= 1;
                    continue;
                }
                match repository.sync() {
                    Ok(moved) => {
                        changed |= moved;
                        state.1 = 0;
                    }
                    Err(e) => {
                        state.1 += 1;
                        if state.1 > 3 {
                            log::error!("Failed to sync {} ({}), auto sync is off until the launcher restarts: {e}", repository.id, repository.branch);
                            continue;
                        }
                        state.2 = 2u32.pow(state.1).min(6) - 1;
                        log::error!("Failed to sync {} ({}), retrying in {} minutes: {e}", repository.id, repository.branch, (state.2 + 1) as u64 * super::REPOSITORY_SYNC_INTERVAL.as_secs() / 60);
                    }
                }
            }
            if changed {
                app.emit("launcher://repository-sync", serde_json::json!({}));
            }
            std::thread::park_timeout(super::REPOSITORY_SYNC_INTERVAL);
        }
    });
    let _ = launcher.repository_sync.set(sync.thread().clone());
}

fn https_remote<'repo>(repo: &'repo git2::Repository, url: &str) -> Result<git2::Remote<'repo>, git2::Error> {
    #[repr(C)]
    struct RemoteCreateOptions {
        version: std::ffi::c_uint,
        repository: *mut std::ffi::c_void,
        name: *const std::ffi::c_char,
        fetchspec: *const std::ffi::c_char,
        flags: std::ffi::c_uint,
    }
    unsafe extern "C" {
        fn git_remote_create_with_opts(out: *mut *mut std::ffi::c_void, url: *const std::ffi::c_char, opts: *const RemoteCreateOptions) -> std::ffi::c_int;
    }

    let url = std::ffi::CString::new(url).map_err(|_| git2::Error::from_str("Invalid repository url!"))?;
    // GIT_REMOTE_CREATE_SKIP_INSTEADOF | GIT_REMOTE_CREATE_SKIP_DEFAULT_FETCHSPEC
    let options = RemoteCreateOptions { version: 1, repository: repo.raw().cast(), name: std::ptr::null(), fetchspec: std::ptr::null(), flags: 1 | 2 };
    let mut remote = std::ptr::null_mut();
    let code = unsafe { git_remote_create_with_opts(&mut remote, url.as_ptr(), &options) };
    if code < 0 {
        return Err(git2::Error::last_error(code));
    }
    Ok(unsafe { git2::Remote::from_raw(remote.cast()) })
}
