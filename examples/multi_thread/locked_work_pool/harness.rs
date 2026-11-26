use crate::candidate::compute;

pub const WORKERS: usize = 3;
pub const INPUTS: &[u8] = &[0, 1, 3];

pub fn verify(input: u8) {
    let n = i64::from(input);
    let expected = (0..n).map(|i| i * i).collect::<Vec<_>>();
    assert_eq!(
        compute(input),
        expected,
        "locked_work_pool result for input {input}"
    );
}
