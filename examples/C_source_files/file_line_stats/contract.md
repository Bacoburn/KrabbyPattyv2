Expose the following Rust interface and use it in the standalone program.

```rust
pub fn line_stats(bytes: &[u8]) -> (usize, usize)
```

Return the byte count and the number of logical lines. Each LF ends a line
and a nonempty final unterminated segment counts as one line. Call this
function on the file contents. The proof covers arbitrary byte slices of
lengths 0 through 8.
