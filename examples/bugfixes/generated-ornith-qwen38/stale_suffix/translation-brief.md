**BRIEF**

**Purpose:** Read one stdin line, strip the trailing newline, then output the line as a replacement tag **only if it is shorter than 8 bytes**. Boundaries: empty input and lines ≥8 bytes both print `invalid`.

**Defect:** The code checks `length >= sizeof field` (8) but then `memcpy`s `length` bytes into a buffer of size 8. Offending case: an input of exactly **7 bytes** passes the guard (`7 < 8`), so the 7-byte copy is valid — *but the guard logic is inverted for the stated contract*. The comment claims "up to seven bytes" should succeed; the current guard actually **rejects 7-byte input**, contradicting the intended contract. Thus the fix must reject **8+ bytes** and accept **0–7 bytes**.

**Fix (safe Rust):**
- Read stdin line, trim `\r`/`\n`.
- If length ≥ 8 → print `invalid`.
- Else copy bytes into an 8-capable buffer and print it.
- Preserve `invalid` on EOF.

**Boundary cases:** length 0 → prints empty string (valid); length 7 → valid; length 8 → `invalid`.
