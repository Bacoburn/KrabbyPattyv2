use crate::candidate::compute;

pub const WORKERS: usize = 2;
pub const INPUTS: &[u8] = &[0, 2, 6];

pub fn verify(input: u8) {
    let n = i64::from(input);
    let expected = vec![if n >= 2 { 1 } else { -1 }];
    assert_eq!(
        compute(input),
        expected,
        "parallel_find result for input {input}"
    );
}
