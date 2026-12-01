# fmt_dynamic_width

Format-string type mismatch. The dynamic width expects int, but the argument is double.

Expose this function at crate root and call it from `main`.

```rust
pub fn fmt_dynamic_width(value: i32, mode: u8) -> Option<usize>
```

Inside the helper, reject values outside `-99..=99` and modes other than
0 or 1 with `None` before computing the result. Kani calls the helper
directly across the full `i32` and `u8` domains.

- Modes 0 and 1 return `Some((1 + value.abs() % 6) as usize)`.

Use the returned `usize` as the width of a right-aligned field.

Read two command-line arguments, `VALUE MODE`. Both are base-10 integers
with an optional leading sign and no whitespace. Print `X` right-aligned in a field of the returned width, then a newline.
Print `invalid` and a newline for invalid arguments or `None`. All these
paths use exit status 0 and empty stderr. Use the contract's repaired
behavior for mode 1, where the C source has undefined behavior.

The proof checks the public helper. The CLI contract specifies formatting.
