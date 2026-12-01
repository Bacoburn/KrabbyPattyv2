# err_parse_trailing

Ignored error. strtol returns a numeric prefix, and the caller ignores the unconsumed character.

Expose this interface at crate root and call the helper from `main`.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    BadNumber,
}

pub fn err_parse_trailing(value: i32, mode: u8) -> Result<i32, Error>
```

Inside the helper, return `Err(Error::InvalidInput)` for any value outside `-99..=99`
or mode other than 0 or 1. Apply the guard before computing the result.
Kani calls this function directly across the full `i32` and `u8` domains.

- Mode 0 returns `Ok(value)`.
- Mode 1 returns `Err(Error::BadNumber)`.

Require the entire field to be a decimal integer. Mode 1 appends an invalid suffix and returns `Error::BadNumber`.

Read exactly two arguments, `VALUE MODE`. Each is a base-10 integer with
an optional leading sign and no whitespace. Validate the argument count,
syntax, value range and supported mode in `main`. Print `invalid` and a
newline for malformed or out-of-range arguments. Print the returned integer and a newline for `Ok`. Print `bad number`
for `Err(Error::BadNumber)` and `invalid` for `Err(Error::InvalidInput)`, each
followed by a newline.

All outputs go to stdout and use exit status 0 with empty stderr. The
proof checks the helper's returned value independently of the CLI.
