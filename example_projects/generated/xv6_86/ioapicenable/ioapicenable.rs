pub fn ioapicenable(irq: u32, cpu: u32, mut write: impl FnMut(u32, u32)) {
    let register = 0x10 + 2 * irq;
    write(register, 32 + irq);
    write(register + 1, cpu << 24);
}
