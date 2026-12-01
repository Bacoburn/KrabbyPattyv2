# double_free_list_ends

Double-free. Free both ends of a list even when they refer to the same singleton node.

Expose this function at the root of the standalone Rust program and call it from `main`.

```rust
pub fn double_free_list_ends(value: i32, mode: u8) -> Option<i32>
```

Accept values from `-99` through `99` and modes `0` and `1`. Return `None`
for any value or mode outside those ranges.

Mode 0 returns the sum of two entries with values `value` and `value + 1`. Mode 1 returns the single entry's value.
Store the entries in one owning collection. Derive head and tail views from that collection.
Mode 1 in the C source has undefined behavior. Use the result above for the
repaired Rust mode.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the integer
on its own line for `Some`, or `invalid` on its own line for `None` or invalid
arguments. All these paths exit zero with empty stderr.

The proof compares the function result to the contract for all `i32` values
and `u8` modes.
