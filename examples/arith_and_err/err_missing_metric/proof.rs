#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

use candidate::Error;

#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    let mode: u8 = kani::any();
    let expected = match (value, mode) {
        (-99..=99, 0) => Ok(2 * value.abs() + 10),
        (-99..=99, 1) => Err(Error::MissingMetric),
        _ => Err(Error::InvalidInput),
    };
    assert_eq!(candidate::err_missing_metric(value, mode), expected);
}
