use crate::candidate::compute;

pub const WORKERS: usize = 2;
pub const INPUTS: &[u8] = &[0, 1, 3];

pub fn verify(input: u8) {
    let n = i64::from(input);
    let expected = if n == 0 { vec![] } else { vec![7 - 2 * n, 5] };
    assert_eq!(
        compute(input),
        expected,
        "min_max_reduce result for input {input}"
    );
}
