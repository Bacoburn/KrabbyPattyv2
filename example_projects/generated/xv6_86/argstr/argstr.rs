pub fn argstr(
    address: impl FnOnce() -> Option<i32>,
    fetch: impl FnOnce(u32) -> i32,
) -> i32 {
    match address() {
        Some(addr_i32) => {
            let addr_u32 = addr_i32 as u32;
            let val = fetch(addr_u32);
            // Return the result of fetch unchanged, per the contract: 
            // "pass the 32-bit bit pattern to fetch as u32 and return its result unchanged"
            val
        }
        None => -1,
    }
}
