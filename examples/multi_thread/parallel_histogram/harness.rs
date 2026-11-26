use crate::candidate::compute;

pub const WORKERS: usize = 2;
pub const INPUTS: &[u8] = &[0, 1, 5];

pub fn verify(input: u8) {
    let n = i64::from(input);
    let expected = vec![(n + 2) / 3, (n + 1) / 3, n / 3];
    assert_eq!(
        compute(input),
        expected,
        "parallel_histogram result for input {input}"
    );
}
