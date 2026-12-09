pub fn namecmp(left: &[u8; 14], right: &[u8; 14]) -> i32 {
    for i in 0..14 {
        let l = left[i];
        let r = right[i];
        if l != r || l == 0 {
            return i32::from(l) - i32::from(r);
        }
    }
    0
}
