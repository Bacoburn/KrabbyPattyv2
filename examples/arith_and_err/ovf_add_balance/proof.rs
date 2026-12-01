#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Some(101 + value.abs()),
        _ => None,
    };
    assert_eq!(candidate::ovf_add_balance(value, mode), expected);
}
