pub fn printint(
    value: i32,
    base: u32,
    signed: bool,
    mut emit: impl FnMut(i32),
) {
    // Precondition: only base 10 and 16 are supported
    assert!(base == 10 || base == 16, "printint: unsupported base");

    // Compute magnitude as u32, handling i32::MIN safely
    let mag_u32: u32 = if signed && value < 0 {
        // Use wrapping_neg on i32 to avoid overflow on i32::MIN, then cast to u32
        value.wrapping_neg() as u32
    } else {
        value as u32
    };

    // Handle zero case first
    if mag_u32 == 0 {
        emit(b'0' as i32);
        return;
    }

    // Emit minus sign for negative signed values
    if signed && value < 0 {
        emit(b'-' as i32);
    }

    // Fixed-size buffer for digits (max digits: 10 for base10, 8 for base16, 12 is safe)
    let mut buf = [0u8; 12];
    let mut i = buf.len();

    // Extract digits in reverse order
    let mut remaining = mag_u32;
    while remaining > 0 {
        let digit = (remaining % base) as u8;
        i -= 1;
        buf[i] = if digit < 10 {
            b'0' + digit
        } else {
            b'a' + (digit - 10)
        };
        remaining /= base;
    }

    // Emit digits in correct order (most to least significant)
    for &byte in buf[i..].iter() {
        emit(byte as i32);
    }
}
