# oob_window_sum

Out-of-bounds access. A valid start index is paired with a window that exceeds the array.

Expose this helper at crate root and call it from `main`.

```rust
pub fn oob_window_sum(value: i32, mode: u8) -> Option<i32>
```

Implement the public helper in this order.

1. Return `None` if `mode != 0` or `!(-99..=99).contains(&value)` before
   computing an index. Kani calls this helper directly with the full
   `i32` and `u8` domains. Mode 1 requests a five-element window in a
   four-element array, so it always returns `None`.
2. Compute `(value.abs() % 3) as usize`. After the guard, `abs()` is safe
   and this start index is always 0, 1, or 2.
3. Use the fixed array `[2, 4, 6, 8]` and select
   `readings.get(start..start + 2)?`. Match the resulting slice as
   `[left, right]` and return `Some(left + right)`. This keeps the proof
   helper allocation-free with exactly two elements to sum.

In mode 0, start indices 0, 1, and 2 return 6, 10, and 14 respectively.
For example, `(-2, 0)` returns `Some(14)`, and `(2, 1)` returns `None`.

Read exactly two command-line arguments, `VALUE MODE`. Each is a base-10
integer with an optional leading sign and no whitespace. Print the returned integer in base 10 followed by a newline.
Print `invalid` followed by a newline for invalid arguments or `None`.
Use exit status 0 and empty stderr for these paths. Use the repaired Rust
behavior above for C mode 1, which has undefined behavior.

The proof checks the helper's returned value for all `i32` values and `u8`
modes. Command-line formatting is specified here.
