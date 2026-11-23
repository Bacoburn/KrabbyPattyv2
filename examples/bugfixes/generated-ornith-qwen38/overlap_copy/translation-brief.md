**Brief**

**Purpose:** Read an offset `shift` from stdin, then copy the first three bytes (`1,2,3`) of a 5-byte buffer into positions `shift`, `shift+1`, `shift+2`, handling source/destination overlap. Print the resulting five bytes.

**Contract:** Accepts a single integer in `[-1e9, 1e9]`; if out of range prints `invalid`. For actual copying, only `shift ∈ {0,1,2}` is valid (else `invalid`). Output: five space-separated byte values plus newline.

**Defect:** The loop `bytes[shift + i] = bytes[i]` reads `bytes[i]` *after* the buffer has been mutated, and uses array indexing via `shift+i` without bounds-checking. Since shifts can exceed 2, `shift+i` may index past the buffer end → out-of-bounds write.

**Fix:** Use a temp variable for the three original bytes and assign them first, then index directly by `shift+i` (guaranteed ≤ 4 for valid shifts), or precompute indices. Keep the same validation and output format.

**Boundaries:** `shift=0` (no-op), `shift=1`, `shift=2` (writes overlap source). Negative `shift` rejected by validation.
