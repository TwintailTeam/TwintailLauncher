// Build: rustc --edition=2024 --target x86_64-pc-windows-gnu -C opt-level=z -C panic=abort -C strip=symbols sp_handoff.rs
#![windows_subsystem = "windows"]

use std::env;
use std::process::{Command, ExitCode};

const MAPPING_SIZE: usize = 2048;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateFileMappingW(
        file: isize,
        attrs: *const u8,
        protect: u32,
        max_high: u32,
        max_low: u32,
        name: *const u16,
    ) -> isize;
    fn MapViewOfFile(mapping: isize, access: u32, off_high: u32, off_low: u32, bytes: usize) -> *mut u8;
    fn UnmapViewOfFile(address: *const u8) -> i32;
    fn CloseHandle(handle: isize) -> i32;
}

struct SharedMapping {
    handle: isize,
    view: *mut u8,
}

impl SharedMapping {
    fn create(name: &str, payload: &[u8]) -> Option<Self> {
        if name.is_empty() || payload.is_empty() || payload.len() >= MAPPING_SIZE {
            return None;
        }
        let mut wide: Vec<u16> = name.encode_utf16().collect();
        wide.push(0);
        unsafe {
            // INVALID_HANDLE_VALUE, PAGE_READWRITE, FILE_MAP_WRITE
            let handle = CreateFileMappingW(-1, std::ptr::null(), 0x04, 0, MAPPING_SIZE as u32, wide.as_ptr());
            if handle == 0 { return None; }
            let view = MapViewOfFile(handle, 0x02, 0, 0, MAPPING_SIZE);
            if view.is_null() {
                CloseHandle(handle);
                return None;
            }
            std::ptr::write_bytes(view, 0, MAPPING_SIZE);
            std::ptr::copy_nonoverlapping(payload.as_ptr(), view, payload.len());
            Some(Self { handle, view })
        }
    }
}

impl Drop for SharedMapping {
    fn drop(&mut self) {
        unsafe {
            UnmapViewOfFile(self.view);
            CloseHandle(self.handle);
        }
    }
}

fn run() -> Option<u8> {
    let shm_name = env::var("TTL_SP_SHM_NAME").ok()?;
    let shm_data = env::var("TTL_SP_SHM_DATA").ok()?;
    let target = env::var_os("TTL_SP_TARGET").filter(|v| !v.is_empty())?;
    let workdir = env::var_os("TTL_SP_WORKDIR").filter(|v| !v.is_empty())?;

    let _mapping = SharedMapping::create(&shm_name, shm_data.as_bytes())?;

    let status = Command::new(&target)
        .current_dir(&workdir)
        .args(env::args_os().skip(1))
        .env_remove("TTL_SP_SHM_NAME")
        .env_remove("TTL_SP_SHM_DATA")
        .env_remove("TTL_SP_TARGET")
        .env_remove("TTL_SP_WORKDIR")
        .status()
        .ok()?;

    Some(match status.code() {
        Some(0) => 0,
        Some(c) => u8::try_from(c).unwrap_or(1),
        None => 1,
    })
}

fn main() -> ExitCode {
    run().map_or(ExitCode::FAILURE, ExitCode::from)
}
