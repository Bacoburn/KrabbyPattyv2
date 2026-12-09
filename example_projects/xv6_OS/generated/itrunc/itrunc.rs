pub fn itrunc(
    direct: &[u32],
    has_indirect: bool,
    mut release_direct: impl FnMut(u32),
    release_indirect: impl FnOnce(),
) {
    for (i, &addr) in direct.iter().enumerate() {
        if addr != 0 {
            release_direct(i as u32);
        }
    }
    if has_indirect {
        release_indirect();
    }
}

pub fn itrunc_indirect(
    entries: &[u32],
    mut release_entry: impl FnMut(u32),
) {
    for (i, &addr) in entries.iter().enumerate() {
        if addr != 0 {
            release_entry(i as u32);
        }
    }
}
