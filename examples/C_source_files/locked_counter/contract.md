Expose the following Rust interface and use it in the standalone program.

```rust
pub fn increment_one(total: &mut u32)
```

Advance the value under a held mutex guard by exactly one. Have both
workers call this function for each increment while holding the guard. The
proof covers the reachable pre-increment totals 0 through 1999. Thread
scheduling is outside this proof.
