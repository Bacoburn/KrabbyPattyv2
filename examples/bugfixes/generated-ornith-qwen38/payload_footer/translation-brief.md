**Brief — Frame-Fit Checker**

**Purpose:** Read two integers (payload, capacity) from stdin; report whether the payload fits in capacity, accounting for a mandatory 2-byte footer.

**Stdin contract:** exactly two space-separated integers. **Output:** `fits` if `payload + 2 <= capacity`, else `too large`; `invalid` if input is malformed or out of range.

**Defect:** The C program omits the required 2-byte footer entirely. It prints `fits` when `payload <= capacity`, but the spec (and the comment) demands the payload **plus** footer fit in capacity. So the correct condition is `payload + 2 <= capacity`.

**Fix (Rust):** Parse the two integers (bounded to ±1,000,000,000); reject on parse error or any negative value; print `fits` iff `payload + 2 <= capacity`, else `too large`.

**Boundary cases:** payload = capacity → `too large` (2 bytes overflow). payload = −1 → `invalid`. Both values at the ±1e9 limit remain valid.
