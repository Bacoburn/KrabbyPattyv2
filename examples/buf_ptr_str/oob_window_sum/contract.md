# oob_window_sum

Out-of-bounds access. A valid start index is paired with a window that exceeds the array.

Expose this helper at crate root and call it from `main`.

```rust
pub fn oob_window_sum(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

Mode 0 sums two elements of `[2, 4, 6, 8]` starting at `abs(value) % 3`. Mode 1 requests five elements and returns `None`.
Check the end index before slicing, then sum the elements in the checked slice.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the returned integer in base 10 followed by a newline.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
