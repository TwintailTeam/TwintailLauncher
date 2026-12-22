use std::io::Read;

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
        Ok(Self { id: format!("{owner}/{name}"), url: url.to_owned(), branch: branch.to_owned(), path: manifests_dir.join(owner).join(name) })
    }

    pub fn discover(manifests_dir: &std::path::Path) -> Vec<Self> {
        std::fs::read_dir(manifests_dir)
            .into_iter()
            .flatten()
            .flatten()
            .flat_map(|owner| std::fs::read_dir(owner.path()).into_iter().flatten().flatten().map(move |repo| (owner.file_name(), repo)))
            .filter_map(|(owner, entry)| {
                let repo = git2::Repository::open(entry.path()).ok()?;
                let url = repo.config().ok()?.get_string("remote.origin.url").ok()?;
                let branch = repo.head().ok()?.shorthand().ok()?.to_owned();
                Some(Self { id: format!("{}/{}", owner.to_string_lossy(), entry.file_name().to_string_lossy()), url, branch, path: entry.path() })
            })
            .collect()
    }

    pub fn sync(&self) -> Result<(), git2::Error> {
        static SYNC_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = SYNC_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let local_branch = format!("refs/heads/{}", self.branch);
        let remote_branch = format!("refs/remotes/origin/{}", self.branch);

        for attempt in 0..2 {
            let repo = match git2::Repository::open(&self.path) {
                Ok(repo) => repo,
                Err(_) => {
                    let _ = std::fs::remove_dir_all(&self.path);
                    git2::Repository::init(&self.path)?
                }
            };
            if repo.find_remote("origin").is_ok() {
                repo.remote_set_url("origin", &self.url)?
            } else {
                repo.remote("origin", &self.url).map(|_| ())?
            }

            let mut ssh_attempts = 0;
            let mut helper_tried = false;
            let mut callbacks = git2::RemoteCallbacks::new();
            callbacks.credentials(|url, username, allowed| {
                let user = username.unwrap_or("git");
                if allowed.contains(git2::CredentialType::USERNAME) {
                    return git2::Cred::username(user);
                }
                if allowed.contains(git2::CredentialType::SSH_KEY) {
                    ssh_attempts += 1;
                    if ssh_attempts == 1 {
                        return git2::Cred::ssh_key_from_agent(user);
                    }
                    let mut keys = std::env::home_dir().into_iter().flat_map(|home| ["id_ed25519", "id_ecdsa", "id_rsa"].map(|key| home.join(".ssh").join(key))).filter(|key| key.exists());
                    return match keys.nth(ssh_attempts - 2) {
                        Some(key) => git2::Cred::ssh_key(user, None, &key, None),
                        None => Err(git2::Error::from_str("No ssh credentials left to try")),
                    };
                }
                if allowed.contains(git2::CredentialType::USER_PASS_PLAINTEXT) && !helper_tried {
                    helper_tried = true;
                    return git2::Cred::credential_helper(&git2::Config::open_default()?, url, username);
                }
                Err(git2::Error::from_str("No credentials left to try!"))
            });

            let mut fetch_options = git2::FetchOptions::new();
            fetch_options.remote_callbacks(callbacks).download_tags(git2::AutotagOption::None).prune(git2::FetchPrune::On);
            if let Err(e) = repo.find_remote("origin")?.fetch(&[format!("+{local_branch}:{remote_branch}")], Some(&mut fetch_options), None) {
                log::warn!("Failed to fetch {} ({}), keeping the local copy: {e}", self.id, self.branch);
            }

            let commit = match repo.refname_to_id(&remote_branch) {
                Ok(oid) => repo.find_commit(oid)?,
                Err(e) => {
                    if repo.head().is_err() {
                        drop(repo);
                        let _ = std::fs::remove_dir_all(&self.path);
                    }
                    return Err(e);
                }
            };
            let synced = repo.cleanup_state().and_then(|_| repo.reference(&local_branch, commit.id(), true, "")).and_then(|_| repo.set_head(&local_branch)).and_then(|_| repo.reset(commit.as_object(), git2::ResetType::Hard, None)).and_then(|_| repo.checkout_head(Some(git2::build::CheckoutBuilder::new().force().remove_untracked(true).remove_ignored(true))));

            match synced {
                Ok(()) => {
                    return match self.index() {
                        Ok(_) => {
                            log::info!("Synced {} ({}) to {}", self.id, self.branch, commit.id());
                            Ok(())
                        }
                        Err(e) => {
                            drop(commit);
                            drop(repo);
                            let _ = std::fs::remove_dir_all(&self.path);
                            Err(git2::Error::from_str(&format!("{} ({}) is not a valid repository, it has been removed: {e}", self.id, self.branch)))
                        }
                    };
                }
                Err(e) if attempt == 0 => {
                    log::warn!("Local copy of {} is broken, recloning: {e}", self.id);
                    drop(commit);
                    drop(repo);
                    let _ = std::fs::remove_dir_all(&self.path);
                }
                Err(e) => return Err(e),
            }
        }
        unreachable!()
    }

    pub fn index(&self) -> std::io::Result<RepositoryIndex> {
        let index: RepositoryIndex = serde_json::from_reader(std::io::BufReader::new(std::fs::File::open(self.path.join("repository.json"))?))?;
        if index.version != super::REPOSITORY_VERSION {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("repository.json version {} is not supported, only version {} manifests are accepted!", index.version, super::REPOSITORY_VERSION)));
        }
        Ok(index)
    }

    pub fn manifest(&self, id: &str) -> std::io::Result<crate::proto::TwintailManifest> {
        if id.is_empty() || id.contains(['/', '\\']) || id.contains("..") {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("Invalid manifest id: {id}")));
        }
        let mut bytes = Vec::new();
        zstd::stream::read::Decoder::new(std::fs::File::open(self.path.join(format!("{id}.ttm")))?)?.take(super::MAX_MANIFEST_SIZE + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > super::MAX_MANIFEST_SIZE {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{id}.ttm is larger than {} bytes!", super::MAX_MANIFEST_SIZE)));
        }
        prost::Message::decode(bytes.as_slice()).map_err(std::io::Error::other)
    }
}
