# fmt_long_decimal

Format-string type mismatch. `%d` expects an `int`, but the value passed is a `long long`.

Expose this helper at crate root and call it from `main`.

```rust
pub fn fmt_long_decimal(value: i32, mode: u8) -> Option<i64>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

Both repaired modes return the wide decimal value `3_000_000_000 + i64::from(value)` as an `i64`.
Keep the wide value as `i64` through formatting and use Rust's typed display formatter.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the returned integer in base 10 followed by a newline.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
