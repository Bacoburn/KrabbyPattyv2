# C-to-Rust bug-fix examples

These ten standalone programs model bugs in input handling, buffer reuse,
record indexing, and message framing. Each directory contains a buggy C
program, a corrected safe Rust implementation, and `cases.json` with the
intended stdout, stderr, and exit status.

The included C cases use defined behavior. For example, the batch-index
case reserves a real backing slot after the last published record, making
the off-by-one error visible in the output while keeping the access in bounds.

Run the full set or select an example from the repository root.

```sh
python3 -m examples.bugfixes.check
python3 -m examples.bugfixes.check overlap_copy
```

The checker compiles C with UBSan enabled and forbids unsafe Rust. Every
Rust case must pass. Each C program must match the intended behavior on
a baseline case and diverge on a regression case. Use this checker for
intentional bug fixes. The standard agent validates equivalence to C.

| Example | Rust fix |
| --- | --- |
| [In-place overlapping byte copy](overlap_copy/) | Use slice copy_within, which preserves the original bytes when ranges overlap. |
| [Off-by-one record index](batch_index/) | Slice get checks the logical length and represents a missing record with None. |
| [Import error bypasses buffer cleanup](release_on_error/) | Let an owned buffer drop automatically on successful and early-return paths. |
| [Saved view aliases a reused record](record_snapshot/) | Copy the record into an owned String before reusing the producer buffer. |
| [Reused field retains stale suffix](stale_suffix/) | Replace the String value instead of overwriting a prefix of the old field. |
| [Fixed input buffer loses the rest of a record](line_capacity/) | Read the full line into a growable String and handle input errors. |
| [Frame admission ignores the footer](payload_footer/) | Use checked addition to validate that payload and footer both fit. |
| [Partial sensor read publishes unused slots](short_read/) | Model returned data as a slice of the initialized prefix. |
| [Preview truncates in the middle of UTF-8](utf8_preview/) | Iterate Unicode scalar values rather than truncating a UTF-8 byte buffer. |
| [Binary tag compared as a C string](binary_tag/) | Use array equality to compare all bytes, including those after NUL. |
