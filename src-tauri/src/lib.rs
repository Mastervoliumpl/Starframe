#[cfg(windows)]
pub mod backend;
pub mod deployment;
pub mod game;
pub mod launch;
pub mod local_import;
pub mod maintenance;
pub mod mods;
pub mod ordering;
pub mod packages;
pub mod references;
pub mod registry;
pub mod runtime_contract;
pub mod selection;
pub mod sharing;
pub mod space;
pub mod storage;
pub mod updates;
#[cfg(windows)]
pub mod windows_game;

#[cfg(test)]
mod desktop_contract;

mod filesystem;

pub(crate) fn hex_lower(bytes: impl AsRef<[u8]>) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let bytes = bytes.as_ref();
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}
