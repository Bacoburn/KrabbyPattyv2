/// Clear the user-access bit (bit 2, 0x004) in a page table entry.
/// All other bits (flags, physical address) are preserved.
pub fn clearpteu(entry: u32) -> u32 {
    entry & !0x004
}
