pub fn sys_mknod(
    path: impl FnOnce() -> bool,
    major: impl FnOnce() -> Option<i32>,
    minor: impl FnOnce() -> Option<i32>,
) -> Option<(i16, i16, i16)> {
    if !path() {
        return None;
    }

    let major_val = major()?;
    let minor_val = minor()?;

    const T_DEV: i16 = 3;
    Some((T_DEV, major_val as i16, minor_val as i16))
}
