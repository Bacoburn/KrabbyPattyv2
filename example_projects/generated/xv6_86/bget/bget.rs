use core::prelude::v1::*;

pub fn bget<T>(
    dev: u32,
    blockno: u32,
    mut most_recent_first: impl Iterator<Item = (T, u32, u32)>,
    mut least_recent_first: impl Iterator<Item = (T, u32, bool)>,
) -> Option<(T, bool)> {
    // Step 2: Scan most_recent_first for exact device-and-block match
    for (token, cached_dev, cached_blockno) in most_recent_first {
        if cached_dev == dev && cached_blockno == blockno {
            return Some((token, true));
        }
    }

    // Step 3: Scan least_recent_first for recyclable buffer (refcnt == 0 && !dirty)
    for (token, refcnt, dirty) in least_recent_first {
        if refcnt == 0 && !dirty {
            return Some((token, false));
        }
    }

    // Step 4: No candidate found
    None
}
