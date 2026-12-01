#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

use candidate::Error;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Ok(3 + i32::from(value < 0) + if value.abs() >= 10 { 2 } else { 1 }),
        (-99..=99, 1) => Err(Error::Truncated),
        _ => Err(Error::InvalidInput),
    };
    assert_eq!(candidate::err_truncated_label(value, mode), expected);
}
