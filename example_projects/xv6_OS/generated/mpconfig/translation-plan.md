# Translation Brief: `mpconfig` (xv6 `mpconfig`)

## 1. C Reference Behavior

In the xv6 LAPIC/MP initialization code, `mpconfig` locates the Multiprocessor Configuration Table (MPT) in firmware memory. The C logic is:

```
Read the 16-byte header at `addr`.
If addr == 0, return 0 (not found) immediately.
Check signature byte == MP_SIGNATURE (0xMP) and version == 1 or 4.
On failure, return 0.
Compute the 8-bit checksum over the entire header.
If checksum != 0, return 0.
On success, set *datap to addr+0x10 (the table pointer) and return addr.
```

The caller uses the returned address to locate the table; the output pointer (`*datap`) is set only on success.

---

## 2. Translation Contract

### 2.1 Signature

```rust
pub fn mpconfig<T: Copy>(
    address: u32,
    header: impl FnOnce(u32) -> (T, bool, u8),
    checksum: impl FnOnce(T) -> u8,
) -> Option<T>
```

| Parameter | Role | Handled by |
|-----------|------|------------|
| `address` | Physical address of the MP header (byte offset into firmware region) | Caller supplies; function must not dereference it directly |
| `header` | Callback that reads the 16-byte header starting at the given address. Returns `(token, signature_ok, version)` | **Kernel adapter** provides the closure; it owns MMIO / address-space mapping |
| `checksum` | Callback that computes the unsigned 8-bit sum-mod-256 over the token | **Kernel adapter** provides the closure; it knows the header layout |
| Return `Option<T>` | `None` = failure (addr 0, bad sig, bad version, bad checksum); `Some(token)` = success | **Generated function** controls the logic |

### 2.2 Integer widths

| Quantity | Width | Notes |
|----------|-------|-------|
| `address` | `u32` | x86 physical address (up to 4 GiB); never 64-bit in xv6 |
| `version` returned from `header` | `u8` | Low byte of the header's version field |
| `signature_ok` returned from `header` | `bool` | Adapter collapses the signature comparison; the C code checks `hdr.sig != MP_SIG` |
| `checksum` result | `u8` | Unsigned 8-bit modular sum; C uses `uint8` |
| `T` (token) | Generic, `Copy` | Opaque payload the caller needs on success (e.g., an address, a struct snapshot). Must be `Copy` so we can pass it to `checksum` without moving. |

### 2.3 Bounds & ownership rules

* The function itself performs **no pointer arithmetic, no MMIO reads, no unsafe blocks**. All memory access is delegated through the `header` and `checksum` closures.
* `header` is called **exactly once** and only when `address != 0`.
* `checksum` is called **exactly once** and only when the header passes signature + version validation.
* `T` must be `Copy`. The token returned by `header` is passed by value to `checksum`; the same value is returned to the caller. No aliasing or mutation occurs.
* No allocation.

---

## 3. Control-Flow Steps (numbered)

1. **Null-address guard.** If `address == 0`, return `None` immediately. Do **not** call `header` or `checksum`.
2. **Read header.** Call `header(address)`. Destructure the result into `(token, sig_ok, version)`.
3. **Signature check.** If `sig_ok == false`, return `None`. Do **not** call `checksum`.
4. **Version check.** If `version != 1 && version != 4`, return `None`. Do **not** call `checksum`.
5. **Checksum validation.** Call `checksum(token)`. If the result is `!= 0`, return `None`.
6. **Success.** Return `Some(token)`.

---

## 4. C Behavior Preservation Checklist

| # | C behavior | How preserved here |
|---|-----------|-------------------|
| 1 | `addr == 0` → early return 0 | Step 1: `address == 0` → `None` |
| 2 | Single read of the 16-byte header | Step 2: `header` called once |
| 3 | Reject bad signature | Step 3: `sig_ok == false` |
| 4 | Accept version 1 (PC-AT) or 4 (APIC/MP spec v1.4) only | Step 4: `version == 1 \|\| version == 4` |
| 5 | Checksum must equal 0 | Step 5: `checksum(token) == 0` |
| 6 | Success path sets output (C: `*datap = addr + 0x10`) | Step 6: `Some(token)` — the caller decides what to do with the token |
| 7 | No side effects on failure paths | Early returns guarantee no checksum call on bad sig/version |

---

## 5. Edge Cases the Implementation Must Handle

1. `address == 0`: Must not invoke any callback. Returns `None`.
2. `header` returns `sig_ok == true` but `version == 0` (or any value other than 1 or 4): Must reject before calling `checksum`.
3. `checksum` returns non-zero: Must return `None`, discarding the token.
4. The `Copy` bound on `T` ensures the token can be used after being passed to `checksum` (since `FnOnce` consumes its argument, we rely on `Copy` to keep a local copy — or restructure to avoid the issue entirely; see note below).
5. `T` could be `()` or any ZST — the logic must remain correct (checksum of a zero-sized token would trivially return 0 or whatever the adapter defines).

---

## 6. Typed Skeleton (body left for second pass)

```rust
/// Translate of xv6 `mpconfig`.
///
/// Attempts to locate and validate the Multiprocessor Configuration Table
/// at `address`.  Returns `Some(token)` on success, `None` on any failure
/// (zero address, bad signature, unsupported version, bad checksum).
///
/// # Calling contract
/// - `header` is called **at most once** and only when `address != 0`.
/// - `checksum` is called **at most once** and only after a successful
///   signature + version check.
/// - No unsafe code; no MMIO; no allocation.
pub fn mpconfig<T: Copy>(
    address: u32,
    header: impl FnOnce(u32) -> (T, bool, u8),
    checksum: impl FnOnce(T) -> u8,
) -> Option<T> {
    // --- Step 1: null-address guard ---
    if address == 0 {
        return None; // placeholder — fill in second pass
    }

    // --- Step 2: read header ---
    // let (token, sig_ok, version) = header(address);

    // --- Step 3: signature check ---
    // if !sig_ok { return None; }

    // --- Step 4: version check ---
    // if version != 1 && version != 4 { return None; }

    // --- Step 5: checksum ---
    // if checksum(token) != 0 { return None; }

    // --- Step 6: success ---
    // Some(token)

    unreachable!("body filled in second pass")
}
```

---

## 7. Notes for the Second Pass

* The skeleton above is structurally complete; the body is trivial (six lines of logic). The second pass simply fills in the commented steps and removes the `unreachable!()`.
* **`FnOnce` + `Copy` interaction:** `checksum` takes `T` by value via `FnOnce`. Because `T: Copy`, the caller's `token` local is still valid after the move if the compiler chooses to copy. Alternatively, call `checksum(token)` and then return `Some(token)` — the copy bound guarantees this compiles without an explicit clone. No `unsafe` or `ManuallyDrop` is needed.
* **No hidden invariants:** The function has no statics, no thread-local state, no panics beyond a potential overflow in the adapter (which is the adapter's problem, not ours).
