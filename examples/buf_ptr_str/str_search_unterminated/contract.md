# str_search_unterminated

Missing string terminator. A separator search runs out of stored bytes while looking for a match or a NUL.

Expose this helper at crate root and call it from `main`.

```rust
pub fn str_search_unterminated(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

Mode 0 finds a colon at byte index 1 and returns `Some(1)`. Mode 1 searches all four logical bytes, finds no colon, and returns `None`.
Search within the actual byte slice using `.iter().position()`, then convert a present index to `i32`.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the returned integer in base 10 followed by a newline.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
