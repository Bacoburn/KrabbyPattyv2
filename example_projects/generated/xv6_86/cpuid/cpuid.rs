pub fn cpuid(current: u32, base: u32, stride: u32) -> i32 {
    let offset = current.wrapping_sub(base);
    (offset / stride) as i32
}
