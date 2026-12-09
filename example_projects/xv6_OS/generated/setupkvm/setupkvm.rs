pub fn setupkvm(mappings: usize, mut map: impl FnMut(usize) -> bool) -> bool {
    if mappings == 0 {
        return true;
    }
    for i in 0..mappings {
        if !map(i) {
            return false;
        }
    }
    true
}
