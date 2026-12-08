pub fn strncmp(
    count: usize,
    mut read: impl FnMut(usize) -> (u8, u8),
) -> i32 {
    if count == 0 {
        return 0;
    }

    for i in 0..count {
        let (left, right) = read(i);
        
        if left != right {
            return left as i32 - right as i32;
        }
        
        if left == 0 && right == 0 {
            return 0;
        }
    }
    
    0
}
