use crate::candidate::compute;

pub const WORKERS: usize = 2;
pub const INPUTS: &[u8] = &[0, 1, 3];

pub fn verify(input: u8) {
    let n = i64::from(input);
    let expected = vec![2 * n];
    assert_eq!(
        compute(input),
        expected,
        "atomic_counter result for input {input}"
    );
}
