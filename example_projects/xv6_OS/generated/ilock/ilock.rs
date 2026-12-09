use core::convert::TryInto;

pub fn ilock<T>(valid: bool, reload: impl FnOnce() -> T) -> Option<T> {
    if valid {
        None
    } else {
        Some(reload())
    }
}

pub fn decode_inode(record: &[u8; 64]) -> (i16, i16, i16, i16, u32, [u32; 13]) {
    let type_ = i16::from_le_bytes(record[0..2].try_into().unwrap());
    let major = i16::from_le_bytes(record[2..4].try_into().unwrap());
    let minor = i16::from_le_bytes(record[4..6].try_into().unwrap());
    let nlink = i16::from_le_bytes(record[6..8].try_into().unwrap());
    let size = u32::from_le_bytes(record[8..12].try_into().unwrap());
    
    let mut addrs = [0u32; 13];
    for i in 0..13 {
        let offset = 12 + i * 4;
        addrs[i] = u32::from_le_bytes(record[offset..offset+4].try_into().unwrap());
    }
    
    (type_, major, minor, nlink, size, addrs)
}
