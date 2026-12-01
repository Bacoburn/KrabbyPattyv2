#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0 | 1) => Some(0x1_0000_0000 + u64::from(value.unsigned_abs())),
        _ => None,
    };
    assert_eq!(candidate::fmt_hex_wide(value, mode), expected);
}
