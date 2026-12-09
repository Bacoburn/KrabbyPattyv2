pub fn mpsearch<T>(ebda_segment: u16, base_kib: u16,
                       mut probe: impl FnMut(u32, i32) -> Option<T>) -> Option<T> {
    let primary = if ebda_segment != 0 {
        Some(u32::from(ebda_segment) << 4)
    } else {
        u32::from(base_kib).checked_sub(1).map(|kib| kib * 1024)
    };
    primary.and_then(|address| probe(address, 1024)).or_else(|| probe(0xf0000, 0x10000))
}
