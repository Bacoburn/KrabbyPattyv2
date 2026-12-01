# err_truncated_label

Ignored error. snprintf reports truncation, but the caller reports the partial label length as success.

Expose this interface at crate root and call the helper from `main`.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    Truncated,
}

pub fn err_truncated_label(value: i32, mode: u8) -> Result<i32, Error>
```

Inside the helper, return `Err(Error::InvalidInput)` for any value outside `-99..=99`
or mode other than 0 or 1. Apply the guard before computing the result.
Kani calls this function directly across the full `i32` and `u8` domains.

- Mode 0 returns `Ok(3 + i32::from(value < 0) + if value.abs() >= 10 { 2 } else { 1 })`.
- Mode 1 returns `Err(Error::Truncated)`.

Count the logical label bytes, including the optional minus sign. The 8-byte buffer holds at most 7 payload bytes. Mode 1 exceeds that limit and returns `Error::Truncated`.

Read exactly two arguments, `VALUE MODE`. Each is a base-10 integer with
an optional leading sign and no whitespace. Validate the argument count,
syntax, value range and supported mode in `main`. Print `invalid` and a
newline for malformed or out-of-range arguments. Print the returned integer and a newline for `Ok`. Print `truncated`
for `Err(Error::Truncated)` and `invalid` for `Err(Error::InvalidInput)`, each
followed by a newline.

All outputs go to stdout and use exit status 0 with empty stderr. The
proof checks the helper's returned value independently of the CLI.
