#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

use candidate::Error;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Ok(value + 6),
        (-99..=99, 1) => Err(Error::BadSetting),
        _ => Err(Error::InvalidInput),
    };
    assert_eq!(candidate::err_invalid_setting(value, mode), expected);
}
