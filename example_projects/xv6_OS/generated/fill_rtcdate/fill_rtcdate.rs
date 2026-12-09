const RTC_REG_ADDRS: [u32; 6] = [0x00, 0x02, 0x04, 0x07, 0x08, 0x09];

pub fn fill_rtcdate(mut read: impl FnMut(u32) -> u32) -> [u32; 6] {
    let mut result = [0u32; 6];
    let mut i = 0;
    while i < 6 {
        result[i] = read(RTC_REG_ADDRS[i]);
        i += 1;
    }
    result
}
