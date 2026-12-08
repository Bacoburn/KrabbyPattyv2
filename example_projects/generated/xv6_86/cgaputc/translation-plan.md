**Translation Brief #1: `cgaputc` — C-to-Rust Kernel Function Skeleton**

---

### 1. **Core Contract & Signature**
```rust
pub fn cgaputc(position: i32, character: i32) -> (i32, Option<u16>)
```
- **Inputs**:
  - `position`: signed 32-bit integer representing *current cursor position* (0 ≤ position < 80×25 = 2000), derived from an unsigned 16-bit cursor value (see §4).
  - `character`: signed 32-bit integer, one of:
    - `10` → newline (`'\n'`)
    - `0x100` → backspace (`'\b'` in C)
    - any other value → printable (uses low byte)
- **Outputs**:
  - `(i32, Option<u16>)`:
    - `i32`: new cursor position (0 ≤ result < 2000, or 2000 if scrolled to new line but not yet committed — see §3).
    - `Option<u16>`: **`Some(glyph)`** if a visible change occurred at the *previous* position; **`None`** for control chars that emit no glyph (`\n`, `\b`).  
      `glyph` is `low_byte(character) | 0x0700`, i.e., ASCII char + white-on-black attribute.

---

### 2. **Control-Flow Steps (C → Rust Translation Plan)**

| Step | C Behavior to Preserve | Rust Implementation Strategy |
|------|------------------------|------------------------------|
| **0** | Entry: `position` is derived from `curpos` (u16), so `0 ≤ position ≤ 1999` (but `curpos` is stored as `u16`, so max 2000). | Validate input: assert `0 ≤ position ≤ 1999`. |
| **1** | **Newline (`character == 10`)**:<br>- Advance to *start* of next row: `position = (row+1)*80`, where `row = position / 80`.<br>- If already at last row (row 24), scroll and reset to row 0.<br>- **No glyph emitted** (return `None`). | Compute `row = (position as u16) / 80`. If `row == 24`, trigger scroll (see §5). Else `new_pos = (row + 1) * 80`. Return `(new_pos as i32, None)`. |
| **2** | **Backspace (`character == 0x100`)**:<br>- Decrement `position` if `position > 0`. No glyph emitted (`None`).<br>- *No bounds underflow*: position stays ≥0. | If `position > 0`, return `(position - 1, None)`. Else return `(0, None)`. |
| **3** | **Regular char (`else`)**:<br>- Compute old position glyph: `old = (c & 0xFF) | 0x0700`, where `c = character & 0xFF`.<br>- Store `old` to video mem at `pos*2`.<br>- Advance `position++`.<br>- If `position >= 2000`, scroll + reset to 0.<br>- Return `(new_pos, Some(old))`. | 1. `let c = (character as u8) as u16;`<br>2. `let old_glyph = c | 0x0700;`<br>3. `let new_pos = position + 1;`<br>4. If `new_pos >= 2000`, call scroll handler → returns `(0, _)`. Otherwise `new_pos`. |
| **4** | **Scrolling** (C: `scroll()`):<br>- Copies rows 1..24 to rows 0..23.<br>- Clears row 24 (blank chars with `0x0700`).<br>- Updates cursor to `(row=24, col=0)` → `position=24*80=1920`. | Call `scroll_display()` (adapter-provided), which returns `i32` = new position after scroll (always `1920`). Use in step 1 and 3. |
| **5** | **State updates** (C side): `curpos` (u16) is updated *after* `cgaputc` returns; video memory written to directly in adapter. | **Rust function *does not* update global state**. It only computes `(new_pos, glyph)`; adapter will apply `curpos = new_pos as u16` and write glyph to video mem. |

---

### 3. **Critical Edge Cases & Bounds Checks**

