pub fn sleep(
    has_process: bool,
    has_lock:    bool,
    same_lock:   bool,
) -> Result<bool, i32> {
    if !has_process {
        return Err(1);
    }
    
    if !has_lock {
        return Err(2);
    }
    
    Ok(!same_lock)
}
