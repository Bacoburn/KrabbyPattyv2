# null_nested_field

Null pointer dereference. An existing session is treated as proof that its optional settings are present.

Expose this helper at crate root and call it from `main`.

```rust
pub fn null_nested_field(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

Mode 0 applies the settings' adjustment of -4 and returns `value - 4`. Mode 1 omits the settings and returns `None`.
Give the session an optional settings field and handle the absent case before applying the adjustment.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the returned integer in base 10 followed by a newline.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
