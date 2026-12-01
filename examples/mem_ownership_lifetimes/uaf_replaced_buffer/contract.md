# uaf_replaced_buffer

Use-after-free. Keep a cursor into the previous allocation after replacing a buffer.

Expose this function at the root of the standalone Rust program and call it from `main`.

```rust
pub fn uaf_replaced_buffer(value: i32, mode: u8) -> Option<i32>
```

Accept values from `-99` through `99` and modes `0` and `1`. Return `None`
for any value or mode outside those ranges.

Both modes return the second element of the live buffer. It equals the input plus 4.
Keep a cursor as an index and resolve it against the current owned buffer.
Mode 1 in the C source has undefined behavior. Use the result above for the
repaired Rust mode.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the integer
on its own line for `Some`, or `invalid` on its own line for `None` or invalid
arguments. All these paths exit zero with empty stderr.

The proof compares the function result to the contract for all `i32` values
and `u8` modes.
