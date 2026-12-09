**Translation Brief #1: `ioapicinit`**

---

### **1. Goal**
Generate a safe Rust function `ioapicinit` that mimics the C behavior for initializing the I/O APIC, specifically the interrupt routing table entries (IREs). The function must:
- Accept the I/O APIC *version* register value as a `u32`.
- Accept a mutable closure `write: impl FnMut(u32, u32)` to perform register writes.
- Iterate over all IRQs up to the maximum supported (extracted from bits 16–23 of `version`).
- For each IRQ, call `write(addr, data)` twice:
  1. `addr = 0x10 + 2 * irq`, `data = 0x10000 | (32 + irq)`
  2. `addr = 0x11 + 2 * irq`, `data = 0x0`

---

### **2. Key C Behavior to Preserve**
- `version` is the raw value read from the I/O APIC *version* register.
- Highest interrupt input index = `(version >> 16) & 0xFF` (i.e., upper 8 bits of bits 16–23).
- The loop must be inclusive: `irq ∈ [0, max_irq]`.
- Order must be strictly ascending `irq` (0, 1, 2, …).
- `write` is a side-effecting callback simulating hardware register writes — *no additional validation* by the callee is required beyond what C does (C does *not* validate `irq` bounds beyond the loop logic).
- The *identification* register warning (e.g., version mismatch) is assumed handled in C *before* calling `ioapicinit`; this function assumes `version` is valid.

---

### **3. Contract & Safety Constraints**
| Item | Specification |
|------|---------------|
| **Input `version`** | `u32`, raw register value. Bitfields: `[23:16] = max IRQ index`. |
| **Input `write`** | `impl FnMut(u32, u32)` — mutable closure, called exactly twice per IRQ. |
| **Loop range** | `0..=max_irq`, where `max_irq = ((version >> 16) & 0xFF) as u8` (or cast). |
| **IRQ type** | Use `u8` internally for index (max 255), but `write` takes `u32`. |
| **Bounds check** | No explicit bounds check on `max_irq` in Rust — rely on C contract (C also doesn’t check). |
| **Integer widths** | All `u32` except loop index (`u8`), casts are explicit and safe. |
| **Ownership/borrow** | `write` mutably borrowed (handled by `impl FnMut`). No heap allocation. |
| **Edge cases** | • `max_irq == 0` → one iteration.<br>• `max_irq > 255` impossible (bits 16–23 give 8-bit field → max 255).<br>• `version & 0x00FF0000 == 0` → zero IRQs. |

> ⚠️ **Note**: In C, this is typically a direct loop over a `u8`. Rust must match the *exact* iteration and numeric behavior.

---

### **4. Responsibilities**
| Component | Responsibility |
|-----------|----------------|
| **Caller (`pub fn ioapicinit`)** | Extract `max_irq`, iterate, call `write` with correct `addr`/`data`. |
| **Generated function body** | Only loop logic + `write` calls. No I/O, no printing, no extra state. |
| **`write` closure** | Performs the actual register write (e.g., via MMIO or port I/O) — *not* part of this translation. |

---

### **5. Typed Skeleton (Rust)**
```rust
pub fn ioapicinit(version: u32, mut write: impl FnMut(u32, u32)) {
    // Extract max interrupt input index (bits 23:16 → 8-bit field)
    let max_irq: u8 = ((version >> 16) & 0xFF) as u8;

    // Iterate from 0 to max_irq inclusive
    for irq in 0..=max_irq {
        let irq_u32 = irq as u32;

        // First write: IRE low dword
        let addr_low = 0x10u32 + 2 * irq_u32;
        let data_low = 0x10000u32 | (32u32 + irq_u32);
        write(addr_low, data_low);

        // Second write: IRE high dword (masked to 0)
        let addr_high = 0x11u32 + 2 * irq_u32;
        write(addr_high, 0u32);
    }
}
```

> ✅ **Ready for second pass**: Fill in or adapt body while preserving *all* semantics above. Do *not* add extra checks (e.g., bounds on `max_irq`) unless required by Rust safety — but here, `u8` loop ensures no overflow.
