# fmt_promoted_byte

Format-string type mismatch. The byte is promoted to `int` at a variadic call, while `%f` reads a `double`.

Expose this helper at crate root and call it from `main`.

```rust
pub fn fmt_promoted_byte(value: i32, mode: u8) -> Option<u8>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

Both repaired modes return the ASCII byte for `A` plus `abs(value) % 26`.
Keep the result as `u8` and convert it to a `char` for typed display formatting.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Convert the returned byte with `char::from` and print that single character and a newline.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
