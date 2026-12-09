# Translation Brief: `cpuid`

## 1. Purpose and C Behavior to Preserve

In xv6 the C `cpuid()` function computes the index of the current CPU within the `cpus` array. It does so by subtracting the base address of the array from the current CPU's address and dividing by the stride (element size). The result is the integer index. The computation uses pointer arithmetic with unsigned semantics (C unsigned integer division = truncation toward zero).

Preconditions guaranteed by the caller:
- `current >= base` (unsigned comparison)
- `stride != 0`
- `(current - base)` is a multiple of `stride` (aligned offset)

The caller (kernel code that invokes `cpuid`) holds interrupts disabled, so no other CPU can modify the array concurrently during the call.

## 2. Rust Signature

```rust
pub fn cpuid(current: u32, base: u32, stride: u32) -> i32 {
    // body deferred to second pass
}
```

## 3. Control-Flow Steps

| Step | Description |
|------|-------------|
| 1 | Compute the unsigned byte offset: `offset = current.wrapping_sub(base)`. Because the precondition guarantees `current >= base`, this is mathematically `current - base` with no underflow. Use `wrapping_sub` to avoid debug-assert panics in case preconditions are ever violated during testing; the contract states the value is valid. |
| 2 | Divide by stride using unsigned division: `index = offset / stride`. C unsigned integer division truncates toward zero (floor for non-negative values), which matches Rust's `/` on unsigned integers. |
| 3 | Widen the `u32` result to `i32` via a bitwise cast (`as i32`). The C contract guarantees the array is small (NCPUS is tiny), so the value fits in a signed 32-bit integer. No overflow is possible with a valid stride and offset. |
| 4 | Return the `i32` value. |

## 4. Integer Widths and Overflow Rules

| Quantity | Type | Notes |
|----------|------|-------|
| `current` | `u32` | Kernel virtual address (32-bit) |
| `base` | `u32` | Base address of `cpus[]` array |
| `stride` | `u32` | `sizeof(struct cpu)` — nonzero |
| intermediate offset | `u32` | `current - base`, guaranteed non-negative |
| division result | `u32` | Always fits in `i32` because NCPUS ≤ 32 in xv6 |
| return type | `i32` | C returns `int` (32-bit signed) |

## 5. Bounds and Ownership Rules

- **No ownership transfer.** All arguments are plain integers (no pointers, no heap allocation).
- **No bounds checking required.** The function relies entirely on caller-supplied preconditions. Rust will not insert panicking arithmetic for `u32 / u32` (division by zero panics at runtime; the contract guarantees `stride != 0`).
- **No unsafe block needed.** The function body is entirely safe Rust.

## 6. Edge Cases to Verify in Testing

| Case | Expectation |
|------|-------------|
| `current == base`, `stride == 1` | Returns `0` |
| `stride` larger than 1, offset exact multiple | Returns correct index |
| Maximum NCPUS (e.g., index 7) | Fits in `i32`, no sign issue |
| `stride` equal to `current - base` (index 1 case) | Returns `1` |
| `current` and `base` near `u32::MAX` boundary | `wrapping_sub` still yields correct non-negative value because `current >= base` |

## 7. Responsibility Split

| Responsibility | Layer |
|----------------|-------|
| Ensure interrupts are disabled before calling | Kernel caller (xv6 adapter / `scheduler()` etc.) |
| Provide correct `current` pointer as `u32` | Kernel caller (`mycpu()` → cast `*const Cpu` to `u32`) |
| Compute offset, divide, widen, return | **This function** |
| Guarantee `stride != 0` | Compile-time invariant (`stride` is `sizeof(Cpu)`) |

The generated Rust function is pure computation; it does not acquire locks, disable interrupts, or touch memory. All such responsibilities remain in the kernel adapter that invokes it.

## 8. Typed Skeleton (Body Deferred)

```rust
/// Computes the index of `current` within an array whose base address is
/// `base` and whose element stride is `stride`.
///
/// # Preconditions (enforced by caller)
/// - `current >= base` (unsigned)
/// - `stride != 0`
/// - `(current - base) % stride == 0`
///
/// # Panics
/// - Will panic on division by zero if `stride == 0` (contract violation).
#[inline]
pub fn cpuid(current: u32, base: u32, stride: u32) -> i32 {
    // Step 1: unsigned offset
    // Step 2: unsigned division by stride
    // Step 3: cast u32 → i32
    // Step 4: return
    todo!()
}
```

---

**End of brief.** In the second request, supply this brief alongside any C source excerpts and produce the completed function body implementing steps 1–4 above.
