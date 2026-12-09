pub fn sys_exec(
    base: u32,
    slots: usize,
    mut fetch_word: impl FnMut(u32) -> Option<u32>,
    mut store: impl FnMut(usize, u32) -> bool,
) -> bool {
    // Step 1: Early exit for zero slots
    if slots == 0 {
        return false;
    }

    // Step 2: Loop over indices 0..slots
    for i in 0..slots {
        // Compute address: base + 4*i, with wrapping to avoid overflow
        let addr = base.wrapping_add((i as u32).wrapping_mul(4));
        
        // Fetch the word
        let word = match fetch_word(addr) {
            Some(w) => w,
            None => return false,
        };
        
        // Store the word
        if !store(i, word) {
            return false;
        }
        
        // Check for terminator
        if word == 0 {
            return true;
        }
    }

    // Step 3: Exhausted slots without finding terminator
    false
}
