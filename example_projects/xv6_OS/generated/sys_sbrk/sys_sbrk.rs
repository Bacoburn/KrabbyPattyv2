pub fn sys_sbrk(
    delta: impl FnOnce() -> Option<i32>,
    current: impl FnOnce() -> u32,
    resize: impl FnOnce(i32) -> bool,
) -> i32 {
    // Step 1: Call delta() first; return -1 on None
    let delta = match delta() {
        None => return -1,
        Some(d) => d,
    };

    // Step 2: Call current() to get old break
    let old_break = current();

    // Step 3: Call resize with the unchanged delta
    if !resize(delta) {
        return -1;
    }

    // Step 4: Return old break as i32, preserving 32-bit bit pattern
    // Rust's u32 as i32 is defined as truncating to low 32 bits and reinterpreting,
    // matching C's (int32_t)(uint32_t) behavior per RFC 1623.
    old_break as i32
}
