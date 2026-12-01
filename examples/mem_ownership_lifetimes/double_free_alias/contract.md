# double_free_alias

Double-free. Release the same heap allocation through both a pointer and its alias.

Expose this function at the root of the standalone Rust program and call it from `main`.

```rust
pub fn double_free_alias(value: i32, mode: u8) -> Option<i32>
```

Accept values from `-99` through `99` and modes `0` and `1`. Return `None`
for any value or mode outside those ranges.

Both modes return the input plus 10 and release the allocation once.
Give the allocation one owner and let views borrow it.
Mode 1 in the C source has undefined behavior. Use the result above for the
repaired Rust mode.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the integer
on its own line for `Some`, or `invalid` on its own line for `None` or invalid
arguments. All these paths exit zero with empty stderr.

The proof compares the function result to the contract for all `i32` values
and `u8` modes.
