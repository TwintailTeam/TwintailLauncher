use aes::Aes192;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use cbc::cipher::{BlockEncryptMut, KeyIvInit, block_padding::Pkcs7};
use chrono::{DateTime, Utc};
use serde::Serialize;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const BIZ: &str = "silverpalace_global";
#[cfg(target_os = "linux")]
pub const CLIENT: &str = "SilverPalaceClient.exe";
const RENDERER_EXE: &str = "SilverPalaceClient-Win64-Shipping.exe";

const AES_KEY: [u8; 24] = *b"vs0U9Jo1Iz3TpEfnTORHm7Eh";
const AES_IV: [u8; 16] = *b"1aORFg5tC2AT5MBM";
const GLOBAL_ENV: &str = "official_global_release";
const DEVICE_UDID_FILE: &str = "silverpalace_device_udid";
const MAPPING_SIZE: usize = 2048;

type Aes192CbcEnc = cbc::Encryptor<Aes192>;

pub struct Handoff {
    pub mapping_name: String,
    pub key_arg: String,
    pub payload: String,
}

#[derive(Serialize)]
struct Payload<'a> {
    #[serde(rename = "Ticket")]
    ticket: String,
    #[serde(rename = "InstallDir")]
    install_dir: String,
    env: &'a str,
    #[serde(rename = "DeviceUDID")]
    device_udid: &'a str,
    #[serde(rename = "Timestamp")]
    timestamp: u64,
    #[serde(rename = "IpcPipeName")]
    ipc_pipe_name: &'a str,
    account: &'a str,
    #[serde(rename = "SubPlatform")]
    sub_platform: &'a str,
    #[serde(rename = "TrackId")]
    track_id: &'a str,
}

pub fn device_udid(app_data_dir: Option<&Path>) -> String {
    let generate = || {
        let hex = format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple());
        hex[..36].to_owned()
    };
    let Some(dir) = app_data_dir else { return generate(); };
    let path = dir.join(DEVICE_UDID_FILE);
    if let Ok(existing) = fs::read_to_string(&path) {
        let trimmed = existing.trim();
        if trimmed.len() == 36 && trimmed.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return trimmed.to_owned();
        }
    }
    let generated = generate();
    let _ = fs::create_dir_all(dir);
    if let Err(e) = fs::write(&path, &generated) {
        log::warn!("Failed to persist Silver Palace device ID: {e}");
    }
    generated
}

fn seal(plaintext: &[u8]) -> String {
    let encrypted = Aes192CbcEnc::new(&AES_KEY.into(), &AES_IV.into())
        .encrypt_padded_vec_mut::<Pkcs7>(plaintext);
    STANDARD.encode(encrypted)
}

pub fn prepare_handoff(windows_game_root: &str, device_udid: &str) -> Result<Handoff, &'static str> {
    let root = windows_game_root.replace('/', "\\");
    let root = root.trim_end_matches('\\');
    if root.is_empty() {
        return Err("invalid_handoff");
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let ts = DateTime::<Utc>::from_timestamp(now.as_secs() as i64, now.subsec_millis() * 1_000_000)
        .unwrap_or(DateTime::UNIX_EPOCH)
        .format("%Y-%m-%d %H:%M:%S.%3f");
    let body = Payload {
        ticket: format!("|||{ts}|{}", STANDARD.encode(AES_KEY)),
        install_dir: format!("{root}\\SDKGamedata\\Paks"),
        env: GLOBAL_ENV,
        device_udid,
        timestamp: now.as_secs(),
        ipc_pipe_name: "",
        account: "",
        sub_platform: "",
        track_id: "",
    };
    let json = serde_json::to_string(&body).map_err(|_| "invalid_handoff")?;
    let payload = seal(json.as_bytes());
    if payload.len() >= MAPPING_SIZE {
        return Err("handoff_too_large");
    }
    let mapping_name = format!("SilverPalace_{}", uuid::Uuid::new_v4().simple());
    let key_arg = format!("-Key={}", seal(mapping_name.as_bytes()));
    Ok(Handoff { mapping_name, key_arg, payload })
}

#[cfg(target_os = "windows")]
pub fn playing() -> bool {
    fischl::utils::is_process_running(RENDERER_EXE)
}

