# oob_write_index

Out-of-bounds access. An output index equals the length, leaving no slot to write.

Expose this helper at crate root and call it from `main`.

```rust
pub fn oob_write_index(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

Mode 0 replaces index 1 of `[2, 4, 6]` with the input and returns the sum `value + 8`. Mode 1 attempts to replace index 3 and returns `None`.
Select the element with `.get_mut(index)` before assigning to it.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the returned integer in base 10 followed by a newline.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
