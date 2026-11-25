use crate::candidate::compute;

pub const WORKERS: usize = 2;
pub const INPUTS: &[u8] = &[0, 3];

pub fn verify(input: u8) {
    let n = i64::from(input);
    let expected = vec![2 * n + 1, 2 * n + 1];
    assert_eq!(
        compute(input),
        expected,
        "barrier_phases result for input {input}"
    );
}
