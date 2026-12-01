# uaf_closed_session

Use-after-free. Invoke a callback with the context of a session that has closed.

Expose this function at the root of the standalone Rust program and call it from `main`.

```rust
pub fn uaf_closed_session(value: i32, mode: u8) -> Option<i32>
```

Accept values from `-99` through `99` and modes `0` and `1`. Return `None`
for any value or mode outside those ranges.

Mode 0 returns twice the input plus 1 through the callback. Mode 1 closes the session and returns `None`.
Model an open session with an owned value and a borrowed callback context, or an optional owned closure. Once it closes, the callback is unavailable.
Mode 1 in the C source has undefined behavior. Use the result above for the
repaired Rust mode.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the integer
on its own line for `Some`, or `invalid` on its own line for `None` or invalid
arguments. All these paths exit zero with empty stderr.

The proof compares the function result to the contract for all `i32` values
and `u8` modes.
