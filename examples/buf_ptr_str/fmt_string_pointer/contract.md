# fmt_string_pointer

Format-string type mismatch. `%c` expects a promoted character value, but the argument is a pointer.

Expose this helper at crate root and call it from `main`.

```rust
pub fn fmt_string_pointer(value: i32, mode: u8) -> Option<bool>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

Both repaired modes return `Some(value < 0)` to select a label.
Select a Rust `&str` after receiving the Boolean result, then print it with typed display formatting.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print `low` for
`Some(true)` or `high` for `Some(false)`, followed by a newline.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
