use crate::candidate::compute;

pub const WORKERS: usize = 2;
pub const INPUTS: &[u8] = &[0, 1, 3];

pub fn verify(input: u8) {
    let n = i64::from(input);
    let expected = (1..=n).collect::<Vec<_>>();
    assert_eq!(
        compute(input),
        expected,
        "bounded_fifo result for input {input}"
    );
}
