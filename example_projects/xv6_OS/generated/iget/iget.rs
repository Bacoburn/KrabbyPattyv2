pub fn iget(
    dev: u32,
    inum: u32,
    capacity: u32,
    mut inspect: impl FnMut(u32) -> (i32, u32, u32),
) -> Option<(u32, bool)> {
    if capacity == 0 {
        return None;
    }

    let mut first_empty: Option<u32> = None;

    for i in 0..capacity {
        let (ref_count, cached_dev, cached_inum) = inspect(i);

        // Check for a hit: ref_count > 0 and identifiers match
        if ref_count > 0 && cached_dev == dev && cached_inum == inum {
            return Some((i, true));
        }

        // Track the first empty slot (ref_count == 0)
        if ref_count == 0 && first_empty.is_none() {
            first_empty = Some(i);
        }
    }

    // Return first empty slot if found, otherwise None
    first_empty.map(|idx| (idx, false))
}
