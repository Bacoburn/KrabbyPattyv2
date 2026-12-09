pub fn mpconfig<T: Copy>(
    address: u32,
    header: impl FnOnce(u32) -> (T, bool, u8),
    checksum: impl FnOnce(T) -> u8,
) -> Option<T> {
    if address == 0 {
        return None;
    }

    let (token, sig_ok, version) = header(address);

    if !sig_ok {
        return None;
    }

    if version != 1 && version != 4 {
        return None;
    }

    if checksum(token) != 0 {
        return None;
    }

    Some(token)
}
