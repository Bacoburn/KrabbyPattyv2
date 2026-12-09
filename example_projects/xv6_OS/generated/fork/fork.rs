pub fn fork(allocate: impl FnOnce() -> bool, copy_memory: impl FnOnce() -> bool) -> bool {
    if !allocate() {
        return false;
    }
    copy_memory()
}
