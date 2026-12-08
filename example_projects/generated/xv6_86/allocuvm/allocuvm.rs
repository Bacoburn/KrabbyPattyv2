pub fn allocuvm(old: u32, new: u32, limit: u32) -> Option<(u32, u32)> {
    // Reject if new >= limit
    if new >= limit {
        return None;
    }
    
    // Shrink: return empty range [old, old)
    if new < old {
        return Some((old, old));
    }
    
    // Grow: compute aligned start of old range and return [rounded_old, new)
    let rounded_old = old.wrapping_add(0xFFF) & !0xFFF;
    Some((rounded_old, new))
}
