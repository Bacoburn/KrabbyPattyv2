
#![forbid(unsafe_code)]

// The runner copies the generated Rust translation to candidate.rs.
#[path = "candidate.rs"]
mod candidate;

// Kani starts verification at this function.
#[kani::proof]
fn verify() {
    // Vary every byte and the slice length. Lengths 0 through 7 cover
    // short headers, exact headers, and a header with one trailing byte.
    let bytes: [u8; 7] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= bytes.len());

    // Calculate the expected result from the header format.
    let expected = if len >= 6 {
        Some((
            // Bytes 0 and 1 form the big-endian category.
            u16::from_be_bytes([bytes[0], bytes[1]]),
            // Bytes 2 through 5 form the little-endian sequence number.
            u32::from_le_bytes([bytes[2], bytes[3], bytes[4], bytes[5]]),
        ))
    } else {
        // A short input has no complete header.
        None
    };

    // Kani checks that the translated decoder agrees for every modeled slice.
    assert_eq!(candidate::decode_header(&bytes[..len]), expected);
}

