pub fn cmostime(
    mut read: impl FnMut(u32) -> u32,
    mut snapshot: impl FnMut() -> [u32; 6],
) -> [u32; 6] {
    let bcd_active: bool = { read(0x0000_000Bu32) & 0x0000_0004u32 } == 0;

    let snap2 = loop {
        let snap1 = snapshot();

        let status_a = read(0x0000_000Au32);
        if status_a & 0x0000_0080u32 != 0 {
            continue;
        }

        let s2 = snapshot();
        if snap1 == s2 {
            break s2;
        }
    };

    let mut result = if bcd_active {
        let mut arr = [0u32; 6];
        let mut i = 0;
        while i < 6 {
            arr[i] = ((snap2[i] >> 4) * 10) + (snap2[i] & 0x0f);
            i += 1;
        }
        arr
    } else {
        snap2
    };

    result[5] += 2000;
    result
}
