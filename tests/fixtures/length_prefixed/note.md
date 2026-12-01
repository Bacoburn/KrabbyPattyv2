Fifth fixture family, built to give the repair experiment a second program LFM3 can actually fit.

Source: `examples/C_source_files/length_prefixed/length_prefixed.c` (568 bytes), chosen over the
other unused examples because it is stdin-only, self-contained, and has one input-length edge
(an 8-byte frame) plus two rejection paths (a length byte above eight, and a truncated payload)
that a translation can plausibly get wrong in different ways: reading the length as a decimal
character, requiring the buffer to be exactly length+1 bytes, or accepting a frame whose payload
is short.

Expectations were not written by hand. `scripts/build_cases.py` compiled the C reference with the
validator's own flags (`-std=c11 -O0 -g -fsanitize=undefined -fno-sanitize-recover=undefined
-pthread`) and recorded what it printed, so each expected byte is the reference's own behaviour.
Inputs were declared, and none of the eight stdin byte strings appears in both splits.

The fixture is proven passable before any arm uses it:
`scripts/check_fixture.py tests/fixtures/length_prefixed --source .../length_prefixed.c` reports
dev pass, holdout pass, over 8 disjoint cases. Only inputs below `0x80` are used, because cases are
declared as UTF-8 text and a higher byte would be re-encoded into two bytes before it reached the
reference.
