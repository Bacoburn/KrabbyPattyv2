pub fn mappages(va: u32, size: u32) -> (u32, u32) {
    let first = va & !0xFFFu32;
    let last_va = va.wrapping_add(size).wrapping_sub(1);
    let last = last_va & !0xFFFu32;
    (first, last)
}
