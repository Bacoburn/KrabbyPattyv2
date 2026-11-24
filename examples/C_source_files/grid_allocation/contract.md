Expose the following Rust interface and use it in the standalone program.

```rust
pub fn grid_cell(rows: i64, columns: i64, row: i64, column: i64) -> Option<(usize, usize)>
```

Return the total cell count and one-based row-major value for positive
dimensions whose product is at most 64 and a valid zero-based coordinate.
Return None otherwise. Call this checked helper before printing.
