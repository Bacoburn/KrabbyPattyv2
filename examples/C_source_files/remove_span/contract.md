Expose the following Rust interface and use it in the standalone program.

```rust
pub fn span_end(len: usize, start: usize, count: usize) -> Option<usize>
```

Return the exclusive end of a valid span, including an empty span at the end.
Return None for an invalid range or overflow. Call this helper before draining
the validated byte range from the text. Kani checks the range calculation for
all lengths, offsets, and counts.
