Expose the following Rust interface and use it in the standalone program.

```rust
pub fn chunk_sum(values: &[i32]) -> i64
```

Sum one worker's slice using a wide accumulator. Have each of the two
workers call this function on its chunk. The proof uses arbitrary i32
values and chunks of length 0 through 32. Thread scheduling is outside
this proof.
