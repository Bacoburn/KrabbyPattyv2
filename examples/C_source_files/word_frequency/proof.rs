#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let byte: u8 = kani::any();
    let expected = match byte {
        b'A'..=b'Z' => Some(byte + (b'a' - b'A')),
        b'a'..=b'z' => Some(byte),
        _ => None,
    };
    assert_eq!(candidate::fold_word_byte(byte), expected);
}
