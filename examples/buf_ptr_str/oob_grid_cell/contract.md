# oob_grid_cell

Out-of-bounds access. A valid grid row is indexed with an out-of-range column.

Expose this helper at crate root and call it from `main`.

```rust
pub fn oob_grid_cell(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

In mode 0, use row `abs(value) % 2` and column `abs(value) % 3` in `[[10, 11, 12], [13, 14, 15]]`. Mode 1 selects column 3 and returns `None`.
Use checked indexing on the grid and again on the selected row.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the returned integer in base 10 followed by a newline.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
