# Translation Brief: `startothers` (xv6 `start.c`)

## Original C Reference

```c
void
startothers(void)
{
  extern char _binary_trampoline_bin_start[], _binary_trampoline_bin_size[];
  startothers_init8259();
  startothers_init_madt();
  for(uint16 i = 0; i < cpus.count; i++){
    if(mpcpu[i].apicid == bootcpu){
      continue;
    }
    startothers_prepareonecore(i);
    extern uint8 startothers_apicid();
    startothers_startcore(i, startothers_apicid(i), (uint64)trampoline_page);
    startothers_wait(smpcpu);
  }
}
```

## 1. Control-Flow Steps

1. **Call `copy_entry` once**, unconditionally — even when `count == 0`. This mirrors the C side-effect of setting up trampoline/entry binary copies before the loop.
2. **Iterate `i = 0..count`** (ascending). For each `i`:
   - **2a.** If `i == boot_cpu`, **skip** to the next index (no prepare, no start, no wait).
   - **2b.** Call `prepare(i)` → returns an `APIC ID` (`u8`). This mirrors `startothers_prepareonecore(i)` which fills in `mpcpu[i]` fields and reads the APIC ID from MADT.
   - **2c.** Call `start(apic_id, entry)` where `apic_id` is the value returned by `prepare`, and `entry` is the original physical entry address passed in. This mirrors `startothers_startcore` writing the IPI startup message and signalling the AP.
   - **2d.** Call `wait(i)` (the C version spins on `smpcpu` for the AP to signal it is ready). After `wait` returns, the next iteration may begin.
3. **Return** after the loop completes (or immediately if `count == 0`, after step 1).

## 2. Rust Signature and Integer Widths

```rust
pub fn startothers(
    count: usize,          // number of CPUs reported by MADT (C: uint16 but callers widen)
    boot_cpu: usize,       // index of the BSP (matches C mpconfig.bootcpu)
    entry: u32,            // physical address of kernel entry (C: uint64, truncated for 32-bit xv6)
    copy_entry: impl FnOnce(),              // one-shot trampoline copy
    prepare: impl FnMut(usize) -> u8,       // prepare CPU at index → APIC ID
    start: impl FnMut(u8, u32),              // IPI start: (APIC ID, entry address)
    wait: impl FnMut(usize),                  // wait for CPU at index to be ready
) { /* see skeleton below */ }
```

| Parameter | Width | Rationale |
|-----------|-------|-----------|
| `count` | `usize` | Loop bound; callers cast from the C `cpus.count` (`uint16`). |
| `boot_cpu` | `usize` | Index compared against loop variable `i`. |
| `entry` | `u32` | Physical VA on x86; xv6 is 32-bit, matches `uint64` truncated. Widen to `u64` if porting to x86-64. |
| `copy_entry` | `FnOnce()` | Consumed after first call; no repeated invocation possible. |
| `prepare` | `FnMut(usize) → u8` | Returns APIC ID (unsigned 8-bit, matches C `uint8`). |
| `start` | `FnMut(u8, u32)` | Takes APIC ID and entry address. |
| `wait` | `FnMut(usize)` | Takes the loop index (the C code actually passes `smpcpu` which is the just-prepared index). |

## 3. Bounds and Ownership Rules

- **`copy_entry` is `FnOnce`**: the function body must call it exactly once, before the loop. The Rust type system prevents calling it a second time. No ownership transfer beyond the function.
- **`prepare`, `start`, `wait` are `FnMut`**: mutable borrows captured by the function; each call may mutate captured state (e.g., incrementing a shared counter, as the C `smpcpu` variable does).
- **`count`**: unsigned, no negative values. If `count == 0` the loop body never executes but `copy_entry` is still called.
- **`boot_cpu`**: may be out of range of `0..count` (misconfigured MADT); in that case no index is skipped. The function must not panic or bounds-check `boot_cpu`.
- **`entry`**: opaque physical address. No dereference happens in this function; all address handling is delegated to the closures.

## 4. C Behavior to Preserve

| C behavior | How preserved |
|------------|---------------|
| Trampoline binary copied once before loop | `copy_entry()` called once, unconditionally, before the `for` loop |
| `continue` on boot CPU index | `if i == boot_cpu { continue; }` |
| Sequential AP bring-up (one at a time) | `wait` is called per-CPU before next iteration; enforced by loop structure |
| APIC ID read from MADT per-CPU | Delegated to `prepare(i) -> u8` |
| Entry address passed to each AP | `entry` is captured by `start` closure |
| No implicit synchronization across CPUs in this function | No locks, no atomics; all ordering is via `wait` |

