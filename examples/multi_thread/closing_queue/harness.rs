use crate::candidate::compute;

pub const WORKERS: usize = 2;
pub const INPUTS: &[u8] = &[0, 1, 3];

pub fn verify(input: u8) {
    let n = i64::from(input);
    let expected = vec![n, n * (n + 1) / 2];
    assert_eq!(
        compute(input),
        expected,
        "closing_queue result for input {input}"
    );
}
