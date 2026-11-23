**Brief: Sensor buffer-sum program**

**Purpose:** Reads one integer from stdin (a reported sample count). If valid, sums the four fixed buffer values `{10,20,90,91}`; otherwise prints `invalid`.

**Stdin contract:** A single optional integer. Valid iff `-1000000000 ≤ n ≤ 1000000000` **and** `0 ≤ n ≤ 4`. Output: `total` (always 211) or `invalid`.

**Defect:** The docstring says only slots with index `< received` count toward the current sample, yet the loop always sums all four slots, ignoring `received`. This breaks the stated contract.

**Fix (Rust):** Parse the token as `i64`, reject out-of-range values, then loop `for i in 0..received` summing the buffer so only reported slots contribute. Preserve the outer magnitude check and both `invalid` paths.

**Boundary cases:** `received == 0` yields sum `0`; `received == 4` yields `211`; values `> 4` or `> 1e9` (and negatives) print `invalid`.
