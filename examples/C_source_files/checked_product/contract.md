Expose this function at the root of the standalone Rust program.

```rust
pub fn checked_product(a: i32, b: i32) -> Option<i32>
```

Return `Some(a * b)` when the product is representable as `i32`, and `None`
when it overflows. Use checked multiplication so no intermediate value
wraps. Keep the same function in the program and in the proof.

Read two integers from stdin. Print the product on its own line when it fits,
print `overflow` when it does not, and print `invalid` for rejected input.
The C reference computes in a 64-bit intermediate so its range check never
invokes undefined behavior.

The proof checks every `i32` pair and compares the result with `checked_mul`.
The verifier supplies the proof harness.
