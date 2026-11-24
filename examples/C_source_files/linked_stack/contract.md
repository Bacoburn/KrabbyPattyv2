Expose the following Rust interface and use it in the standalone program.

```rust
pub fn stack_step(stack: &mut Vec<i32>, push: Option<i32>) -> Option<i32>
```

Some(value) pushes the value and returns None. None pops the most recently
pushed value, returning None if the stack is empty. Use this function
after parsing each command. The harness checks one operation over symbolic
stacks of length 0 through 4.
