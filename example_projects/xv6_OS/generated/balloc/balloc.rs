pub fn balloc<T>(
    total: u32,
    bits_per_page: u32,
    mut try_page: impl FnMut(u32, u32) -> Option<T>,
) -> Option<T> {
    if total == 0 {
        return None;
    }

    let mut base: u32 = 0;

    while base < total {
        let remaining = total - base;
        let valid = if bits_per_page <= remaining {
            bits_per_page
        } else {
            remaining
        };

        match try_page(base, valid) {
            Some(token) => return Some(token),
            None => base += valid,
        }
    }

    // Exhausted: return None; adapter must panic if desired
    None
}

pub fn balloc_find(bitmap: &[u8], valid_bits: u32) -> Option<u32> {
    if valid_bits == 0 {
        return None;
    }

    let max_bits = bitmap.len() as u32 * 8;
    if valid_bits > max_bits {
        return None;
    }

    let mut i: u32 = 0;
    while i < valid_bits {
        let byte_idx = (i / 8) as usize;
        let bit_idx = (i % 8) as u8;
        let mask = 1u8 << bit_idx;

        if (bitmap[byte_idx] & mask) == 0 {
            return Some(i);
        }

        i += 1;
    }

    None
}
