Expose the following Rust interface and use it in the standalone program.

```rust
pub fn score_order(left: i32, left_order: usize, right: i32, right_order: usize) -> std::cmp::Ordering
```

Sort higher scores first. For equal scores, sort by ascending original
index. Use this helper as the comparison for sorting parsed records.
Handle all input values without subtraction overflow.
