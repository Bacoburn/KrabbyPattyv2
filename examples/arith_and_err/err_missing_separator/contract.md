# err_missing_separator

Ignored error. A search miss yields -1, which the caller adds to one and publishes as byte offset 0.

Expose this interface at crate root and call the helper from `main`.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    MissingSeparator,
}

pub fn err_missing_separator(value: i32, mode: u8) -> Result<i32, Error>
```

Inside the helper, return `Err(Error::InvalidInput)` for any value outside `-99..=99`
or mode other than 0 or 1. Apply the guard before computing the result.
Kani calls this function directly across the full `i32` and `u8` domains.

- Mode 0 returns `Ok(3)`.
- Mode 1 returns `Err(Error::MissingSeparator)`.

Turn the search result into a valid offset or `Error::MissingSeparator` before adding one.

Read exactly two arguments, `VALUE MODE`. Each is a base-10 integer with
an optional leading sign and no whitespace. Validate the argument count,
syntax, value range and supported mode in `main`. Print `invalid` and a
newline for malformed or out-of-range arguments. Print the returned integer and a newline for `Ok`. Print `missing separator`
for `Err(Error::MissingSeparator)` and `invalid` for `Err(Error::InvalidInput)`, each
followed by a newline.

All outputs go to stdout and use exit status 0 with empty stderr. The
proof checks the helper's returned value independently of the CLI.
