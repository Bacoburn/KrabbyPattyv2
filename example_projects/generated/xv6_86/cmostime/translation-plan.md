# Translation Brief: `cmostime` (xv6 RTC time read)

## 1. C Source (Reference)

```c
// xv6 kernel — provided as reference, not translated here
void
cmostime(struct date *dp)
{
  // reads CMOS registers 0x00–0x05 via inb()/outb(),
  // handles status B BCD decode, adds 2000 to year
}
```

## 2. Target Rust Signature

```rust
pub fn cmostime(
    read: impl FnMut(u32) -> u32,
    snapshot: impl FnMut() -> [u32; 6],
) -> [u32; 6]
```

The two closures are the kernel-adapter seam. The caller (kernel adapter) supplies `read` wrapping raw port I/O (`inb`) and `snapshot` wrapping a bulk read of CMOS registers 0x00–0x05 (seconds through year). The function under translation owns all control flow, retry logic, and BCD conversion.

## 3. Control-Flow Steps

### Step 3.1 — Read Status B

```
val read(0x0000_000bu32)       // register 0x0B
bcd_active = (status_b & 0x0000_0004u32) == 0
```

- **Width**: all intermediate values are `u32`.
- **Preserved behavior**: C uses `inb(0x0B) & 0x04`. Bit 0x04 *set* means binary mode; *clear* means BCD mode.
- **Ownership**: `read` is consumed by reference each call; it is `FnMut` so the adapter may hold internal port-index state.

### Step 3.2 — Retry Loop Skeleton

The outer logic is a **single loop with two exit criteria** (stale-update restart and mismatched-snapshot restart). There is no timeout or max-retry counter in the xv6 original; the loop runs until two consecutive snapshots of the six RTC fields are identical **and** no update occurred mid-read.

Pseudocode of the loop:

```
loop {
    // 3.3 — First snapshot
    let snap1 = snapshot();

    // 3.4 — Read Status A
    let status_a = read(0x0000_000Au32);   // register 0x0A

    // 3.5 — Update-in-progress check
    if (status_a & 0x0000_0080u32) != 0 {
        continue;  // restart
    }

    // 3.6 — Second snapshot
    let snap2 = snapshot();

    // 3.7 — Stability check (all six fields equal)
    if snap1 == snap2 {
        break;     // stable
    }
    // else: loop again
}
```

- **Edge case**: if the RTC perpetually updates faster than two reads complete, this loops forever (same as C). No timeout is added.
- **`snap1` vs `snap2`**: both are `[u32; 6]`. Equality comparison uses Rust's structural array equality (`PartialEq` on `[u32; 6]`), which compares all six elements. This matches the C field-by-field comparison.

### Step 3.8 — BCD Conversion

Applied element-wise to `snap2` (the stable pair; either works since they are equal) **only when `bcd_active` is true**.

```rust
let result = if bcd_active {
    snap2.map(|field| ((field >> 4) * 10) + (field & 0x0f))
} else {
    snap2
};
```

- **Edge case — BCD fields that are not valid BCD** (nibble > 9): C does not guard against this; the arithmetic `(hi * 10) + lo` is applied unconditionally. Do not add validation.
- **Ownership**: `snap2` is consumed by `.map()`; no aliasing issue.

### Step 3.9 — Year Offset

In the C source, after BCD conversion the year field (index 5 in CMOS, but the function returns fields in their original order 0–5) has 2000 added:

```rust
let mut result = /* from 3.8 */;
result[5] += 2000;
result
```

- **Width**: `result[5]` is `u32`. Adding 2000 cannot overflow a `u32` for realistic BCD years (max 99 + 2000 = 2099).
- **Order**: fields 0–5 correspond to seconds, minutes, hours (register 2 has day-month-year flags in xv6 but xv6's cmostime reads 6 bytes and the caller interprets them). The year is the last slot (index 5).
- **Edge case**: In binary mode the year field is already a small integer (e.g., 24). Adding 2000 is still correct per xv6 convention.

## 4. Bounds & Ownership Rules

| Resource | Owner | Borrowed by | Lifetime |
|---|---|---|---|
| `read` closure | caller | body (FnMut) | entire function |
| `snapshot` closure | caller | body (FnMut) | entire function |
| `snap1` / `snap2` | body (local) | — | until return |
| `result` | body (local) | — | returned |

No raw pointers, no unsafe, no `Box`. All state is stack-local or behind the closures.

## 5. Edge Cases to Verify

| # | Case | Expected behavior |
|---|---|---|
| E1 | `read(0x0B)` returns 0x02 (bit 0x04 clear) | BCD mode active; conversion applied |
| E2 | `read(0x0B)` returns 0x06 (bit 0x04 set) | Binary mode; no conversion |
| E3 | Status A update bit set on first read, clear on second | One retry; second iteration's snap1==snap2 exits |
| E4 | Snapshots never stabilize | Infinite loop (matches C; no timeout) |
| E5 | BCD field 0x59 (seconds = 59) | Converted to (5*10)+9 = 59 ✓ |
| E6 | BCD field 0x99 (hypothetical) | Converted to (9*10)+9 = 99 (no validation) |
| E7 | Binary year field = 24 | result[5] = 2024 after offset |
| E8 | `read` called with register 0x0A vs 0x0B | Adapter must route correctly; body uses 0x0A and 0x0B as `u32` |

## 6. Typed Skeleton (body left for second pass)

```rust
/// Translate xv6 `cmostime`.
///
/// # Parameters
/// - `read`: maps a CMOS register index (u32) to its value.
/// - `snapshot`: returns six RTC field values (seconds … year) as `[u32; 6]`.
///
/// # Returns
/// The six RTC fields. Year (index 5) has 2000 added.
/// If status B indicates BCD mode, all six fields are BCD-decoded first.

pub fn cmostime(
    read: impl FnMut(u32) -> u32,
    snapshot: impl FnMut() -> [u32; 6],
) -> [u32; 6] {
    // --- Step 3.1: determine BCD mode from status register B (0x0B) ---
    let bcd_active: bool = todo!();

    // --- Steps 3.2–3.7: retry loop until stable ---
    let stable = loop {
        // Step 3.3: first snapshot
        let snap1: [u32; 6] = todo!();

        // Step 3.4: read status register A (0x0A)
        let status_a: u32 = todo!();

        // Step 3.5: if update-in-progress (bit 0x80), restart
        // (use continue)

        // Step 3.6: second snapshot
        let snap2: [u32; 6] = todo!();

        // Step 3.7: if snap1 == snap2, break with snap2; otherwise continue
        // (use break(snap2))
        break todo!();
    };

    // --- Step 3.8: BCD decode if needed ---
    let mut result: [u32; 6] = todo!();

    // --- Step 3.9: add 2000 to year field ---
    todo!();

    result
}
```

Every `todo!()` is a hole to be filled in the second pass. The skeleton makes the control-flow skeleton, integer widths, and ownership explicit without committing the implementation.
