use crate::candidate::compute;

pub const WORKERS: usize = 3;
pub const INPUTS: &[u8] = &[0, 1, 3];

pub fn verify(input: u8) {
    let n = i64::from(input);
    let expected = vec![n, n + 1, n + 2];
    assert_eq!(
        compute(input),
        expected,
        "ticket_dispenser result for input {input}"
    );
}
