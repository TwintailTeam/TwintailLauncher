use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
pub struct LauncherState {
    pub offline: AtomicBool,
    pub slow: AtomicBool,
    pub update_available: AtomicBool,
    pub repository_sync: std::sync::OnceLock<std::thread::Thread>,
}

#[derive(Clone, Copy, PartialEq)]
enum Network {
    Online,
    Slow,
    Offline,
}

pub fn monitor(app: xiao::AppHandle) {
    std::thread::spawn(move || {
        let state = app.state::<LauncherState>();
        let (mut shown, mut failures): (Option<Network>, u32) = (None, 0);
        loop {
            let mut network = Network::Offline;
            for endpoint in super::NETWORK_ENDPOINTS {
                let start = std::time::Instant::now();
                if crate::utils::run_async_command(fischl::utils::check_network_status(endpoint.to_string())).is_ok_and(|response| response.status().is_success() || matches!(response.status().as_u16(), 204 | 405)) {
                    if start.elapsed() < super::NETWORK_SLOW_LATENCY {
                        network = Network::Online;
                        break;
                    }
                    network = Network::Slow;
                }
            }
            failures = if network == Network::Online { 0 } else { failures + 1 };
            let network = if network == Network::Online || shown != Some(Network::Online) || failures >= 3 { network } else { Network::Online };
            if shown != Some(network) {
                let previous = shown.replace(network);
                state.offline.store(network == Network::Offline, Ordering::Relaxed);
                state.slow.store(network == Network::Slow, Ordering::Relaxed);
                match network {
                    Network::Online => log::info!("Network is online"),
                    Network::Slow => log::warn!("Network is slow, all endpoints answered slowly"),
                    Network::Offline => log::warn!("Network is offline, all endpoints are unreachable"),
                }
                if network != Network::Offline && matches!(previous, None | Some(Network::Offline)) {
                    if let Some(sync) = state.repository_sync.get() {
                        sync.unpark();
                    }
                    match crate::utils::run_async_command(fischl::utils::get_github_release("TwintailTeam/TwintailLauncher")) {
                        Ok(release) => {
                            let parse = |version: &str| {
                                let version = version.replace('-', ".");
                                let mut parts = version.split('.');
                                (parts.next().unwrap_or("1").parse::<u64>().unwrap_or(1), parts.next().unwrap_or("0").parse::<u64>().unwrap_or(0), parts.next().unwrap_or("0").parse::<u64>().unwrap_or(0))
                            };
                            let latest = release.tag_name.unwrap_or_default().replace("ttl-v", "");
                            let current = app.config()["version"].as_str().unwrap_or("0.0.0");
                            let ordering = parse(current).cmp(&parse(&latest));
                            match ordering {
                                std::cmp::Ordering::Less => log::info!("You are running outdated version of TwintailLauncher!"),
                                std::cmp::Ordering::Equal => log::info!("You are running up to date version of TwintailLauncher!"),
                                std::cmp::Ordering::Greater => log::info!("You are running newer version of TwintailLauncher! Is it dev build?"),
                            }
                            state.update_available.store(ordering.is_lt(), Ordering::Relaxed);
                        }
                        Err(e) => log::warn!("Failed to check for launcher updates: {e}"),
                    }
                }
                app.emit("launcher://state", serde_json::json!({ "offline": state.offline.load(Ordering::Relaxed), "slow": state.slow.load(Ordering::Relaxed), "update_available": state.update_available.load(Ordering::Relaxed) }));
            }
            std::thread::sleep(super::NETWORK_CHECK_INTERVAL);
        }
    });
}
