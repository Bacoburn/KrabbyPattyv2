Second fixture family, distinct from the subtraction family the live arm has used throughout.

Source: `examples/C_source_files/checked_divide/checked_divide.c` (523 bytes) and its
`contract.md`. Chosen because it is small and self-contained, and because it carries three
output classes (`q r`, `undefined`, `invalid`) plus a representability edge, `INT32_MIN / -1`,
where a naive Rust translation panics instead of printing `undefined`.

Expectations were derived from the C source analytically, then confirmed by compiling that
source with `clang -std=c11 -fsanitize=undefined -fno-sanitize-recover=undefined` and running
each case: 8 of 8 matched, no UBSan diagnostic on any run. `1 2 3` expects `0 1` because the
reference's `scanf` stops after two conversions and ignores the rest, which is where a
`split_whitespace` translation that requires exactly two tokens would diverge; that case is a
deliberate trap for the extractor's assumption, not an oversight.

Each split has four cases and no stdin byte string is shared between them, which is the same
property the subtraction family's splits have. The rejection class differs between families on
purpose: subtraction exits 1 silently on unparseable input and this program prints `invalid`
and exits 0, which is why the contract demands exact reproduction instead of naming a rejection.
