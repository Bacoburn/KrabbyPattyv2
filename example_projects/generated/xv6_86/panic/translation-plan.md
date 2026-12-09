# Translation Brief: xv6 `panic` — C-to-Rust

## 1. Purpose

Translate the xv6 `panic` kernel function from C to Rust. The function prints an emergency message, captures the ten-word caller stack trace, prints all ten program counters (including zero-fill entries), freezes the console, and returns to C which halts indefinitely.

## 2. Control-flow steps

| # | Action | Notes |
|---|--------|-------|
| 1 | Disable interrupts | Delegate to kernel-provided closure |
| 2 | Disable console locking | Prevent deadlock on panic path |
| 3 | Print panic message | Delegate to kernel-provided closure |
| 4 | Capture 10-word caller stack | Closure returns `[u32; 10]` |
| 5 | Print each of the 10 PCs in order | Indices 0–9, no filtering of zeros |
| 6 | Freeze console output | Prevent further output |
| 7 | Return | C caller halts indefinitely |

## 3. Rust signature (public API)

```rust
pub fn panic(
    disable_interrupts: impl FnOnce(),
    disable_console_locking: impl FnOnce(),
    print_message: impl FnOnce(),
    capture_stack: impl FnOnce() -> [u32; 10],
    print_pc: impl FnMut(u32),
    freeze_console: impl FnOnce(),
)
```

## 4. Integer widths

| Value | Width | Signedness | Notes |
|-------|-------|------------|-------|
| Stack word (PC entry) | 32-bit | Unsigned | `u32` — matches xv6 `uint` / kernel page-size word |
| Number of stack entries | 10 | — | Compile-time constant; encoded in array type |

## 5. Bounds and ownership rules

* The captured stack is a fixed-size `[u32; 10]` value-type array. No heap allocation. No bounds checking needed at runtime if iteration uses `for entry in stack` or a fixed-range loop.
* `print_pc` is `FnMut` because it may accumulate state (e.g., line counter) across calls. All other closures are `FnOnce`.
* Ownership: the `[u32; 10]` returned by `capture_stack` is owned by the function body; it is consumed by iterating over it.
* No data crosses an FFI boundary in this function beyond what C passes; the C adapter provides all side-effecting closures.

## 6. C behavior to preserve

* The C `panic` calls `printf` for the message, then uses inline asm / frame-pointer walking to capture 10 words from the caller's stack, printing each as `%{x[16]}` including zeros. It then calls `console_freeze()` (or equivalent) and enters an infinite loop.
* The Rust function must not introduce any early return, panic itself, or drop guards that could unwind. The caller (C) is responsible for the infinite halt loop; this Rust function simply returns normally.

## 7. Edge cases to check

| Case | Expected behavior |
|------|-------------------|
| Zero entries in captured stack | Printed normally; not filtered |
| Fewer than 10 valid frames | Remaining words are whatever the stack contained (likely zeros); all 10 printed |
| Interrupts already disabled before call | Calling `disable_interrupts` is idempotent or harmless |
| Console lock already held | `disable_console_locking` must not deadlock |
| `capture_stack` called after interrupts disabled | Must still walk frame pointers correctly (no page fault risk assumed) |

## 8. Responsibility split

| Responsibility | Owner |
|----------------|-------|
| Disable interrupts (CLI / `hlt`-guard) | Kernel adapter (C or Rust unsafe layer) |
| Disable console locking | Kernel adapter |
| Print formatted panic message | Kernel adapter |
| Walk frame pointers to capture 10 stack words | Kernel adapter (inline asm or architecture-specific) |
| Print each PC in hex | Kernel adapter (closures) |
| Freeze console | Kernel adapter |
| Halt indefinitely (e.g., `while(true) { cli(); }`) | C caller after this function returns |
| Orchestration order (call sequence above) | **This Rust function** |

## 9. Typed skeleton (body left for second pass)

```rust
#![no_std]

/// Kernel panic handler.
///
/// Orchestrates: disable interrupts → disable console lock → print message
/// → capture 10 caller PCs → print all 10 (including zeros) → freeze console.
/// Returns to C which halts indefinitely.
pub fn panic(
    disable_interrupts: impl FnOnce(),
    disable_console_locking: impl FnOnce(),
    print_message: impl FnOnce(),
    capture_stack: impl FnOnce() -> [u32; 10],
    print_pc: impl FnMut(u32),
    freeze_console: impl FnOnce(),
) {
    // Step 1: Disable interrupts
    // Step 2: Disable console locking
    // Step 3: Print the panic message
    // Step 4: Capture the 10-word caller stack
    // Step 5: Print all 10 PCs in order (indices 0..10)
    // Step 6: Freeze console output
    // (return to C)

    unimplemented!() // body to be written in second pass
}
```

---

This skeleton and brief constitute the complete contract. The second pass should fill in the six steps in order, using no unsafe code within this function (all unsafe boundary-crossing is delegated to the closures provided by the kernel adapter layer).
