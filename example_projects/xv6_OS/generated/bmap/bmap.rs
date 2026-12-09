pub fn bmap<T>(
    logical: u32,
    direct_count: u32,
    indirect_count: u32,
    direct: impl FnOnce(u32) -> T,
    indirect: impl FnOnce(u32) -> T,
) -> Option<T> {
    // Direct range: check before any subtraction
    if logical < direct_count {
        return Some(direct(logical));
    }

    // Compute index only after confirming logical >= direct_count
    let index = logical - direct_count;

    // Indirect range
    if index < indirect_count {
        return Some(indirect(index));
    }

    // Out of range
    None
}

pub fn bmap_slot(current: u32, allocate: impl FnOnce() -> u32) -> u32 {
    if current != 0 {
        current
    } else {
        allocate()
    }
}
