# oob_length_copy

Out-of-bounds access. A copy length fits the source and exceeds the destination capacity.

Expose this helper at crate root and call it from `main`.

```rust
pub fn oob_length_copy(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

Mode 0 copies `value`, `value + 1`, and `value + 2` into a four-element destination and sums the copied elements. Mode 1 asks for five elements and returns `None`.
Take checked slices of both source and destination before using `.copy_from_slice()`.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the returned integer in base 10 followed by a newline.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
