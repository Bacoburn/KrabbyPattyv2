pub fn freerange(start: u32, end: u32, page_size: u32) -> Option<(u32, u32)> {
    // Validate page_size: must be positive power of two
    if page_size == 0 || (page_size & (page_size - 1)) != 0 {
        return None;
    }

    // Compute mask for alignment
    let mask = page_size - 1;

    // Round start upward to aligned address
    let first_aligned = if mask == 0 {
        // page_size == 1, no rounding needed
        start
    } else {
        // Check overflow on start + mask
        let sum = start.checked_add(mask)?;
        sum & !mask
    };

    // Check if range contains at least one full page
    if first_aligned >= end {
        return None;
    }

    // Compute number of full pages
    let diff = end - first_aligned;
    let num_pages = diff / page_size;

    // Ensure at least one full page exists
    if num_pages == 0 {
        return None;
    }

    Some((first_aligned, num_pages))
}