// UE5 renames comm to GameThread and unmaps the shipping exe after startup, so check Wine's /proc/PID/cmdline
#[cfg(target_os = "linux")]
fn wine_exe_name(argv0: &str) -> &str {
    let trimmed = argv0.trim_start();
    let token = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else {
        let lower = trimmed.to_ascii_lowercase();
        let mut end = None;
        let mut pos = 0;
        while let Some(found) = lower[pos..].find(".exe") {
            let idx = pos + found + 4;
            if idx == trimmed.len() || trimmed.as_bytes()[idx].is_ascii_whitespace() {
                end = Some(idx);
                break;
            }
            pos = idx;
        }
        end.map_or_else(|| trimmed.split_whitespace().next().unwrap_or(""), |i| &trimmed[..i])
    };
    token.rsplit(['/', '\\']).next().unwrap_or("")
}

#[cfg(target_os = "linux")]
pub fn playing() -> bool {
    const LOADERS: &[&str] = &["wine", "wine64", "wine-preloader", "wine64-preloader"];
    let Ok(entries) = fs::read_dir("/proc") else { return false; };
    entries.flatten().any(|entry| {
        if entry.file_name().to_str().and_then(|s| s.parse::<u32>().ok()).is_none() {
            return false;
        }
        let Ok(exe) = fs::read_link(entry.path().join("exe")) else { return false; };
        let loader = exe.file_name().unwrap_or_default().to_string_lossy();
        if !LOADERS.iter().any(|l| loader.eq_ignore_ascii_case(l)) {
            return false;
        }
        let Ok(cmdline) = fs::read(entry.path().join("cmdline")) else { return false; };
        let Some(arg0) = cmdline.split(|&b| b == 0).next().filter(|a| !a.is_empty()) else {
            return false;
        };
        wine_exe_name(&String::from_utf8_lossy(arg0)).eq_ignore_ascii_case(RENDERER_EXE)
    })
}

// Silver Palace rejects Z:\ paths in its handoff InstallDir, so map the game folder to a drive letter
#[cfg(target_os = "linux")]
pub fn wine_game_root(prefix: &Path, game_dir: &Path, is_proton: bool) -> Result<String, &'static str> {
    let target = game_dir.canonicalize().map_err(|_| "wine_drive_failed")?;
    let drive_c = prefix.join("pfx/drive_c");
    if let Ok(canonical_c) = drive_c.canonicalize() {
        if let Ok(rel) = target.strip_prefix(&canonical_c) {
            if rel.as_os_str().is_empty() {
                return Ok("C:".to_owned());
            }
            let rel_str = rel.to_str().ok_or("wine_drive_failed")?.replace('/', "\\");
            return Ok(format!("C:\\{rel_str}"));
        }
    }
    let dosdevices = prefix.join("pfx/dosdevices");
    let fresh_dosdevices = !dosdevices.exists();
    fs::create_dir_all(&dosdevices).map_err(|_| "wine_drive_failed")?;
    // Plain Wine only populates c: and z: when it creates dosdevices itself
    if !is_proton && fresh_dosdevices {
        fs::create_dir_all(&drive_c).map_err(|_| "wine_drive_failed")?;
        let _ = std::os::unix::fs::symlink("../drive_c", dosdevices.join("c:"));
        let _ = std::os::unix::fs::symlink("/", dosdevices.join("z:"));
    }
    // Skip a/b, c (drive_c), s (Proton gamedrive), z (root) and <x>:: mount drives
    const LETTERS: &[char] = &[
        'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r',
        't', 'u', 'v', 'w', 'x', 'y', 'd', 'e', 'f',
    ];
    let managed = |letter: char| dosdevices.join(format!("{letter}::")).symlink_metadata().is_ok();
    for &letter in LETTERS {
        if managed(letter) { continue; }
        let link = dosdevices.join(format!("{letter}:"));
        if link.symlink_metadata().is_ok_and(|m| m.file_type().is_symlink())
            && link.canonicalize().is_ok_and(|p| p == target)
        {
            return Ok(format!("{}:", letter.to_ascii_uppercase()));
        }
    }
    for &letter in LETTERS {
        if managed(letter) { continue; }
        let link = dosdevices.join(format!("{letter}:"));
        if link.symlink_metadata().is_err() {
            std::os::unix::fs::symlink(&target, &link).map_err(|_| "wine_drive_failed")?;
            return Ok(format!("{}:", letter.to_ascii_uppercase()));
        }
    }
    Err("wine_drive_failed")
}

