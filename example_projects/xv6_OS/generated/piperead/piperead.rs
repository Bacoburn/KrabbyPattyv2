pub fn piperead(
    nread: u32,
    nwrite: u32,
    write_open: bool,
    requested: i32,
) -> Option<u32> {
    // Blocking condition: nread == nwrite and write_end is open
    if nread == nwrite && write_open {
        return None;
    }

    // Clamp requested to non-negative: max(0, requested)
    let clamped_requested = requested.max(0) as u32;
    
    // Compute available bytes: nwrite - nread with wrapping (xv6 semantics)
    let available = nwrite.wrapping_sub(nread);
    
    // Return min(clamped_requested, available) wrapped in Some
    Some(clamped_requested.min(available))
}
