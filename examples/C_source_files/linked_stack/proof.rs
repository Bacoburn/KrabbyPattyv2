#![forbid(unsafe_code)]

#[path = "candidate.rs"]
mod candidate;

#[kani::proof]
#[kani::unwind(7)]
fn verify() {
    let values: [i32; 4] = kani::any();
    let len: usize = kani::any();
    let operation: Option<i32> = kani::any();
    kani::assume(len <= values.len());
    let mut stack = values[..len].to_vec();
    let popped = candidate::stack_step(&mut stack, operation);
    if let Some(value) = operation {
        assert!(popped.is_none());
        assert_eq!(stack.len(), len + 1);
        assert_eq!(stack[len], value);
    } else if len > 0 {
        assert_eq!(popped, Some(values[len - 1]));
        assert_eq!(stack.len(), len - 1);
    } else {
        assert!(popped.is_none());
        assert!(stack.is_empty());
    }
    for i in 0..len.min(stack.len()) {
        assert_eq!(stack[i], values[i]);
    }
}
