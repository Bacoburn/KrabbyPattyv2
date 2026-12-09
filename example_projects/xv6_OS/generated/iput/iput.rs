pub fn iput(
    valid: bool,
    nlink: i16,
    references: impl FnOnce() -> i32,
    reclaim: impl FnOnce(),
) {
    // If inode is invalid or has non-zero nlink, return immediately
    if !valid || nlink != 0 {
        return;
    }

    // At this point: valid && nlink == 0
    // The icache.lock is held by the caller when references() is invoked
    
    let ref_count_snapshot = references();
    
    // Reclaim only if the snapshot shows exactly one reference
    if ref_count_snapshot == 1 {
        reclaim();
    }
}

pub fn release_inode_ref(ref_count: i32) -> i32 {
    // Return ref_count - 1 to allow transition to zero on last reference
    ref_count - 1
}
