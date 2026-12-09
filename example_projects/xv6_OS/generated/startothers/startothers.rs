pub fn startothers(
    count: usize,
    boot_cpu: usize,
    entry: u32,
    copy_entry: impl FnOnce(),
    mut prepare: impl FnMut(usize) -> u8,
    mut start: impl FnMut(u8, u32),
    mut wait: impl FnMut(usize),
) {
    copy_entry();

    for i in 0..count {
        if i == boot_cpu {
            continue;
        }
        let apic_id = prepare(i);
        start(apic_id, entry);
        wait(i);
    }
}
