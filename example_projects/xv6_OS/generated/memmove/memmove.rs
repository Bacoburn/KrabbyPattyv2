use core::ptr;

/// Returns `true` if a backward copy is required to avoid corruption,
/// i.e., when destination > source and the overlap distance is less than count.
/// Does not perform the actual memory copy.
pub fn memmove(destination: usize, source: usize, count: usize) -> bool {
    if count == 0 {
        return false;
    }
    
    if destination == source {
        return false;
    }
    
    if destination < source {
        // Forward copy is safe; no backward copy needed
        return false;
    }
    
    // destination > source
    let distance = destination - source;
    distance < count
}
