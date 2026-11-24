#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
#[kani::unwind(34)]
fn verify() {
    let values: [i32; 32] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= values.len());
    let mut expected = 0_i64;
    for i in 0..len {
        expected += i64::from(values[i]);
    }
    assert_eq!(candidate::chunk_sum(&values[..len]), expected);
}
