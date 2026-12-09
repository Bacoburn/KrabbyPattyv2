# Translation Brief: `mpinit`

---

## 1. Function Contract

### 1.1 Signature and integer widths

```rust
pub fn mpinit(
    entries: &[u8],          // borrowed byte slice, immutable
    capacity: usize,           // max processors to record; 0 means no processors
    imcr_present: bool,       // whether the IIMCR register exists at this address
    mut record_cpu: impl FnMut(u8),
    mut record_ioapic: impl FnMut(u8),
    mask_external: impl FnOnce(),
) -> bool
```

All data bytes are `u8`.  No wider integer types appear in the parsing logic.

### 1.2 Return value semantics

| Return | Meaning |
|--------|---------|---------|
| `true` | Every record in the slice was a known type; callbacks were invoked as described; `mask_external` called iff `imcr_present`. |
| `false` | An unknown record type or a truncated (short) record was found. **No side-effect callbacks are invoked** for the invalid region; however callbacks *already invoked for earlier valid records before the error* have already taken effect. The C code returns 0 at that point. The generated function must match: once `false` is returned, do not call `mask_external`. |

### 1.3 What belongs to the kernel adapter vs. the generated function

| Responsibility | Layer |
|----------------|-------|
| Mapping the MP float pointer / BIOS e820 lookup | Adapter (not in this function) |
| Calling `record_cpu` with the actual hardware boot-CPU flag | Adapter supplies the closure |
| Writing the IMCR register to mask PIC interrupts | Adapter supplies `mask_external` |
| Walking the raw byte slice, parsing types, bounds-checking | **This generated function** |
| Counting CPUs against `capacity` | **This generated function** |

---

## 2. Control-Flow Steps

### Step 1 — Initialise cursor

Set a byte-index cursor `pos: usize = 0`. Maintain a local counter `cpus_seen: usize = 0`.

### Step 2 — Loop while `pos < entries.len()`

At the top of each iteration, determine the record type byte.

### Step 3 — Bounds check for type byte (offset 0)

If `pos >= entries.len()`, exit the loop (handled by the loop guard).

Read `rtype = entries[pos]`.

### Step 4 — Bounds check for the full record

Before inspecting `rtype`-specific fields, verify that enough bytes remain:

| Record type | Minimum remaining bytes | Check |
|-------------|----------------------|-------|
| 0 | 20 | `entries.len() - pos < 20` → return `false` |
| 1, 2, 3, 4 | 8 | `entries.len() - pos < 8` → return `false` |
| anything else | — | return `false` immediately (unknown type) |

The check must happen **before** reading any field bytes of that record.

### Step 5 — Dispatch on record type

#### Type 0 (Processor record, 20 bytes)

- Read `cpu_byte = entries[pos + 1]` (the "processor entry" byte at offset 1; bit 6 indicates whether the CPU is enabled per the MP spec, but we pass the raw byte).
- **If `cpus_seen < capacity`**: invoke `record_cpu(cpu_byte)` then increment `cpus_seen`.
- **If `cpus_seen >= capacity`**: discard the record (do **not** call `record_cpu`). Continue scanning.
- Advance `pos += 20`.

#### Type 1 (Bus record, 8 bytes)

- Skip entirely. Advance `pos += 8`.

#### Type 2 (I/O APIC record, 8 bytes)

- Read `ioapic_byte = entries[pos + 1]`.
- Invoke `record_ioapic(ioapic_byte)`.
- Advance `pos += 8`.

#### Types 3 and 4 (8-byte records)

- Skip entirely. Advance `pos += 8`.

#### Unknown type

- Return `false` immediately. Do not call `mask_external`.

### Step 6 — After the loop (all records valid)

- If `imcr_present` is `true`, call `mask_external()` exactly once.
- Return `true`.

---

## 3. Bounds and Ownership Rules

