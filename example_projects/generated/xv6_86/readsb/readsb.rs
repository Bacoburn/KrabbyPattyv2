pub fn readsb(block: &[u8; 28]) -> [u32; 7] {
    [
        u32::from_le_bytes([block[0], block[1], block[2], block[3]]),
        u32::from_le_bytes([block[4], block[5], block[6], block[7]]),
        u32::from_le_bytes([block[8], block[9], block[10], block[11]]),
        u32::from_le_bytes([block[12], block[13], block[14], block[15]]),
        u32::from_le_bytes([block[16], block[17], block[18], block[19]]),
        u32::from_le_bytes([block[20], block[21], block[22], block[23]]),
        u32::from_le_bytes([block[24], block[25], block[26], block[27]]),
    ]
}
