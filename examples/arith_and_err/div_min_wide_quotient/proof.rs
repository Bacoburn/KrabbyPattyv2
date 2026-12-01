#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(i64::from(value) / 2),
        (-99..=99, 1) => Some(2_147_483_648),
        _ => None,
    };
    assert_eq!(candidate::div_min_wide_quotient(value, mode), expected);
}