| Case | C Source Behavior | Rust Check/Requirement |
|------|-------------------|------------------------|
| **Newline at end of row 24** | Scroll, reset position to `0`. | `new_pos = scroll_display()` returns `1920` (not 0!). *But* spec says "reset to row 0" — clarify: in C, `scroll()` *does* reset cursor to 0. Verify: C implementation of `scroll()` sets `curpos = 0` and updates video mem. So `scroll_display()` must return `0`. → **Revise step 1 & 3**: after scroll, position is `0`. |
| **Backspace at position 0** | Stays at 0. | Check `position > 0`. |
| **`character` >255 (non-ASCII)** | Uses `c & 0xFF`. | Mask `character as u8 as u16`. |
| **`position` = 1999 + regular char** | `position` becomes 2000 → triggers scroll + reset to `0`. | Use `if new_pos >= 2000` check. |
| **`character == 0` (NUL)** | Treated as regular char (NUL glyph = `0x0000 | 0x0700 = 0x0700`). | No special case — falls to regular branch. |
| **`character < 0` (but ≠ 0x100)** | Low byte = `character & 0xFF` (e.g., `-1 → 0xFF`). | Cast via `as u8` (wraps) → `as u16`. |

> ✅ **Fix edge case for newline scroll**: After scrolling, cursor resets to **position 0**, not 1920.  
> ✅ **Fix edge case for regular char scroll**: `position=1999` → `new_pos=2000` → scroll → `new_pos=0`.

---

### 4. **Input Interpretation & State**

- **Cursor state**: `curpos` is a `u16` (0..1999 or 2000 during scroll computation).  
- **Video memory**: 2000 cells × 2 bytes each (char + attribute), at physical addr `0xB8000`.  
- **Rust responsibility**: Only compute output; adapter writes to video mem and updates `curpos`.  
- **C contract preserved**:
  - `cgaputc` does *not* touch global variables (e.g., `curpos`, `scrbuf`); it’s pure except for video mem side effects handled by adapter.
  - All bounds checks (0 ≤ pos < 2000) happen *before* entry (enforced by caller or `curpos` type).

---

### 5. **Typed Skeleton (Adapter Handles Scroll & Mem Writes)**

```rust
// Adapter-provided: updates video mem + global cursor state
pub fn scroll_display() -> i32 {
    // Implementation is external (C side)
    // Must return new position after scroll: 0 (row 0, col 0)
}

pub fn cgaputc(position: i32, character: i32) -> (i32, Option<u16>) {
    // Precondition: 0 ≤ position ≤ 1999

    match character {
        // Newline: advance to next row (scroll if needed)
        10 => {
            let row = (position as u16) / 80;
            if row >= 24 {
                (scroll_display(), None)  // row 24 → scroll → pos=0
            } else {
                let new_pos = (row + 1) as i32 * 80;
                (new_pos, None)
            }
        }

        // Backspace
        0x100 => {
            if position > 0 {
                (position - 1, None)
            } else {
                (0, None)
            }
        }

        // Regular char
        _ => {
            let c = (character as i32 & 0xFF) as u16;
            let old_glyph = c | 0x0700;

            let new_pos = position + 1;
            if new_pos >= 2000 {
                (scroll_display(), Some(old_glyph))
            } else {
                (new_pos, Some(old_glyph))
            }
        }
    }
}
```

---

### 6. **Adapter Responsibilities (C side / host code)**

- ✅ `scroll_display()`:
  - Copies video mem: `mem[160..2000] → mem[0..1840]`.
  - Clears row 24: writes `0x0700` for all 80 cells.
  - Returns `0` (new cursor position).
- ✅ After `cgaputc` returns:
  - Write `glyph` to `mem[old_pos * 2 .. old_pos * 2 + 2]` (if `Some(glyph)`).
  - Update global `curpos = new_pos as u16`.
- ✅ Input `position` is *always* from `curpos`, so preconditions hold.

---

Let me know when you’re ready for the second pass — I’ll implement the full function body with exact integer types and ownership (no heap, no `Box`), per the skeleton above.
