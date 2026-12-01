# div_min_wide_quotient

Invalid division. Converting a quotient to a wider type after a narrow division is too late.

Expose this interface at crate root and call the helper from `main`.

```rust
pub fn div_min_wide_quotient(value: i32, mode: u8) -> Option<i64>
```

Inside the helper, return `None` for any value outside `-99..=99`
or mode other than 0 or 1. Apply the guard before computing the result.
Kani calls this function directly across the full `i32` and `u8` domains.

- Mode 0 returns `Some(i64::from(value) / 2)`.
- Mode 1 returns `Some(2_147_483_648)`.

Widen the signed operands before dividing and return the `i64` quotient.

The C mode 1 path has undefined behavior. The Rust result above defines the repair.

Read exactly two arguments, `VALUE MODE`. Each is a base-10 integer with
an optional leading sign and no whitespace. Validate the argument count,
syntax, value range and supported mode in `main`. Print `invalid` and a
newline for malformed or out-of-range arguments. Print the returned integer and a newline for `Some`. For a valid argument
pair whose helper returns `None`, print `division error` and a newline.

All outputs go to stdout and use exit status 0 with empty stderr. The
proof checks the helper's returned value independently of the CLI.
