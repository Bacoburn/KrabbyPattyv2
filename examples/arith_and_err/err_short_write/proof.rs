#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

use candidate::Error;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Ok(value.abs() + 1),
        (-99..=99, 1) => Err(Error::ShortWrite),
        _ => Err(Error::InvalidInput),
    };
    assert_eq!(candidate::err_short_write(value, mode), expected);
}
