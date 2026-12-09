pub fn mycpu(
    apic_id: i32,
    count: usize,
    mut cpu_apic: impl FnMut(usize) -> u8,
) -> Option<usize> {
    for i in 0..count {
        if cpu_apic(i) as i32 == apic_id {
            return Some(i);
        }
    }
    None
}
