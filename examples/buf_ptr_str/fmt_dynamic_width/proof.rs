#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0 | 1) => Some((1 + value.abs() % 6) as usize),
        _ => None,
    };
    assert_eq!(candidate::fmt_dynamic_width(value, mode), expected);
}
