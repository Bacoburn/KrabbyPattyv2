#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0 | 1) => Some(3_000_000_000 + i64::from(value)),
        _ => None,
    };
    assert_eq!(candidate::fmt_long_decimal(value, mode), expected);
}
