Expose the following Rust interface and use it in the standalone program.

```rust
pub fn update_flags(bits: u64, id: i32, add: bool) -> Option<u64>
```

Return `None` for IDs outside 0 through 63. Set or clear only the
specified bit and return the updated flags. Use this function for each
operation.