1. **`entries` is a borrowed slice** — no ownership is transferred; the caller retains the backing memory.
2. **No allocation** — the function does not allocate.
3. **Closure mutability** — `record_cpu` and `record_ioapic` are `FnMut` (called multiple times). `mask_external` is `FnOnce` (called at most once).
4. **No integer overflow concern** — `pos` and `cpus_seen` are `usize`; the slice length bounds `pos` implicitly.

---

## 4. Edge Cases to Verify in Tests

| # | Edge case | Expected behavior |
|---|-----------|-------------------|
| E1 | Empty slice (`entries.len() == 0`) | Return `true`; no callbacks called; `mask_external` called iff `imcr_present`. |
| E2 | Single valid type-0 record, `capacity == 0` | `record_cpu` never called; return `true`. |
| E3 | Two type-0 records, `capacity == 1` | `record_cpu` called exactly once (first enabled record encountered). |
| E4 | Short trailing record (e.g., 3 bytes of a type-2) | Return `false`; `mask_external` not called. |
| E5 | Unknown type byte (e.g., `0x05`) | Return `false` immediately; no further records parsed. |
| E6 | `imcr_present == false` | `mask_external` never called; return `true` if all records valid. |
| E7 | Mixed valid records in sequence (type 0, 1, 2, 3, 4) | All skipped/recorded correctly; return `true`. |
| E8 | First byte is an unknown type | Return `false` on first iteration; no callbacks invoked at all. |

---

## 5. Typed Skeleton

```rust
pub fn mpinit(
    entries: &[u8],
    capacity: usize,
    imcr_present: bool,
    mut record_cpu: impl FnMut(u8),
    mut record_ioapic: impl FnMut(u8),
    mask_external: impl FnOnce(),
) -> bool {
    let mut pos: usize = 0;
    let mut cpus_seen: usize = 0;

    while pos < entries.len() {
        // --- Step 3/4: determine type, bounds-check remaining length ---
        // (body left for implementation pass)

        let rtype = entries[pos]; // speculative; actual access guarded above

        match rtype {
            0 => {
                // Bounds: need 20 bytes
                // Read entries[pos + 1]
                // Conditionally call record_cpu
                // Advance pos by 20
            }
            1 | 3 | 4 => {
                // Bounds: need 8 bytes
                // Skip; advance pos by 8
            }
            2 => {
                // Bounds: need 8 bytes
                // Read entries[pos + 1]
                // Call record_ioapic
                // Advance pos by 8
            }
            _ => {
                // Unknown type — return false immediately
            }
        }
    }

    // Post-loop: conditional mask, then return true
    // (body left for implementation pass)

    true // placeholder
}
```

---

## 6. Invariants the Implementation Must Maintain

| Invariant | Rationale |
|-----------|-----------|
| Never read `entries[pos + k]` without first confirming `pos + k < entries.len()` | Prevents out-of-bounds access (mirrors C's implicit trust in the MP table layout). |
| Call `mask_external` **at most once**, and **only** if the full scan succeeds | `FnOnce` guarantees once; the early-return-false path must not reach it. |
| Call `record_cpu` exactly `min(enabled_cpu_records_seen, capacity)` times | Mirrors C's `ncpu < config.ncpu` guard. |
| Call `record_ioapic` for every type-2 record present | C unconditionally records each I/O APIC entry. |
| Return `false` on the **first** invalid record; do not continue scanning | Matches C's `return 0` on parse failure. |

---

## 7. Notes for the Implementation Pass

- Use checked arithmetic or explicit subtraction (`entries.len() - pos`) to avoid overflow; since `pos <= entries.len()` is maintained by the loop guard, `entries.len() - pos` is safe as a `usize` subtraction.
- The `match` arms for types 1, 3, 4 are identical in logic (bounds check + advance); consider a helper or combined arm.
- Do not introduce intermediate structures; the function should be a flat scan loop.
- The closure parameters are passed by value; no lifetime annotations are needed beyond the elided `'_'` on `entries`.
