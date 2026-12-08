pub fn argint(esp: u32, argument: i32) -> u32 {
    // Compute 4 * argument using signed wrapping multiplication
    let scale = 4_i32.wrapping_mul(argument);
    // Cast the signed result to u32 (preserves two's complement bits)
    let scale_u32 = scale as u32;
    // Add the base offset (4 for return PC) and esp, using wrapping arithmetic
    esp.wrapping_add(4_u32.wrapping_add(scale_u32))
}
