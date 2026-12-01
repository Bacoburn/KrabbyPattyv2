# ovf_shift_scale

Signed overflow. Left shifting a nonnegative signed value produces an unrepresentable result.

Expose this interface at crate root and call the helper from `main`.

```rust
pub fn ovf_shift_scale(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, return `None` for any value outside `-99..=99`
or mode other than 0 or 1. Apply the guard before computing the result.
Kani calls this function directly across the full `i32` and `u8` domains.

- Mode 0 returns `Some(2 * value.abs())`.
- Mode 1 returns `None`.

Use `checked_mul(2)` to check representability of the doubled value. Rust's `checked_shl(1)` checks the shift count.

The C mode 1 path has undefined behavior. The Rust result above defines the repair.

Read exactly two arguments, `VALUE MODE`. Each is a base-10 integer with
an optional leading sign and no whitespace. Validate the argument count,
syntax, value range and supported mode in `main`. Print `invalid` and a
newline for malformed or out-of-range arguments. Print the returned integer and a newline for `Some`. For a valid argument
pair whose helper returns `None`, print `overflow` and a newline.

All outputs go to stdout and use exit status 0 with empty stderr. The
proof checks the helper's returned value independently of the CLI.
