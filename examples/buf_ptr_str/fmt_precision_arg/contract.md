# fmt_precision_arg

Format-string type mismatch. The `*` in `%.*s` consumes an `int` precision, but the caller passes a `double`.

Expose this helper at crate root and call it from `main`.

```rust
pub fn fmt_precision_arg(value: i32, mode: u8) -> Option<usize>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

Both repaired modes return the length `abs(value) % 5` for a prefix of the ASCII string `rust`.
Use a `usize` for the prefix length and use it to take a checked slice of the ASCII string.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the returned length's prefix of `rust` followed by a newline. A length of 0 prints a blank line.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
