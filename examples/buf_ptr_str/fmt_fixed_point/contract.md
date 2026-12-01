# fmt_fixed_point

Format-string type mismatch. `%d` expects an `int`, but the value passed is a `double`.

Expose this helper at crate root and call it from `main`.

```rust
pub fn fmt_fixed_point(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

Both repaired modes represent the reading `value / 4.0` as its exact hundredths, `value * 25`.
Use an integer helper for exact hundredths and a typed floating-point formatter in `main`.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Convert the returned hundredths to `f64`, divide by 100.0, then print with exactly two decimal places and a newline using `{:.2}`.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
