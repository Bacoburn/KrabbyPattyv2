# fmt_hex_wide

Format-string type mismatch. `%x` expects unsigned int, but the argument is unsigned long long.

Expose this function at crate root and call it from `main`.

```rust
pub fn fmt_hex_wide(value: i32, mode: u8) -> Option<u64>
```

Inside the helper, reject values outside `-99..=99` and modes other than
0 or 1 with `None` before computing the result. Kani calls the helper
directly across the full `i32` and `u8` domains.

- Modes 0 and 1 return `Some(0x1_0000_0000 + u64::from(value.unsigned_abs()))`.

Keep the value as `u64` and use typed lower-hex formatting.

Read two command-line arguments, `VALUE MODE`. Both are base-10 integers
with an optional leading sign and no whitespace. Print 16 lowercase hexadecimal digits with leading zeros, followed by a newline.
Print `invalid` and a newline for invalid arguments or `None`. All these
paths use exit status 0 and empty stderr. Use the contract's repaired
behavior for mode 1, where the C source has undefined behavior.

The proof checks the public helper. The CLI contract specifies formatting.
