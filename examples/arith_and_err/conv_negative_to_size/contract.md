# conv_negative_to_size

Implicit conversion. Converting -1 to size_t turns an invalid count into a large unsigned size.

Expose this interface at crate root and call the helper from `main`.

```rust
pub fn conv_negative_to_size(value: i32, mode: u8) -> Option<usize>
```

Inside the helper, return `None` for any value outside `-99..=99`
or mode other than 0 or 1. Apply the guard before computing the result.
Kani calls this function directly across the full `i32` and `u8` domains.

- Mode 0 returns `Some(value.abs() as usize)`.
- Mode 1 returns `None`.

Use `usize::try_from(count).ok()` before a count becomes a size.

Read exactly two arguments, `VALUE MODE`. Each is a base-10 integer with
an optional leading sign and no whitespace. Validate the argument count,
syntax, value range and supported mode in `main`. Print `invalid` and a
newline for malformed or out-of-range arguments. Print the returned integer and a newline for `Some`. For a valid argument
pair whose helper returns `None`, print `invalid conversion` and a newline.

All outputs go to stdout and use exit status 0 with empty stderr. The
proof checks the helper's returned value independently of the CLI.