## 5. Edge Cases to Verify

1. **`count == 0`**: `copy_entry` is called; loop does not run; function returns. No calls to `prepare`, `start`, or `wait`.
2. **`count == 1` and `boot_cpu == 0`**: `copy_entry` called; loop runs once, index 0 is skipped; function returns with no APs started.
3. **`boot_cpu >= count`**: No index matches; all CPUs in `0..count` are started normally (no skips).
4. **`boot_cpu` in middle of range**: Only that one index is skipped; all others proceed in order.
5. **Closure panics**: If `prepare`, `start`, or `wait` panics on index `k`, CPUs `0..k` have already been started and waited on; CPUs `k+1..count` are not started. This is acceptable (matches C undefined behavior on failure).
6. **`entry == 0`**: Passed through to `start`; no validation in this function.

## 6. Typed Skeleton (body left for second pass)

```rust
/// Translate xv6 `startothers()`: bring up application processors (APs)
/// one at a time after the BSP has initialized.
///
/// # Arguments
///
/// * `count`    — total number of CPUs known to the system (including BSP).
/// * `boot_cpu` — index of the BSP; this CPU is skipped during the loop.
/// * `entry`    — physical address each AP should jump to on wake.
/// * `copy_entry` — one-shot side effect to copy the trampoline/entry binary.
///                   Called exactly once, even if `count == 0`.
/// * `prepare`  — given a CPU index, prepare its state and return its APIC ID.
/// * `start`    — given an APIC ID and the physical entry address, signal the AP to begin execution.
/// * `wait`     — given a CPU index, block until the AP reports ready.
///
/// # Invariants
///
/// - `copy_entry` is called exactly once.
/// - For each `i` in `0..count` where `i != boot_cpu`, the sequence
///   `prepare(i)` → `start(apic_id, entry)` → `wait(i)` is executed
///   in order, one CPU at a time.
/// - No reordering or parallelism of the per-CPU triple.
pub fn startothers(
    count: usize,
    boot_cpu: usize,
    entry: u32,
    copy_entry: impl FnOnce(),
    prepare: impl FnMut(usize) -> u8,
    start: impl FnMut(u8, u32),
    wait: impl FnMut(usize),
) {
    // 1. Call copy_entry unconditionally (mirrors trampoline binary copy).
    //    BODY: invoke copy_entry() exactly once.

    // 2. Iterate over all CPU indices in ascending order.
    //    BODY: for i in 0..count { ... }

    // 2a. Skip the boot CPU.
    //    BODY: if i == boot_cpu { continue; }

    // 2b. Prepare CPU i and obtain its APIC ID.
    //    BODY: let apic_id = prepare(i);

    // 2c. Start the AP with the entry point.
    //    BODY: start(apic_id, entry);

    // 2d. Wait for AP i to be ready before proceeding.
    //    BODY: wait(i);

    // 3. Return (implicit).
}
```

## 7. Adapter Responsibilities vs. Generated Function

| Concern | Kernel adapter (caller) | Generated `startothers` |
|---------|------------------------|------------------------|
| Read `mpcpu[]`, MADT | Fills `prepare` closure | Calls `prepare` with index |
| IPI / INIT-SIPI-SIPI sequence | Fills `start` closure | Calls `start` with APIC ID + entry |
| Spin-wait on AP ready flag | Fills `wait` closure | Calls `wait` with index |
| Trampoline binary copy | Fills `copy_entry` closure | Calls `copy_entry` once |
| Loop structure & skip logic | — | **Owned by this function** |
| Ordering guarantee (one CPU at a time) | — | **Enforced by loop structure** |
| 8259 PIC init, MMIO mapping | Done before calling this fn | Not this function's concern |

## 8. Implementation Notes for Second Pass

- Use a simple `for i in 0..count` loop; no iterator adaptors needed.
- `copy_entry` is consumed on first use — the Rust type system guarantees single call.
- No unsafe code in this function; all raw pointer / MMIO work is behind the closures.
- Integer widths are exact: `u8` for APIC ID, `usize` for indices, `u32` for physical entry address. Do not silently widen `entry` to `u64` unless the target is x86-64.
