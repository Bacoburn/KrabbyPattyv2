pub fn pipewrite(nread: u32, nwrite: u32, remaining: u32, capacity: u32) -> u32 {
    // Compute occupancy using wrapping subtraction (handles overflow for circular buffer)
    let occupancy = nwrite.wrapping_sub(nread);
    
    // Clamp occupancy to capacity to prevent invalid state
    let occupancy = occupancy.min(capacity);
    
    // Compute available space (never negative due to saturating_sub)
    let available = capacity.saturating_sub(occupancy);
    
    // Return 0 if pipe is full or no data to write
    if remaining == 0 || available == 0 {
        return 0;
    }
    
    // Return the minimum of remaining data and available space
    remaining.min(available)
}
