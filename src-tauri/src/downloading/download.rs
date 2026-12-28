use crate::DownloadState;
use crate::downloading::queue::{QueueJobKind, QueueJobOutcome};
use crate::downloading::{DownloadGamePayload, QueueJobPayload};
use crate::utils::db_manager::{get_install_info_by_id, get_manifest_info_by_id};
use crate::utils::repo_manager::get_manifest;
use crate::utils::{models::{FullGameFile, GameVersion}, run_async_command, show_dialog_with_callback};
use fischl::download::game::{Elementa, Game, Kuro, Sophon, Yostar, Zipped};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Runtime, Emitter, Listener, Manager};

pub fn register_download_handler<R: Runtime>(app: &AppHandle<R>) {
    let a = app.clone();
    app.listen("start_game_download", move |event| {
        let payload: DownloadGamePayload = serde_json::from_str(event.payload()).unwrap();
        let state = a.state::<DownloadState>();
        let q = state.queue.lock().unwrap().clone();
        if let Some(queue) = q {
            if queue.has_job_for_id(payload.install.clone()) { log::warn!("Game {} is already queued for download, skipping", payload.install); show_dialog_with_callback(&a, "warning", "TwintailLauncher", "dialogs.game_already_queued", None, None, None); return; }
            queue.enqueue(QueueJobKind::GameDownload, QueueJobPayload::Game(payload));
        } else {
            let h4 = a.clone();
            std::thread::spawn(move || {
                let job_id = format!("direct_download_{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis());
                let _ = run_game_download(h4, payload, job_id);
            });
        }
    });
}

pub fn run_game_download<R: Runtime>(h4: AppHandle<R>, payload: DownloadGamePayload, job_id: String) -> QueueJobOutcome {
    let job_id = Arc::new(job_id);
    let install = match get_install_info_by_id(&h4, payload.install.clone()) {
        Some(v) => v,
        None => { log::warn!("Cannot start download: install {} not found", payload.install); return QueueJobOutcome::Failed; }
    };
    let gid = match get_manifest_info_by_id(&h4, install.manifest_id) {
        Some(v) => v,
        None => return QueueJobOutcome::Failed,
    };

    let mm = get_manifest(&h4, gid.filename);
    if let Some(gm) = mm {
        let version = if payload.is_latest.is_some() { gm.game_versions.iter().filter(|e| e.metadata.version == gm.latest_version).collect::<Vec<&GameVersion>>() } else { gm.game_versions.iter().filter(|e| e.metadata.version == install.version).collect::<Vec<&GameVersion>>() };
        let picked = match version.get(0) {
            Some(v) => *v,
            None => return QueueJobOutcome::Failed,
        };

        let instn = if payload.is_latest.is_some() { Arc::new(picked.metadata.versioned_name.clone()) } else { Arc::new(install.name.clone()) };
        log::info!("Starting game download for \"{}\" ({})", instn, install.id);
        let dlpayload = Arc::new(Mutex::new(HashMap::new()));

        let mut dlp = dlpayload.lock().unwrap();
        dlp.insert("job_id", job_id.to_string());
        dlp.insert("name", instn.clone().to_string());
        dlp.insert("progress", "0".to_string());
        dlp.insert("total", "1000".to_string());
        dlp.insert("speed", "0".to_string());
        dlp.insert("disk", "0".to_string());
        dlp.insert("install_progress", "0".to_string());
        dlp.insert("install_total", "1000".to_string());
        h4.emit("download_progress", dlp.clone()).unwrap();
        drop(dlp);

        let cancel_token = Arc::new(AtomicBool::new(false));
        {
            let state = h4.state::<DownloadState>();
            let mut tokens = state.tokens.lock().unwrap();
            tokens.insert(payload.install.clone(), cancel_token.clone());
        }

        let verified_files = {
            let state = h4.state::<DownloadState>();
            let mut vf = state.verified_files.lock().unwrap();
            vf.entry(payload.install.clone()).or_insert_with(|| Arc::new(Mutex::new(std::collections::HashSet::new()))).clone()
        };

        let mut success = false;
        match picked.metadata.download_mode.as_str() {
            "DOWNLOAD_MODE_FILE" => {
                let install_dir = Path::new(&install.directory).to_path_buf();
                if !install_dir.exists() { std::fs::create_dir_all(&install_dir).unwrap_or_default(); }

                log::debug!("Starting game download using DOWNLOAD_MODE_FILE with {} file(s)", picked.game.full.len());
                let files = picked.game.full.clone();
                let urls = files.iter().map(|v| v.file_url.clone()).collect::<Vec<String>>();
                let combined_download_total: u64 = files.iter().map(|e| e.compressed_size.parse::<u64>().unwrap_or(0)).sum();
                let combined_install_total: u64 = files.iter().map(|e| e.decompressed_size.parse::<u64>().unwrap_or(0)).sum();
                let cumulative_download = Arc::new(std::sync::atomic::AtomicU64::new(0));
                let mut ok = true;
                for e in files.iter() {
                    let url = e.file_url.clone();
                    let hash = e.file_hash.clone();
                    let cancel_token = cancel_token.clone();
                    let dl_ok = run_async_command(async {
                        <Game as Zipped>::download(url.clone(), hash.clone(), install.directory.clone(), false, false, {
                                let dlpayload = dlpayload.clone();
                                let h4 = h4.clone();
                                let instn = instn.clone();
                                let job_id = job_id.clone();
                                let cumulative_download = cumulative_download.clone();
                                move |current, _total, net_speed, disk_speed| {
                                    let mut dlp = dlpayload.lock().unwrap();
                                    let total_dl_progress = cumulative_download.load(Ordering::SeqCst) + current;
                                    dlp.insert("job_id", job_id.to_string());
                                    dlp.insert("name", instn.to_string());
                                    dlp.insert("progress", total_dl_progress.to_string());
                                    dlp.insert("total", combined_download_total.to_string());
                                    dlp.insert("speed", net_speed.to_string());
                                    dlp.insert("disk", disk_speed.to_string());
                                    dlp.insert("install_progress", "0".to_string());
                                    dlp.insert("install_total", combined_install_total.to_string());
                                    dlp.insert("phase", "2".to_string());
                                    h4.emit("download_progress", dlp.clone()).unwrap();
                                    drop(dlp);
                                }
                            }, Some(cancel_token.clone()), Some(verified_files.clone())).await
                    });
                    if !dl_ok { ok = false; break; }
                    cumulative_download.fetch_add(e.compressed_size.parse::<u64>().unwrap_or(0), Ordering::SeqCst);
                }
                if ok {
                    // Get first entry in the list, and start extraction
                    let first = urls.get(0).unwrap();
                    let tmpf = first.split('/').collect::<Vec<&str>>();
                    let fnn = tmpf.last().unwrap().to_string();
                    let downloading_path = install_dir.join("downloading");
                    let archive_path = downloading_path.join("staging").join(fnn.clone());
                    let far = archive_path.to_str().unwrap().to_string();

                    log::debug!("Download complete, starting extraction of {} (Multipart possible!) to {}", far, install.directory);
                    let ext = fischl::utils::extract_archive_with_progress(far, install.directory.clone(), false, None, {
                        let dlpayload = dlpayload.clone();
                        let h4 = h4.clone();
                        let instn = instn.clone();
                        let job_id = job_id.clone();
                        move |current, total| {
                            let mut dlp = dlpayload.lock().unwrap();
                            dlp.insert("job_id", job_id.to_string());
                            dlp.insert("name", instn.to_string());
                            dlp.insert("install_progress", current.to_string());
                            dlp.insert("install_total", total.to_string());
                            dlp.insert("phase", "3".to_string());
                            h4.emit("download_progress", dlp.clone()).unwrap();
                        }
                    });
                    if ext {
                        if downloading_path.exists() { let _ = std::fs::remove_dir_all(&downloading_path); }
                        h4.emit("download_complete", ()).unwrap();
                        log::debug!("Extraction complete for {}, marking download as complete", install.name);
                        success = true;
                    }
                } else {
                    if !cancel_token.load(Ordering::Relaxed) { show_dialog_with_callback(&h4, "warning", "TwintailLauncher", "dialogs.game_download_error", Some(vec!["dialogs.buttons.ok"]), None, Some(std::collections::HashMap::from([("install_name", install.name.as_str())]))); }
                    h4.emit("download_complete", ()).unwrap();
                    log::debug!("Error occurred during DOWNLOAD_MODE_FILE for {}, marking as failed", install.name);
                }
            }
            "DOWNLOAD_MODE_CHUNK" => {
                let install_dir = Path::new(&install.directory);
                if !install_dir.exists() { std::fs::create_dir_all(install_dir).unwrap_or_default(); }
                let downloading_path = install_dir.join("downloading");

                log::debug!("Starting game download using DOWNLOAD_MODE_CHUNK with {} manifest(s)", picked.game.full.len());
                let urls = if gm.biz == "bh3_global" { picked.game.full.clone().iter().filter(|e| e.region_code.clone() == install.region_code.clone()).cloned().collect::<Vec<FullGameFile>>() } else { picked.game.full.clone() };
                // Pre-calculate combined totals across all manifest files
                let combined_download_total: u64 = if gm.biz == "bh3_global" { urls.iter().filter(|e| e.region_code.clone() == install.region_code.clone()).map(|e| e.compressed_size.parse::<u64>().unwrap_or(0)).sum() } else { urls.iter().map(|e| e.compressed_size.parse::<u64>().unwrap_or(0)).sum() };
                let combined_install_total: u64 = if gm.biz == "bh3_global" { urls.iter().filter(|e| e.region_code.clone() == install.region_code.clone()).map(|e| e.decompressed_size.parse::<u64>().unwrap_or(0)).sum() } else { urls.iter().map(|e| e.decompressed_size.parse::<u64>().unwrap_or(0)).sum() };
                // Track cumulative progress from completed manifests
                let cumulative_download = Arc::new(std::sync::atomic::AtomicU64::new(0));
                let cumulative_install = Arc::new(std::sync::atomic::AtomicU64::new(0));
                let total_manifests = urls.len();
                let mut ok = true;
                for (manifest_idx, e) in urls.clone().into_iter().enumerate() {
                    let h4 = h4.clone();
                    let cancel_token = cancel_token.clone();
                    let cumulative_download = cumulative_download.clone();
                    let cumulative_install = cumulative_install.clone();
                    let is_last_manifest = manifest_idx == total_manifests - 1;
                    let rslt = run_async_command(async {
                        <Game as Sophon>::download(e.file_url.clone(), e.file_path.clone(), install.directory.clone(), {
                                let dlpayload = dlpayload.clone();
                                let instn = instn.clone();
                                let job_id = job_id.clone();
                                let cumulative_download = cumulative_download.clone();
                                let cumulative_install = cumulative_install.clone();
                                move |download_current, _download_total, install_current, _install_total, net_speed, disk_speed, phase| {
                                    let mut dlp = dlpayload.lock().unwrap();
                                    let instn = instn.to_string();
                                    // Add cumulative progress from previous manifests to current progress
                                    let total_download_progress = cumulative_download.load(Ordering::SeqCst) + download_current;
                                    let total_install_progress = cumulative_install.load(Ordering::SeqCst) + install_current;
                                    dlp.insert("job_id", job_id.to_string());
                                    dlp.insert("name", instn.clone());
                                    dlp.insert("progress", total_download_progress.to_string());
                                    dlp.insert("total", combined_download_total.to_string());
                                    dlp.insert("speed", net_speed.to_string());
                                    dlp.insert("disk", disk_speed.to_string());
                                    // Include install progress in same event to avoid flickering
                                    dlp.insert("install_progress", total_install_progress.to_string());
                                    dlp.insert("install_total", combined_install_total.to_string());
                                    // Phase: 0=idle, 1=verifying, 2=downloading, 3=installing, 4=validating, 5=moving
                                    // Override phase 5 (moving) to phase 2 (downloading) if not on last manifest
                                    let effective_phase = if phase == 5 && !is_last_manifest { 2 } else { phase };
                                    dlp.insert("phase", effective_phase.to_string());
                                    h4.emit("download_progress", dlp.clone()).unwrap();
                                    drop(dlp);
                                }
                            }, Some(cancel_token.clone()), Some(verified_files.clone())).await
                    });
                    if !rslt { ok = false;break; }
                    // After manifest completes, add its size to cumulative progress
                    cumulative_download.fetch_add(e.compressed_size.parse::<u64>().unwrap_or(0), Ordering::SeqCst);
                    cumulative_install.fetch_add(e.decompressed_size.parse::<u64>().unwrap_or(0), Ordering::SeqCst);
                }
                if ok {
                    if downloading_path.exists() { let _ = std::fs::remove_dir_all(&downloading_path); }
                    log::debug!("All manifests completed for {}, marking download as complete", install.name);
                    h4.emit("download_complete", ()).unwrap();
                    success = true;
                } else {
                    if !cancel_token.load(Ordering::Relaxed) { show_dialog_with_callback(&h4, "warning", "TwintailLauncher", "dialogs.game_download_error", Some(vec!["dialogs.buttons.ok"]), None, Some(std::collections::HashMap::from([("install_name", install.name.as_str())]))); }
                    h4.emit("download_complete", ()).unwrap();
                    log::debug!("Error occurred during DOWNLOAD_MODE_CHUNK for {}, marking as failed", install.name);
                }
            }
            "DOWNLOAD_MODE_RAW" => {
                let install_dir = Path::new(&install.directory);
                if !install_dir.exists() { std::fs::create_dir_all(install_dir).unwrap_or_default(); }
                let downloading_path = install_dir.join("downloading");

                log::debug!("Starting game download using DOWNLOAD_MODE_RAW with {} manifest(s)", picked.game.full.len());
                let is_yostar = gm.biz == "arknights_global" || gm.biz == "stellasora_global";
                let is_elementa = gm.biz == crate::utils::silver_palace::BIZ;
                // yostar and elementa only ever use the first manifest, kuro can ship multiple resource packs (wuwa: common + hd) that all need installing
                let urls = if is_yostar || is_elementa { picked.game.full.iter().take(1).cloned().collect::<Vec<FullGameFile>>() } else { picked.game.full.clone() };
                let combined_download_total: u64 = urls.iter().map(|e| e.compressed_size.parse::<u64>().unwrap_or(0)).sum();
                let combined_install_total: u64 = urls.iter().map(|e| e.decompressed_size.parse::<u64>().unwrap_or(0)).sum();
                let cumulative_download = Arc::new(std::sync::atomic::AtomicU64::new(0));
                let cumulative_install = Arc::new(std::sync::atomic::AtomicU64::new(0));
                let total_manifests = urls.len();
                let mut rslt = !urls.is_empty();
                for (manifest_idx, e) in urls.clone().into_iter().enumerate() {
                    let cancel_token = cancel_token.clone();
                    let is_last_manifest = manifest_idx == total_manifests - 1;
                    let single = total_manifests == 1;
                    // per pack resource base (wuwa), fall back to metadata one for single manifest games (pgr, yostar, elementa)
                    let res_base = if is_yostar || is_elementa || e.file_path.is_empty() { picked.metadata.res_list_url.clone() } else { e.file_path.clone() };
                    let cb = {
                        let dlpayload = dlpayload.clone();
                        let h4 = h4.clone();
                        let instn = instn.clone();
                        let job_id = job_id.clone();
                        let cumulative_download = cumulative_download.clone();
                        let cumulative_install = cumulative_install.clone();
                        move |download_current: u64, download_total: u64, install_current: u64, install_total: u64, net_speed: u64, disk_speed: u64, phase: u8| {
                            let mut dlp = dlpayload.lock().unwrap();
                            // single manifest keeps fischl's own totals, multiple manifests add cumulative progress from previous ones
                            let (p, t, ip, it) = if single { (download_current, download_total, install_current, install_total) } else { (cumulative_download.load(Ordering::SeqCst) + download_current, combined_download_total, cumulative_install.load(Ordering::SeqCst) + install_current, combined_install_total) };
                            dlp.insert("job_id", job_id.to_string());
                            dlp.insert("name", instn.to_string());
                            dlp.insert("progress", p.to_string());
                            dlp.insert("total", t.to_string());
                            dlp.insert("speed", net_speed.to_string());
                            dlp.insert("disk", disk_speed.to_string());
                            dlp.insert("install_progress", ip.to_string());
                            dlp.insert("install_total", it.to_string());
                            // Phase: 0=idle, 1=verifying, 2=downloading, 3=installing, 4=validating, 5=moving
                            // Override phase 5 (moving) to phase 2 (downloading) if not on last manifest
                            let effective_phase = if phase == 5 && !is_last_manifest { 2 } else { phase };
                            dlp.insert("phase", effective_phase.to_string());
                            h4.emit("download_progress", dlp.clone()).unwrap();
                            drop(dlp);
                        }
                    };
                    let ok = run_async_command(async {
                        if is_elementa {
                            <Game as Elementa>::download(e.file_url.clone(), res_base.clone(), install.directory.clone(), cb, Some(cancel_token.clone()), Some(verified_files.clone())).await
                        } else if is_yostar {
                            <Game as Yostar>::download(e.file_url.clone(), res_base.clone(), install.directory.clone(), cb, Some(cancel_token.clone()), Some(verified_files.clone())).await
                        } else {
                            <Game as Kuro>::download(e.file_url.clone(), res_base.clone(), install.directory.clone(), cb, Some(cancel_token.clone()), Some(verified_files.clone())).await
                        }
                    });
                    if !ok { rslt = false; break; }
                    cumulative_download.fetch_add(e.compressed_size.parse::<u64>().unwrap_or(0), Ordering::SeqCst);
                    cumulative_install.fetch_add(e.decompressed_size.parse::<u64>().unwrap_or(0), Ordering::SeqCst);
                }
                if rslt {
                    if downloading_path.exists() { let _ = std::fs::remove_dir_all(&downloading_path); }
                    h4.emit("download_complete", ()).unwrap();
                    log::debug!("Download complete for {}, marking as complete", install.name);
                    success = true;
                    #[cfg(target_os = "linux")]
                    if !is_yostar && !is_elementa { crate::utils::apply_patch(&h4, install.directory.clone(), "aki".to_string(), "add".to_string()); }
                } else {
                    if !cancel_token.load(Ordering::Relaxed) { show_dialog_with_callback(&h4, "warning", "TwintailLauncher", "dialogs.game_download_error", Some(vec!["dialogs.buttons.ok"]), None, Some(std::collections::HashMap::from([("install_name", install.name.as_str())]))); }
                    h4.emit("download_complete", ()).unwrap();
                    log::debug!("Error occurred during DOWNLOAD_MODE_RAW for {}, marking as failed", install.name);
                }
            }
            "DOWNLOAD_MODE_MULTIFILE" => {
                let install_dir = Path::new(&install.directory).to_path_buf();
                if !install_dir.exists() { std::fs::create_dir_all(&install_dir).unwrap_or_default(); }

                log::debug!("Starting game download using DOWNLOAD_MODE_MULTIFILE with {} file(s)", picked.game.full.len());
                let files = picked.game.full.clone();
                let combined_download_total: u64 = files.iter().map(|e| e.compressed_size.parse::<u64>().unwrap_or(0)).sum();
                let combined_install_total: u64 = files.iter().map(|e| e.decompressed_size.parse::<u64>().unwrap_or(0)).sum();
                let cumulative_download = Arc::new(std::sync::atomic::AtomicU64::new(0));
                let cumulative_install = Arc::new(std::sync::atomic::AtomicU64::new(0));
                let total_files = files.len();
                let mut ok = true;
                for (_file_idx, e) in files.iter().enumerate() {
                    let url = e.file_url.clone();
                    let hash = e.file_hash.clone();
                    let cancel_token = cancel_token.clone();
                    let dl_ok = run_async_command(async {
                        <Game as Zipped>::download(url.clone(), hash.clone(), install.directory.clone(), false, false,{
                                let dlpayload = dlpayload.clone();
                                let h4 = h4.clone();
                                let instn = instn.clone();
                                let job_id = job_id.clone();
                                let cumulative_download = cumulative_download.clone();
                                move |current, _total, net_speed, disk_speed| {
                                    let mut dlp = dlpayload.lock().unwrap();
                                    let total_dl_progress = cumulative_download.load(Ordering::SeqCst) + current;
                                    dlp.insert("job_id", job_id.to_string());
                                    dlp.insert("name", instn.to_string());
                                    dlp.insert("progress", total_dl_progress.to_string());
                                    dlp.insert("total", combined_download_total.to_string());
                                    dlp.insert("speed", net_speed.to_string());
                                    dlp.insert("disk", disk_speed.to_string());
                                    dlp.insert("install_progress", "0".to_string());
                                    dlp.insert("install_total", combined_install_total.to_string());
                                    dlp.insert("phase", "2".to_string());
                                    h4.emit("download_progress", dlp.clone()).unwrap();
                                    drop(dlp);
                                }
                            }, Some(cancel_token.clone()), Some(verified_files.clone())).await
                    });
                    if !dl_ok { ok = false; break; }
                    cumulative_download.fetch_add(e.compressed_size.parse::<u64>().unwrap_or(0), Ordering::SeqCst);
                }
                if ok {
                    let downloading_path = install_dir.join("downloading");
                    ok = true;
                    for (file_idx, e) in files.iter().enumerate() {
                        let fnn = e.file_url.split('/').last().unwrap_or_default().to_string();
                        let archive_path = downloading_path.join("staging").join(&fnn);
                        let far = archive_path.to_str().unwrap().to_string();
                        let file_install_size = e.decompressed_size.parse::<u64>().unwrap_or(0);
                        if !archive_path.exists() { log::debug!("Archive {} not found at expected path, cannot extract ({}/{})", far, file_idx + 1, total_files); ok = false; break; }
                        log::debug!("Extracting archive {} to {} ({}/{})", far, install.directory, file_idx + 1, total_files);
                        let ext = fischl::utils::extract_archive_with_progress(far, install.directory.clone(), false, None, {
                            let dlpayload = dlpayload.clone();
                            let h4 = h4.clone();
                            let instn = instn.clone();
                            let job_id = job_id.clone();
                            let cumulative_install = cumulative_install.clone();
                            move |current, _total| {
                                let mut dlp = dlpayload.lock().unwrap();
                                let total_inst_progress = cumulative_install.load(Ordering::SeqCst) + current;
                                dlp.insert("job_id", job_id.to_string());
                                dlp.insert("name", instn.to_string());
                                dlp.insert("install_progress", total_inst_progress.to_string());
                                dlp.insert("install_total", combined_install_total.to_string());
                                dlp.insert("phase", "3".to_string());
                                h4.emit("download_progress", dlp.clone()).unwrap();
                            }
                        });
                        if !ext { ok = false; break; }
                        cumulative_install.fetch_add(file_install_size, Ordering::SeqCst);
                    }
                    if ok {
                        if downloading_path.exists() { let _ = std::fs::remove_dir_all(&downloading_path); }
                        h4.emit("download_complete", ()).unwrap();
                        log::debug!("All {} archives extracted for {}, marking download as complete", total_files, install.name);
                        success = true;
                    } else {
                        if !cancel_token.load(Ordering::Relaxed) { show_dialog_with_callback(&h4, "warning", "TwintailLauncher", "dialogs.game_download_error", Some(vec!["dialogs.buttons.ok"]), None, Some(std::collections::HashMap::from([("install_name", install.name.as_str())]))); }
                        h4.emit("download_complete", ()).unwrap();
                        log::debug!("Error occurred during DOWNLOAD_MODE_MULTIFILE extraction for {}, marking as failed", install.name);
                    }
                } else {
                    if !cancel_token.load(Ordering::Relaxed) { show_dialog_with_callback(&h4, "warning", "TwintailLauncher", "dialogs.game_download_error", Some(vec!["dialogs.buttons.ok"]), None, Some(std::collections::HashMap::from([("install_name", install.name.as_str())]))); }
                    h4.emit("download_complete", ()).unwrap();
                    log::debug!("Error occurred during DOWNLOAD_MODE_MULTIFILE for {}, marking as failed", install.name);
                }
            }
            _ => { log::debug!("We should not be here... HOW IN THE ABSOLUTE HELL DID WE GET HERE? DOWNLOAD_MODE_???"); show_dialog_with_callback(&h4, "error", "TwintailLauncher", "dialogs.unsupported_download_mode", Some(vec!["dialogs.buttons.ok"]), None, None); }
        }

        let mut cancelled = false;
        {
            let state = h4.state::<DownloadState>();
            let tokens = state.tokens.lock().unwrap();
            if let Some(token) = tokens.get(&payload.install) { if token.load(Ordering::Relaxed) { cancelled = true; } }
        }

        {
            let state = h4.state::<DownloadState>();
            let mut tokens = state.tokens.lock().unwrap();
            tokens.remove(&payload.install);
        }

        if cancelled {
            log::info!("Download cancelled for \"{}\" ({})", instn, payload.install);
            let mut dlp = HashMap::new();
            dlp.insert("job_id", job_id.to_string());
            dlp.insert("name", instn.to_string());
            h4.emit("download_paused", dlp).unwrap();
            return QueueJobOutcome::Cancelled;
        }
        if success {
            log::info!("Download completed for \"{}\" ({})", instn, payload.install);
            { verified_files.lock().unwrap().clear(); }
            QueueJobOutcome::Completed
        } else {
            log::warn!("Download failed for \"{}\" ({})", instn, payload.install);
            { verified_files.lock().unwrap().clear(); }
            QueueJobOutcome::Failed
        }
    } else {
        log::warn!("Cannot start download: manifest not found for install {}", payload.install);
        QueueJobOutcome::Failed
    }
}
