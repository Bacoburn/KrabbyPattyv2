#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
#[kani::unwind(8)]
fn verify() {
    const SAMPLES: [i32; 6] = [10, 20, 30, 40, 50, 60];
    const LENGTH: i64 = SAMPLES.len() as i64;
    let start: i64 = kani::any();
    let count: i64 = kani::any();

    let expected = if (0..=LENGTH).contains(&start)
        && (0..=LENGTH).contains(&count)
        && start + count <= LENGTH
    {
        Some(&SAMPLES[start as usize..(start + count) as usize])
    } else {
        None
    };

    match (candidate::sample_window(start, count), expected) {
        (Some(actual), Some(expected)) => {
            assert!(
                actual.len() == expected.len(),
                "window has the wrong length"
            );
            for index in 0..expected.len() {
                assert!(
                    actual[index] == expected[index],
                    "window has the wrong sample"
                );
            }
        }
        (None, None) => {}
        _ => panic!("window differs from the range specification"),
    }
}
