**Purpose:** Read one integer from stdin and print the value at that index in a three-element published array (`10, 20, 30`).

**Contract:** Input must be a single valid `long long` in `[-1e9, 1e9]`, else print `invalid`. Valid indices `0..=2` print the matching slot; anything else (including negatives) prints `missing`.

**Input:** One line, a single integer token.

**Output:** Exactly one line — the slot value, `missing`, or `invalid`.

**Defect:** The C check `index > published` uses `published = 3`, so index `3` wrongly prints `30` instead of `missing` (index 3 is reserved scratch, not published).

**Fix:** Compare against the true published length `3`. In Rust: `if index < 0 || index >= 3 { "missing" } else { slots[index as usize] }`, keeping `slots = [10, 20, 30]` and the same `[-1e9, 1e9]` range guard, `printf`-style `%lld` formatting via `println!`, and identical `invalid`/`missing` branches.
