Expose this function at the root of the standalone Rust program.

```rust
pub fn checked_div_rem(a: i32, b: i32) -> Option<(i32, i32)>
```

Return `Some((a / b, a % b))` when both operations are defined for these
operands, and `None` for a zero divisor or for `i32::MIN / -1`, where the
quotient is not representable. Use checked division and checked remainder so
no intermediate value traps or wraps. Keep the same function in the program
and in the proof.

Read two integers from stdin. Print the quotient and remainder separated by
a space when both are defined, print `undefined` when they are not, and print
`invalid` for rejected input. Rust truncates toward zero, matching the C
reference, and the remainder has the sign of the dividend.

The proof checks every `i32` pair and compares the result with `checked_div`
and `checked_rem`. The verifier supplies the proof harness.
