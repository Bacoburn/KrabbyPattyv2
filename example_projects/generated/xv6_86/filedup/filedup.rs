pub fn filedup(refs: i32) -> Option<i32> {
    if refs < 1 {
        return None;
    }
    refs.checked_add(1)
}
