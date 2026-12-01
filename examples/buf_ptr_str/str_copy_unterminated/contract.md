# str_copy_unterminated

Missing string terminator. A string copy keeps reading even though the fixed-size source has no terminator.

Expose this helper at crate root and call it from `main`.

```rust
pub fn str_copy_unterminated(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

Both modes copy the three logical bytes. Return the copied leading digit as an integer `abs(value) % 10`.
Copy the known byte length into an array or owned vector and read the leading digit by index.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the returned integer in base 10 followed by a newline.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
