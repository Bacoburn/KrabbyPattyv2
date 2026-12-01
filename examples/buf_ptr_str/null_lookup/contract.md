# null_lookup

Null pointer dereference. A record lookup yields a null pointer and the caller reads a field through it.

Expose this helper at crate root and call it from `main`.

```rust
pub fn null_lookup(value: i32, mode: u8) -> Option<i32>
```

Inside the helper, reject values outside `-99..=99` and modes other than
`0` or `1` with `None` before doing any computation. Kani calls the helper
directly with the full `i32` and `u8` domains.

Mode 0 returns the record's score `value + 6`. Mode 1 represents a missing record and returns `None`.
Represent the lookup as `Option<&Record>` and map the score out of a present record.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the returned integer in base 10 followed by a newline.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
