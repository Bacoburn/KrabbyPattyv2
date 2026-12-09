# Translation Brief: `mpenter`

## 1. Purpose and Context

The xv6 C function `mpenter()` is called on a non-boot CPU during multiprocessor initialization. It performs the final per-CPU setup before entering the common startup code (`mpentry`). In the C source it issues a page-table switch, initializes segments (GDT/TSS for AP), and initializes the local APIC, then falls through into assembly.

In Rust, "falling through into assembly" is replaced by invoking three callbacks that encapsulate those responsibilities.

## 2. Public Signature

```rust
pub fn mpenter(
    switch_page_table: impl FnOnce(),
    init_segments: impl FnOnce(),
    init_lapic: impl FnOnce(),
)
```

- **Return type:** `()` — no value returned.
- **Generics:** None beyond the three `impl FnOnce` bounds. No lifetimes are needed; nothing is borrowed or stored.

## 3. Parameter Semantics

| Parameter | Role | Who provides it |
|---|---|---|
| `switch_page_table` | Performs the per-CPU page-table base register write (CR3 / TBR) so this CPU runs on its own kernel page directory. | Kernel adapter layer that owns page-table setup. |
| `init_segments` | Sets up the GDT entries and TSS for this application processor (AP) so segment registers are correct on a non-BSP core. | Kernel adapter layer that owns descriptor tables. |
| `init_lapic` | Enables and configures the local APIC on this CPU (spam/spurious interrupt vector, timer divide). | Kernel adapter layer that owns I/O and interrupt routing. |

Each closure takes no arguments, returns nothing, and is expected to have no side effects beyond its stated role.

## 4. Control-Flow Steps

1. **Call `switch_page_table()`.** This must happen first because subsequent segment and APIC setup may rely on the correct page-table mapping being active.
2. **Call `init_segments()`.** After the page table is switched, segment registers (GS, FS, DS, ES, SS) and the TSS must be loaded.
3. **Call `init_lapic()`.** With segments and page tables correct, the local APIC can be enabled and its vectors configured. This is last because a misconfigured LAPIC could deliver interrupts before the CPU is fully prepared.

Each closure is consumed exactly once. The function does not store or duplicate any closure.

## 5. Ownership and Move Rules

- All three parameters are `impl FnOnce`, so each is consumed by value.
- The function calls each exactly once; no cloning, no re-invocation.
- Nothing is captured from the caller's environment by the function itself — it only drives the closures.
- No heap allocation, no `Box`, no `Rc`.

## 6. C Behavior Preserved

In the C source (`kernel/mp.c`), `mpenter()` does:

```c
switchkvm();          // page-table switch
segsetup();           // GDT/TSS for this AP
lapicinit();          // local APIC init
// fall through to mpentry (assembly)
```

The three callbacks map one-to-one to these three C calls. The assembly fall-through is not modeled here; the caller (kernel adapter) arranges for continuation after `mpenter` returns.

## 7. Edge Cases and Checks

- **Panics:** If any closure panics, the subsequent closures must *not* run. The default Rust unwinding behavior gives this for free (a panic unwinds out of `mpenter`). The kernel adapter must decide whether to catch or abort; that policy lives outside this function.
- **Idempotency:** The function must not be called twice on the same closure values (guaranteed by `FnOnce`).
- **Order is contract:** The caller must not assume a different ordering; this function enforces the sequence above.
- **No re-entrancy guarantees** are provided here — concurrency control (e.g., per-CPU locking) is the adapter's responsibility.

## 8. Typed Skeleton (second-pass body left for implementation)

```rust
/// Per-CPU multiprocessor startup entry point.
///
/// Drives three initialization callbacks in the required order:
/// 1. Page-table switch (so this CPU sees its own address space).
/// 2. Segment/TSS setup (so segment registers are valid on this AP).
/// 3. Local APIC initialization (so interrupts can be received).
///
/// After this function returns the caller (kernel adapter) is
/// responsible for continuing into the common entry path.
pub fn mpenter(
    switch_page_table: impl FnOnce(),
    init_segments: impl FnOnce(),
    init_lapic: impl FnOnce(),
) {
    // --- Step 1 ---
    // TODO(second pass): call switch_page_table()

    // --- Step 2 ---
    // TODO(second pass): call init_segments()

    // --- Step 3 ---
    // TODO(second pass): call init_lapic()
}
```

## 9. Implementation Constraint for the Second Pass

The body should consist of exactly three statements in the order shown, each invoking one closure. No additional logic, no conditionals, no loops. If the implementation cannot be written in three lines, the design is wrong.
