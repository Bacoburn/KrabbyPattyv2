pub fn lapicstartap(
    apic_id: u8,
    address: u32,
    mut write: impl FnMut(u32, u32),
    mut delay: impl FnMut(i32),
) {
    // Verify the startup vector is 4 KiB page-aligned
    debug_assert!(address & 0xFFF == 0, "AP startup address must be page-aligned");

    // INIT IPI sequence (per spec: assert, delay, deassert, delay)
    write(196, u32::from(apic_id) << 24);
    write(192, 0xc500);
    delay(200);
    write(192, 0x8500);
    delay(100);

    // SIPI sequence repeated twice
    for _ in 0..2 {
        write(196, u32::from(apic_id) << 24);
        write(192, 0x600 | (address >> 12));
        delay(200);
    }
}
