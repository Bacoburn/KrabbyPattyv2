# Buffers, pointers, and strings

These 20 standalone C11 programs illustrate the four issues on slide 2.
Each example includes a Rust contract and a Kani harness for the public
helper. The contract also specifies the command-line behavior.

## Programs

| Issue | Example | Bug in C mode 1 |
| --- | --- | --- |
| Out-of-bounds access | [Read past an array](oob_read_index/) | A sample index points one past the end of an array. |
| Out-of-bounds access | [Write at the array boundary](oob_write_index/) | An output index equals the length, leaving no slot to write. |
| Out-of-bounds access | [Read a window that extends past the end](oob_window_sum/) | A valid start index is paired with a window that exceeds the array. |
| Out-of-bounds access | [Select a column outside a row](oob_grid_cell/) | A valid grid row is indexed with an out-of-range column. |
| Out-of-bounds access | [Copy more than the destination can hold](oob_length_copy/) | A copy length fits the source and exceeds the destination capacity. |
| Null pointer dereference | [Read a missing record](null_lookup/) | A record lookup yields a null pointer and the caller reads a field through it. |
| Null pointer dereference | [Write to a missing output slot](null_optional_write/) | An absent output slot is written through as though a destination were supplied. |
| Null pointer dereference | [Read an absent nested configuration](null_nested_field/) | An existing session is treated as proof that its optional settings are present. |
| Null pointer dereference | [Call an absent callback](null_callback/) | A null function pointer is called when a transformation is disabled. |
| Null pointer dereference | [Use a failed byte search](null_search_result/) | A parser assumes a separator search always returns a valid location. |
| Missing string terminator | [Measure a fixed-width label](str_len_unterminated/) | A length scan assumes a three-byte label ends with a NUL byte. |
| Missing string terminator | [Copy three bytes as a C string](str_copy_unterminated/) | A string copy keeps reading even though the fixed-size source has no terminator. |
| Missing string terminator | [Compare a tag that matches the whole prefix](str_compare_unterminated/) | A comparison reaches past a tag because all stored bytes match and there is no NUL. |
| Missing string terminator | [Append after an unterminated prefix](str_concat_unterminated/) | Concatenation scans past the destination while looking for where to append. |
| Missing string terminator | [Search for a missing terminator or separator](str_search_unterminated/) | A separator search runs out of stored bytes while looking for a match or a NUL. |
| Format-string type mismatch | [Print a wide integer with a narrow specifier](fmt_long_decimal/) | `%d` expects an `int`, but the value passed is a `long long`. |
| Format-string type mismatch | [Pass a floating-point reading to an integer specifier](fmt_fixed_point/) | `%d` expects an `int`, but the value passed is a `double`. |
| Format-string type mismatch | [Pass a string pointer to a character specifier](fmt_string_pointer/) | `%c` expects a promoted character value, but the argument is a pointer. |
| Format-string type mismatch | [Pass a promoted byte to a floating-point specifier](fmt_promoted_byte/) | The byte is promoted to `int` at a variadic call, while `%f` reads a `double`. |
| Format-string type mismatch | [Pass a float as a dynamic precision](fmt_precision_arg/) | The `*` in `%.*s` consumes an `int` precision, but the caller passes a `double`. |

## Run the translator

Run from the repository root with Ollama, Clippy, and Kani available.

```bash
# All 20 examples
./translate.sh --corpus buf_ptr_str

# One example from each issue
./translate.sh --corpus buf_ptr_str \
  oob_read_index null_lookup str_len_unterminated fmt_long_decimal
```

Passing translations, plans, and Kani reports go under
`examples/buf_ptr_str/generated-kani/<example>/`. Use `--attempts 10` to allow
ten attempts per example. A rerun rechecks any saved translation.

## Demonstrate an example

The C programs take `VALUE MODE`. Use mode `0` for the C demo. Mode `1`
contains the intentional bug and has no defined C result. Run the translated
Rust with mode `1` to see its contract-defined result.

```bash
cc -std=c11 -O0 examples/buf_ptr_str/oob_read_index/oob_read_index.c \
  -o /tmp/kp-oob-read-c
/tmp/kp-oob-read-c 7 0

./translate.sh --corpus buf_ptr_str oob_read_index
rustc --edition=2021 examples/buf_ptr_str/generated-kani/oob_read_index/oob_read_index.rs \
  -o /tmp/kp-oob-read-rust
/tmp/kp-oob-read-rust 7 0
/tmp/kp-oob-read-rust 7 1
```

Both programs print `11` in mode `0`. The Rust program prints `invalid`
in mode `1` because the requested index is outside the slice. In the
formatting examples, the Rust program prints the intended output in both
modes using typed formatting.
