pub fn idestart(
    block: u32,
    blocks: u32,
    sectors: u32,
    device: u32,
    dirty: bool,
) -> Result<[u8; 6], i32> {
    if block >= blocks {
        return Err(1);
    }
    if sectors > 7 {
        return Err(2);
    }

    let first_sector = block.wrapping_mul(sectors);

    let b0 = sectors as u8;
    let b1 = (first_sector & 0xFF) as u8;
    let b2 = ((first_sector >> 8) & 0xFF) as u8;
    let b3 = ((first_sector >> 16) & 0xFF) as u8;
    let b4 = 0xE0u8
        | (((device & 1) << 4) as u8)
        | ((first_sector >> 24) & 0x0F) as u8;

    let b5 = if sectors == 1 {
        if dirty { 0x30u8 } else { 0x20u8 }
    } else {
        if dirty { 0xC5u8 } else { 0xC4u8 }
    };

    Ok([b0, b1, b2, b3, b4, b5])
}
