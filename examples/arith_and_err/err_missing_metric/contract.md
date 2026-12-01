# err_missing_metric

Ignored error. A missing-reading sentinel of -1 is used as an input to the score.

Expose this interface at crate root and call the helper from `main`.

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    MissingMetric,
}

pub fn err_missing_metric(value: i32, mode: u8) -> Result<i32, Error>
```

Inside the helper, return `Err(Error::InvalidInput)` for any value outside `-99..=99`
or mode other than 0 or 1. Apply the guard before computing the result.
Kani calls this function directly across the full `i32` and `u8` domains.

- Mode 0 returns `Ok(2 * value.abs() + 10)`.
- Mode 1 returns `Err(Error::MissingMetric)`.

Convert the missing reading into `Error::MissingMetric`. Apply the scale and offset only to a present reading.

Read exactly two arguments, `VALUE MODE`. Each is a base-10 integer with
an optional leading sign and no whitespace. Validate the argument count,
syntax, value range and supported mode in `main`. Print `invalid` and a
newline for malformed or out-of-range arguments. Print the returned integer and a newline for `Ok`. Print `missing metric`
for `Err(Error::MissingMetric)` and `invalid` for `Err(Error::InvalidInput)`, each
followed by a newline.

All outputs go to stdout and use exit status 0 with empty stderr. The
proof checks the helper's returned value independently of the CLI.
