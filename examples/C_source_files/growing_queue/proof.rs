#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
fn verify() {
    let case: u8 = kani::any();
    kani::assume(case < 4);
    let existing: i32 = kani::any();
    let value: i32 = kani::any();
    let (mut queue, len) = match case {
        0 => (Vec::new(), 0),
        1 => (vec![existing], 1),
        2 => {
            let mut nearly_full = Vec::from([existing; 32]);
            nearly_full.truncate(31);
            (nearly_full, 31)
        }
        _ => (Vec::from([existing; 32]), 32),
    };

    let appended = candidate::enqueue(&mut queue, value);
    assert_eq!(appended, len < 32);
    assert_eq!(queue.len(), len + usize::from(appended));
    if len > 0 {
        let index: usize = kani::any();
        kani::assume(index < len);
        assert_eq!(queue[index], existing);
    }
    if appended {
        assert_eq!(queue[len], value);
    }
}
