# conv_signed_comparison

Implicit conversion. The comparison converts a negative delta to an unsigned value.

Expose this interface at crate root and call the helper from `main`.

```rust
pub fn conv_signed_comparison(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, return `None` for any value outside `-99..=99`
or mode other than 0 or 1. Apply the guard before computing the result.
Kani calls this function directly across the full `i32` and `u8` domains.

- Mode 0 returns `Some(i32::from(value.abs() < 10))`.
- Mode 1 returns `Some(1)`.

Compare in a signed type that can represent both inputs. Return 1 when the mathematical delta is below 10, or 0 otherwise.

Read exactly two arguments, `VALUE MODE`. Each is a base-10 integer with
an optional leading sign and no whitespace. Validate the argument count,
syntax, value range and supported mode in `main`. Print `invalid` and a
newline for malformed or out-of-range arguments. Print the returned integer and a newline for `Some`. For a valid argument
pair whose helper returns `None`, print `invalid conversion` and a newline.

All outputs go to stdout and use exit status 0 with empty stderr. The
proof checks the helper's returned value independently of the CLI.
