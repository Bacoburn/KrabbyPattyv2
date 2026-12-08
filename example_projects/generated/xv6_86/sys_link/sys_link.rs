pub fn sys_link<T>(
    is_directory: bool,
    reserve: impl FnOnce() -> T,
    insert: impl FnOnce(&T) -> bool,
    rollback: impl FnOnce(T),
) -> bool {
    if is_directory {
        return false;
    }

    let token = reserve();
    if insert(&token) {
        true
    } else {
        rollback(token);
        false
    }
}
