**Translation Brief #1: `lapicstartap` (x86 APIC IPI Startup Sequence)**

1. **Goal**: Translate the C function `lapicstartap` into a safe, idiomatic Rust function with minimal unsafe code, preserving exact hardware timing and register semantics.

2. **Reference C behavior (implied by contract)**:
   - Program the Local APIC to issue a Startup IPI (SIPI) to a specific Application Processor (AP).
   - Uses memory-mapped APIC registers via a provided `write` callback.
   - Uses a provided `delay` callback (in microseconds, per xv6 tradition).
   - The warm reset vector is *already set* by C — ignore any prior vector setup.
   - All offsets are in bytes relative to the APIC base, but *only word (32-bit) register indexes* are used:  
     `196` = `0x0C4` (divide configuration register — **actually used as *INIT* IPI register** in xv6)  
     `192` = `0x0C0` (ICR low word)  
     xv6 uses these symbolic offsets, not full addresses; `lapicwrite(off, val)` writes to `lapic + off`.

3. **Exact register sequence (as specified)**:
   - `(196, u32::from(apic_id) << 24)` → *INIT IPI (deassert + level trigger)*  
     - `apic_id` is 8-bit unsigned → cast to `u32`, shift left 24 bits → broadcast field not used (only target APIC ID).
   - `(192, 0xc500)` → *INIT IPI (assert + level trigger)* — `0xc500` = `DeliveryMode::INIT | Level::Assert | TriggerMode::Level`
   - `delay(200)`
   - `(192, 0x8500)` → *INIT IPI (deassert)* — same flags but `Level::Deassert`
   - `delay(100)`
   - **Repeat twice**:
     - `(196, u32::from(apic_id) << 24)`
     - `(192, 0x600 | (address >> 12))`  
       `0x600` = `DeliveryMode::STARTUP`,  
       `(address >> 12)` = **physical page number** (AP’s entry point in 4 KiB pages)
     - `delay(200)`

4. **Parameter semantics**:
   - `apic_id: u8`  
     Unsigned APIC ID (hardware-assigned, 0–255). **No validation beyond range**, but caller must guarantee validity.
   - `address: u32`  
     Physical address of AP startup code. Must be 4 KiB-aligned (i.e., `address & 0xFFF == 0`).  
     *Implementation responsibility*: assert `address.is_aligned_to(4096)` (or at least document and verify) — xv6 assumes alignment.
   - `write: impl FnMut(u32, u32)`  
     Callback: `(register_offset_in_bytes: u32, value: u32)`. Offset is always 192 or 196 here.
   - `delay: impl FnMut(i32)`  
     Callback: delay in microseconds (`i32` for negative tolerance, but only positive values used).

5. **Ownership & bounds**:
   - No heap, no allocation. Pure callback-driven side-effect.
   - `write` and `delay` are `FnMut` — mutable capture OK, but no `Send`/`Sync` assumed.
   - `address` must be ≤ `0xFFFFF000` (top 16 MiB reserved, but in practice `u32` is enough).  
     xv6: AP startup code lives low in RAM (e.g., 0x1000), so assume caller ensures valid low-physical address.
   - No `unsafe` inside `lapicstartap` — all hardware writes occur *via* `write`, so the *adapter* (not this function) is unsafe.

6. **Edge cases & checks (to include in assertions)**:
   - `apic_id` must be in `[0, 255]` — already guaranteed by `u8`.
   - `address & 0xFFF != 0` → **panic or assert!**  
     (xv6 does *not* check; but Rust translation should fail fast.)
   - `delay` callbacks must not overflow — `i32` used as in original (xv6 uses `delay(i32)`).
   - No handling of ICR-BUSY bit — caller is responsible for ensuring previous IPIs are done.  
     (xv6 *does* poll the ICR-BUSY bit *in the C function*, but per spec above, sequence is given as-is, no polling. So omit.)

7. **Responsibility split**:
   - ✅ **Generated `lapicstartap` function**:
     - Executes the exact register sequence (6 writes + 5 delays, with double SIPI).
     - Validates alignment of `address`.
     - Converts `apic_id: u8` to `u32` and shifts.
   - ❌ **Not required in this function**:
     - Polling ICR-BUSY.
     - Enabling APIC or setting up structures (C adapter handles that).
     - Memory barriers (kernel uses `volatile` or MMIO write barriers in `write` callback if needed).

8. **Typed skeleton (Rust)**:
   ```rust
   pub fn lapicstartap(
       apic_id: u8,
       address: u32,
       mut write: impl FnMut(u32, u32),
       mut delay: impl FnMut(i32),
   ) {
       // Check alignment of startup vector (4 KiB page)
       debug_assert!(address % 4096 == 0, "AP startup address must be page-aligned");

       // INIT IPI sequence (step 1)
       write(196, u32::from(apic_id) << 24);
       write(192, 0xc500);
       delay(200);
       write(192, 0x8500);
       delay(100);

       // SIPI sequence — repeated twice
       for _ in 0..2 {
           write(196, u32::from(apic_id) << 24);
           write(192, 0x600 | (address >> 12));
           delay(200);
       }
   }
   ```

**Next step**: In a second request, provide the *adapter* (e.g., safe wrapper around raw MMIO writes + `udelay` delay) and ask to integrate with `lapicstartap`.
