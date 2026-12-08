pub fn iupdate(
    kind: i16,
    major: i16,
    minor: i16,
    nlink: i16,
    size: u32,
    addresses: &[u32; 13],
) -> [u8; 64] {
    let mut buf = [0u8; 64];
    
    // kind: i16 at offset 0
    buf[0..2].copy_from_slice(&kind.to_le_bytes());
    
    // major: i16 at offset 2
    buf[2..4].copy_from_slice(&major.to_le_bytes());
    
    // minor: i16 at offset 4
    buf[4..6].copy_from_slice(&minor.to_le_bytes());
    
    // nlink: i16 at offset 6
    buf[6..8].copy_from_slice(&nlink.to_le_bytes());
    
    // size: u32 at offset 8
    buf[8..12].copy_from_slice(&size.to_le_bytes());
    
    // addresses: [u32; 13] at offset 12
    for (i, &addr) in addresses.iter().enumerate() {
        let offset = 12 + i * 4;
        buf[offset..offset + 4].copy_from_slice(&addr.to_le_bytes());
    }
    
    buf
}
