# Translation Brief: `getcallerpcs`

## 1. Overview

The C original walks a linked list of stack frames via the frame pointer chain, recording saved return PCs into a 10-element array. The Rust function receives the initial frame pointer as a `u32`, a `kernel_base` bound, and a closure that performs the trusted read from kernel memory. It returns a fixed-size array of 10 `u32` values.

---

## 2. Signature

```rust
pub fn getcallerpcs(
    frame: u32,
    kernel_base: u32,
    read: impl FnMut(u32) -> (u32, u32),
) -> [u32; 10]
```

| Parameter / Return | Type | Rationale |
|---|---|---|
| `frame` | `u32` | Initial value of `%ebp` (32-bit x86 address). |
| `kernel_base` | `u32` | Lower bound for a valid kernel frame pointer; frames below this are invalid. |
| `read` | `impl FnMut(u32) -> (u32, u32)` | Given a frame pointer, returns `(prev_frame, saved_pc)`. The closure encapsulates the trusted memory read the C code gets from the address space / `KORIG` / trap path. |
| return | `[u32; 10]` | Fixed-size array, zero-initialized; mirrors C `uint pcs[10]`. |

---

## 3. Control-Flow Steps

```
1  result = [0u32; 10]        // zero the output array
2  fp = frame                  // start at the supplied frame pointer
3  for i in 0..10              // at most 10 iterations
4      if fp == 0              → break
5      if fp < kernel_base     → break
6      if fp == u32::MAX       → break
7      (prev_fp, saved_pc) = read(fp)
8      result[i] = saved_pc
9      fp = prev_fp
10 end for
11 return result
```

### Step-by-step notes

| Step | C behavior preserved | Notes |
|---|---|---|
| 1 | `uint pcs[10]` is left zero-filled by the Rust array literal. C leaves it uninitialized, but the Rust contract says unused slots are zero; this is a deliberate strengthening. |
| 2 | `fp = *(uint*)frame` in C is replaced by the caller passing `frame` directly. The adapter/caller is responsible for the initial `*(uint*)frame` read before invoking this function, or `frame` is already the value of `%ebp`. |
| 4 | C checks `if(fp == 0)`. | Exact zero sentinel. |
| 5 | C checks `if(fp < KERNBASE)` (kernel base). | Unsigned comparison; `kernel_base` is the Rust equivalent of `KERNBASE`. |
| 6 | C does not explicitly check `u32::MAX`, but the spec requires it as an additional guard against a corrupted/wrapped frame pointer. This is a **new guard** vs. the original C. |
| 7 | `read(fp)` replaces two C dereferences: `*(uint**)fp` (prev frame) and `*(fp+4)` or equivalent layout-dependent read (saved PC). The closure handles the trusted read; this function must not dereference raw pointers. |
| 8 | `pcs[i] = saved_pc` | Stores the second field of the tuple. |
| 9 | `fp = prev_fp` | Advances to the previous frame pointer. |

---

## 4. Bounds & Ownership Rules

| Rule | Detail |
|---|---|
| No raw pointer arithmetic | All memory access is delegated to the `read` closure. The function itself never dereferences a pointer. |
| Frame-pointer validity gates | Three guards stop iteration: zero, below `kernel_base`, and `u32::MAX`. |
| Array is stack-allocated and returned by value | `[u32; 10]` is `Copy`; no heap allocation. |
| `read` is `FnMut` | Allows closures that capture mutable state (e.g., an error counter). The function does not require it to be called any specific number of times—the loop breaks early on invalid frames. |

---

## 5. Edge Cases to Verify

| # | Edge case | Expected behavior |
|---|---|---|
| E1 | `frame == 0` | Immediate break; returns `[0u32; 10]`. |
| E2 | `frame == u32::MAX` | Immediate break; returns `[0u32; 10]`. |
| E3 | `frame < kernel_base` | Immediate break; returns `[0u32; 10]`. |
| E4 | `frame` valid but `prev_fp` returned by `read` is 0 | One element filled, then break. |
| E5 | Chain has more than 10 frames | Only 10 slots filled; loop terminates at `i == 9`. |
| E6 | Chain has exactly 10 frames | All 10 slots filled; loop exhausts naturally. |
| E7 | `kernel_base == 0` | The `kernel_base` check becomes a no-op (any `fp >= 0` passes, which is all `u32`); only the zero and `u32::MAX` guards matter. |
| E8 | `read` panics or traps | Propagates; this function does not catch panics. |
| E9 | Non-monotonic frame chain (increases instead of decreases) | Not guarded against beyond the three validity checks. Behavior depends on whether the chain eventually hits a guard. |

---

## 6. Responsibility Split

| Responsibility | Kernel Adapter (caller side) | This function |
|---|---|---|
| Initial frame-pointer fetch (`%ebp` → `u32`) | Yes | No — receives `frame` as argument. |
| Trusted memory read of `(prev_fp, saved_pc)` | Provides via `read` closure | Calls `read` but does not implement it. |
| Loop termination logic | — | Yes |
| Output array zero-init | — | Yes |
| Validity checks (zero, base, MAX) | — | Yes |

---

## 7. Typed Skeleton (Body For Second Pass)

```rust
/// Walks a chain of x86 stack frames starting at `frame`, collecting up to 10
/// saved return PCs. Stops early on an invalid frame pointer (zero, below
/// `kernel_base`, or `u32::MAX`).
///
/// # Parameters
/// - `frame`:       Initial frame pointer (value of `%ebp`).
/// - `kernel_base`: Lower bound for a valid kernel-space frame pointer.
/// - `read`:        Closure that, given a frame pointer, returns
///                  `(previous_frame_pointer, saved_return_pc)`.
pub fn getcallerpcs(
    frame: u32,
    kernel_base: u32,
    read: impl FnMut(u32) -> (u32, u32),
) -> [u32; 10] {
    // === Step 1: zero-init output ===
    let mut result: [u32; 10] = [0u32; 10];

    // === Step 2: seed frame pointer ===
    let mut fp: u32 = frame;

    // === Step 3: iterate up to 10 frames ===
    for i in 0..10 {
        // === Steps 4-6: validity guards ===
        // TODO: break if fp == 0
        // TODO: break if fp < kernel_base
        // TODO: break if fp == u32::MAX

        // === Step 7: trusted read ===
        // TODO: let (prev_fp, saved_pc) = read(fp);

        // === Step 8: store PC ===
        // TODO: result[i] = saved_pc;

        // === Step 9: advance ===
        // TODO: fp = prev_fp;
    }

    // === Step 11: return ===
    result
}
```

The second pass fills in the five `TODO` sites following the control flow and guards described above.
