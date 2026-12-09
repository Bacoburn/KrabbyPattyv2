pub fn uva2ka(entry: u32) -> Option<u32> {
    if (entry & 0x005) != 0x005 {
        return None;
    }
    Some(entry & 0xFFFFF000)
}
