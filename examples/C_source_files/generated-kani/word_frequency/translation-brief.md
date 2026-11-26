Rust interface
`pub fn fold_word_byte(byte: u8) -> Option<u8>` maps to the main program’s byte-reading loop. It is called per byte from `stdin`. If `Some(letter)`, the letter accumulates into the current word buffer. If `None`, the accumulated word (if any) is finalized, processed for counting, and the buffer resets.

Observable behavior
Input: ASCII bytes via stdin. Tokens are maximal sequences of ASCII letters. Non-letters terminate words. Output: lines of "word count" in first-seen order to stdout. Exit 0 on success or if max words (32) or word length (31) limits are exceeded. Prints "invalid\n" to stdout and exits 0 on limit violation. Prints "read failed\n" to stderr and exits 1 on read error. Empty input yields no output.

Implementation
Use `std::io::stdin().bytes()` for iteration. Maintain a `Vec<u8>` buffer (capacity 31) and a `HashMap` or fixed-size array of 32 entries preserving insertion order (`IndexMap` or manual scan since N≤32). Convert bytes using `fold_word_byte`. On boundary, search/insert into the storage. Since concurrency isn't required by the C spec, single-threaded sequential processing is sufficient. No complex synchronization needed. Use `Vec<[u8; 32]>` for entries to avoid heap allocation overhead during insertion.

Boundary cases
1. Word length exactly 31: Accepts valid char, then next letter triggers "invalid".
2. Maximum 32 distinct words: Adding the 33rd distinct word triggers "invalid".
3. EOF handling: Final word must be flushed before exit.
4. Mixed case: 'A' and 'a' map to same lowercase key for comparison.
5. Non-ASCII bytes: `fold_word_byte` returns `None`, acting as word separators.
