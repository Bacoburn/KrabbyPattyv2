pub fn ioapicinit(version: u32, mut write: impl FnMut(u32, u32)) {
    let max_irq = ((version >> 16) & 0xFF) as u8;
    
    for irq in 0..=max_irq {
        let irq_u32 = irq as u32;
        let addr_low = 0x10u32 + 2 * irq_u32;
        let data_low = 0x10000u32 | (32u32 + irq_u32);
        write(addr_low, data_low);
        
        let addr_high = 0x11u32 + 2 * irq_u32;
        write(addr_high, 0u32);
    }
}
