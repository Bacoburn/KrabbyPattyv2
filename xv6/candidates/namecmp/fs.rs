pub fn namecmp(left: &[u8; 14], right: &[u8; 14]) -> i32 {
    let mut i = 0;
    while i < 14 {
        let l = left[i];
        let r = right[i];
        if l != r {
            return i32::from(l) - i32::from(r);
        }
        if l == 0 && r == 0 {
            return 0;
        }
        i += 1;
    }
    0
}
