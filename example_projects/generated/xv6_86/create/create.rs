use core::prelude::v1::*;

const T_DIR: i16 = 1;
const T_FILE: i16 = 2;
const T_DEV: i16 = 3;

pub fn create<T>(
    kind: i16,
    existing: Option<(T, i16)>,
    allocate: impl FnOnce() -> T,
    init_directory: impl FnOnce(&T),
    install: impl FnOnce(&T),
) -> Option<T> {
    // If an existing locked inode is provided, only return it when both kinds are T_FILE
    if let Some((ip, ip_type)) = existing {
        if kind == T_FILE && ip_type == T_FILE {
            return Some(ip);
        }
        // Otherwise, do not call any callbacks; release existing inode (handled by caller/adapter)
        return None;
    }

    // Allocate a new locked inode; panic on failure (C behavior)
    let ip = allocate();

    // For directories, initialize directory contents (parent link count, '.', '..')
    if kind == T_DIR {
        init_directory(&ip);
    }

    // Install the new inode into the parent directory (may panic on failure, per C)
    install(&ip);

    // Return the new locked inode to the caller (caller holds lock & reference)
    Some(ip)
}
