#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

use candidate::Error;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Ok(3),
        (-99..=99, 1) => Err(Error::MissingSeparator),
        _ => Err(Error::InvalidInput),
    };
    assert_eq!(candidate::err_missing_separator(value, mode), expected);
}
