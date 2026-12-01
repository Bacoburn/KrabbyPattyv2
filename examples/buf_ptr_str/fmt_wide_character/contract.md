# fmt_wide_character

Format-string type mismatch. `%ls` expects a pointer to wide characters, but the argument is one wide character.

Expose this function at crate root and call it from `main`.

```rust
pub fn fmt_wide_character(value: i32, mode: u8) -> Option<u8>
```

Inside the helper, reject values outside `-99..=99` and modes other than
0 or 1 with `None` before computing the result. Kani calls the helper
directly across the full `i32` and `u8` domains.

- Modes 0 and 1 return `Some(b'a' + (value.abs() % 26) as u8)`.

Return the ASCII byte and convert it with `char::from` when printing.

Read two command-line arguments, `VALUE MODE`. Both are base-10 integers
with an optional leading sign and no whitespace. Print the returned byte as one ASCII character and a newline.
Print `invalid` and a newline for invalid arguments or `None`. All these
paths use exit status 0 and empty stderr. Use the contract's repaired
behavior for mode 1, where the C source has undefined behavior.

The proof checks the public helper. The CLI contract specifies formatting.
