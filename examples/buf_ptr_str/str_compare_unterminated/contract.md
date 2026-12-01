# str_compare_unterminated

Missing string terminator. A comparison reaches past a tag because all stored bytes match and there is no NUL.

Expose this helper at crate root and call it from `main`.

```rust
pub fn str_compare_unterminated(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

Mode 0 compares the two-byte tag `ID` against `ID` followed by a digit and returns 0. Mode 1 compares all three tag bytes against the three-byte key and returns the original input on a match.
Compare byte slices using both their lengths and payloads. The mode 1 tag equals the key.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the returned integer in base 10 followed by a newline.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