#[cfg(target_os = "windows")]
mod win {
    use super::{Handoff, MAPPING_SIZE, device_udid, prepare_handoff};
    use std::collections::BTreeMap;
    use std::ffi::OsString;
    use std::io;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::Path;
    use std::process::Command;
    use windows::core::{HSTRING, Owned, PCWSTR, PWSTR};
    use windows::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE, WAIT_OBJECT_0};
    use windows::Win32::Security::{
        DuplicateTokenEx, GetTokenInformation, ImpersonateLoggedOnUser, RevertToSelf,
        SecurityImpersonation, TOKEN_ADJUST_DEFAULT, TOKEN_ADJUST_SESSIONID, TOKEN_ASSIGN_PRIMARY,
        TOKEN_DUPLICATE, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation, TokenPrimary,
    };
    use windows::Win32::System::Environment::{CreateEnvironmentBlock, DestroyEnvironmentBlock};
    use windows::Win32::System::Memory::{
        CreateFileMappingW, FILE_MAP_WRITE, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile,
        PAGE_READWRITE, UnmapViewOfFile,
    };
    use windows::Win32::System::Threading::{
        CREATE_NO_WINDOW, CREATE_PROCESS_LOGON_FLAGS, CREATE_UNICODE_ENVIRONMENT,
        CreateProcessWithTokenW, GetCurrentProcess, GetExitCodeProcess, INFINITE, OpenProcess,
        OpenProcessToken, PROCESS_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION, STARTUPINFOW,
        WaitForSingleObject,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetShellWindow, GetWindowThreadProcessId};

    struct RevertGuard;
    impl Drop for RevertGuard {
        fn drop(&mut self) {
            if unsafe { RevertToSelf() }.is_err() {
                std::process::abort();
            }
        }
    }

    struct LocalMapping {
        _handle: Owned<HANDLE>,
        view: MEMORY_MAPPED_VIEW_ADDRESS,
    }

    unsafe impl Send for LocalMapping {}

    impl LocalMapping {
        fn create(handoff: &Handoff, target_token: Option<HANDLE>) -> io::Result<Self> {
            let payload = handoff.payload.as_bytes();
            let name = HSTRING::from(&handoff.mapping_name);
            unsafe {
                // Impersonate the desktop token so the mapping gets a medium-integrity DACL the game can open
                let handle = {
                    let _guard = match target_token {
                        Some(tok) => {
                            ImpersonateLoggedOnUser(tok)?;
                            Some(RevertGuard)
                        }
                        None => None,
                    };
                    Owned::new(CreateFileMappingW(INVALID_HANDLE_VALUE, None, PAGE_READWRITE, 0, MAPPING_SIZE as u32, &name)?)
                };
                let view = MapViewOfFile(*handle, FILE_MAP_WRITE, 0, 0, MAPPING_SIZE);
                if view.Value.is_null() {
                    return Err(io::Error::last_os_error());
                }
                std::ptr::write_bytes(view.Value.cast::<u8>(), 0, MAPPING_SIZE);
                std::ptr::copy_nonoverlapping(payload.as_ptr(), view.Value.cast::<u8>(), payload.len());
                Ok(Self { _handle: handle, view })
            }
        }
    }

    impl Drop for LocalMapping {
        fn drop(&mut self) {
            unsafe { let _ = UnmapViewOfFile(self.view); }
        }
    }

    struct OwnedHandle(Owned<HANDLE>);
    unsafe impl Send for OwnedHandle {}

    fn token_is_elevated(token: HANDLE) -> io::Result<bool> {
        let mut elevation = TOKEN_ELEVATION::default();
        let mut len = 0u32;
        unsafe {
            GetTokenInformation(token, TokenElevation, Some((&raw mut elevation).cast()), size_of::<TOKEN_ELEVATION>() as u32, &mut len)?;
        }
        Ok(elevation.TokenIsElevated != 0)
    }

    fn unelevated_desktop_token() -> io::Result<Option<Owned<HANDLE>>> {
        unsafe {
            let mut cur = HANDLE::default();
            OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut cur)?;
            let cur = Owned::new(cur);
            if !token_is_elevated(*cur)? {
                return Ok(None);
            }
            let mut pid = 0u32;
            if GetWindowThreadProcessId(GetShellWindow(), Some(&mut pid)) == 0 || pid == 0 {
                return Err(io::Error::new(io::ErrorKind::NotFound, "desktop shell window not found"));
            }
            let shell = Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)?);
            let mut shell_tok = HANDLE::default();
            OpenProcessToken(*shell, TOKEN_DUPLICATE | TOKEN_QUERY, &mut shell_tok)?;
            let shell_tok = Owned::new(shell_tok);
            if token_is_elevated(*shell_tok)? {
                // UAC is off or running under built-in Administrator, no unelevated token to copy
                log::warn!("Desktop shell is elevated, launching Silver Palace directly");
                return Ok(None);
            }
            let mut primary = HANDLE::default();
            DuplicateTokenEx(
                *shell_tok,
                TOKEN_ASSIGN_PRIMARY | TOKEN_DUPLICATE | TOKEN_QUERY | TOKEN_ADJUST_DEFAULT | TOKEN_ADJUST_SESSIONID,
                None,
                SecurityImpersonation,
                TokenPrimary,
                &mut primary,
            )?;
            Ok(Some(Owned::new(primary)))
        }
    }

    fn quote_win_arg(arg: &str) -> String {
        if !arg.is_empty() && !arg.chars().any(|c| matches!(c, ' ' | '\t' | '"')) {
            return arg.to_owned();
        }
        let mut out = String::with_capacity(arg.len() + 2);
        out.push('"');
        let mut slashes = 0usize;
        for ch in arg.chars() {
            if ch == '\\' {
                slashes += 1;
            } else if ch == '"' {
                out.extend(std::iter::repeat_n('\\', slashes * 2 + 1));
                out.push('"');
                slashes = 0;
            } else {
                out.extend(std::iter::repeat_n('\\', slashes));
                slashes = 0;
                out.push(ch);
            }
        }
        out.extend(std::iter::repeat_n('\\', slashes * 2));
        out.push('"');
        out
    }

    fn build_cmdline(cmd: &Command) -> io::Result<Vec<u16>> {
        let prog = cmd.get_program().to_string_lossy();
        let mut parts = Vec::with_capacity(cmd.get_args().len() + 1);
        parts.push(quote_win_arg(&prog));
        for arg in cmd.get_args() {
            parts.push(quote_win_arg(&arg.to_string_lossy()));
        }
        let lower = prog.to_ascii_lowercase();
        let joined = if lower.ends_with(".bat") || lower.ends_with(".cmd") {
            format!("cmd.exe /c \"{}\"", parts.join(" "))
        } else {
            parts.join(" ")
        };
        let mut wide: Vec<u16> = OsString::from(joined).encode_wide().collect();
        wide.push(0);
        if wide.len() > 1024 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "command line exceeds 1024 characters"));
        }
        Ok(wide)
    }

    fn build_env_block(token: HANDLE, cmd: &Command) -> io::Result<Option<Vec<u16>>> {
        if cmd.get_envs().next().is_none() {
            return Ok(None);
        }
        let mut env_ptr = std::ptr::null_mut();
        let mut merged = BTreeMap::new();
        unsafe {
            CreateEnvironmentBlock(&mut env_ptr, Some(token), false)?;
            let mut cur = env_ptr.cast::<u16>();
            while *cur != 0 {
                let mut len = 0usize;
                while *cur.add(len) != 0 { len += 1; }
                let slice = std::slice::from_raw_parts(cur, len);
                if let Some(eq) = slice.iter().position(|&c| c == b'=' as u16).filter(|&i| i > 0) {
                    let k = OsString::from_wide(&slice[..eq]);
                    merged.insert(k.to_string_lossy().to_ascii_uppercase(), (k, OsString::from_wide(&slice[eq + 1..])));
                }
                cur = cur.add(len + 1);
            }
            let _ = DestroyEnvironmentBlock(env_ptr);
        }
        for (k, v) in cmd.get_envs() {
            let upper = k.to_string_lossy().to_ascii_uppercase();
            match v {
                Some(val) => { merged.insert(upper, (k.to_os_string(), val.to_os_string())); }
                None => { merged.remove(&upper); }
            }
        }
        let mut block = Vec::new();
        for (k, v) in merged.into_values() {
            block.extend(k.encode_wide());
            block.push(b'=' as u16);
            block.extend(v.encode_wide());
            block.push(0);
        }
        block.push(0);
        Ok(Some(block))
    }

    fn spawn_cmd(token: Option<HANDLE>, cmd: &mut Command, mapping: Option<LocalMapping>) -> io::Result<Option<i32>> {
        let Some(tok) = token else {
            let mut child = cmd.spawn()?;
            if let Some(status) = child.try_wait()? {
                drop(mapping);
                return Ok(Some(status.code().unwrap_or(1)));
            }
            if let Some(mapping) = mapping {
                std::thread::spawn(move || {
                    let _ = child.wait();
                    drop(mapping);
                });
            }
            return Ok(None);
        };

        let mut cmdline = build_cmdline(cmd)?;
        let env_block = build_env_block(tok, cmd)?;
        let workdir = cmd.get_current_dir().map(|p| HSTRING::from(p.as_os_str()));
        let si = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..Default::default() };
        let mut pi = PROCESS_INFORMATION::default();
        let flags = CREATE_NO_WINDOW | if env_block.is_some() { CREATE_UNICODE_ENVIRONMENT } else { Default::default() };
        unsafe {
            CreateProcessWithTokenW(
                tok,
                CREATE_PROCESS_LOGON_FLAGS(0),
                PCWSTR::null(),
                Some(PWSTR(cmdline.as_mut_ptr())),
                flags,
                env_block.as_ref().map(|b| b.as_ptr().cast()),
                workdir.as_ref().map_or(PCWSTR::null(), |w| PCWSTR(w.as_ptr())),
                &si,
                &mut pi,
            )?;
            let _thread = Owned::new(pi.hThread);
            let process = Owned::new(pi.hProcess);
            if WaitForSingleObject(*process, 0) == WAIT_OBJECT_0 {
                let mut code = 0u32;
                GetExitCodeProcess(*process, &mut code)?;
                drop(mapping);
                return Ok(Some(code as i32));
            }
            if let Some(mapping) = mapping {
                let proc = OwnedHandle(process);
                std::thread::spawn(move || {
                    let proc = proc;
                    WaitForSingleObject(*proc.0, INFINITE);
                    drop(mapping);
                });
            }
            Ok(None)
        }
    }

    pub struct WindowsLaunch {
        token: Option<Owned<HANDLE>>,
        handoff: Handoff,
    }

    impl WindowsLaunch {
        pub fn key_arg(&self) -> &str {
            &self.handoff.key_arg
        }

        pub fn spawn_prelaunch(&self, cmd: &mut Command) -> io::Result<Option<i32>> {
            spawn_cmd(self.token.as_deref().copied(), cmd, None)
        }

        pub fn spawn_game(&self, cmd: &mut Command) -> io::Result<Option<i32>> {
            let mapping = LocalMapping::create(&self.handoff, self.token.as_deref().copied())?;
            spawn_cmd(self.token.as_deref().copied(), cmd, Some(mapping))
        }
    }

    pub fn prepare_windows_launch(game_dir: &str, app_data_dir: Option<&Path>) -> Result<WindowsLaunch, &'static str> {
        let token = unelevated_desktop_token().map_err(|e| {
            log::error!("Failed to acquire unelevated desktop token for Silver Palace: {e}");
            "token_failed"
        })?;
        let udid = device_udid(app_data_dir);
        let handoff = prepare_handoff(game_dir, &udid).inspect_err(|e| {
            log::error!("Failed to prepare Silver Palace handoff: {e}");
        })?;
        Ok(WindowsLaunch { token, handoff })
    }
}

#[cfg(target_os = "windows")]
pub use win::prepare_windows_launch;
