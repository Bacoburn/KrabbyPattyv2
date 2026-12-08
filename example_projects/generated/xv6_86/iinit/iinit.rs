pub fn iinit(
    count: usize,
    init_cache_lock: impl FnOnce(),
    mut init_inode_lock: impl FnMut(usize),
    read_superblock: impl FnOnce(),
) {
    init_cache_lock();
    
    for i in 0..count {
        init_inode_lock(i);
    }
    
    read_superblock();
}
