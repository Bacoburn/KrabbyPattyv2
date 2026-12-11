# Buffers, pointers, and strings

These 40 standalone C11 programs illustrate the four issues on slide 2.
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
| Out-of-bounds access | [Sum with an inclusive end index](oob_inclusive_loop/) | The loop includes the array length as an index. |
| Out-of-bounds access | [Read before the buffer start](oob_negative_offset/) | Moving back one position from index zero produces a negative index. |
| Out-of-bounds access | [Use a record count as a record index](oob_record_stride/) | The last record index is computed as the number of records. |
| Out-of-bounds access | [Shift one element too many](oob_shift_elements/) | An overlapping move fits its source but crosses the destination boundary. |
| Out-of-bounds access | [Index the wrong word in a bitset](oob_bitset_word/) | The bit offset is valid within a word while the word index is outside the array. |
| Null pointer dereference | [Read a missing record](null_lookup/) | A record lookup yields a null pointer and the caller reads a field through it. |
| Null pointer dereference | [Write to a missing output slot](null_optional_write/) | An absent output slot is written through as though a destination were supplied. |
| Null pointer dereference | [Read an absent nested configuration](null_nested_field/) | An existing session is treated as proof that its optional settings are present. |
| Null pointer dereference | [Call an absent callback](null_callback/) | A null function pointer is called when a transformation is disabled. |
| Null pointer dereference | [Use a failed byte search](null_search_result/) | A parser assumes a separator search always returns a valid location. |
| Null pointer dereference | [Read the front of an empty list](null_empty_list/) | The caller assumes a list always has a head node. |
| Null pointer dereference | [Trust a payload length without a payload](null_payload_length/) | A positive length is used without first checking the data pointer. |
| Null pointer dereference | [Advance past the last list node](null_cursor_next/) | The initial cursor exists, but advancing it can yield a null pointer. |
| Null pointer dereference | [Measure an omitted label](null_string_argument/) | A missing optional label is passed to strlen. |
| Null pointer dereference | [Handle a failed allocation](null_allocation_failure/) | A simulated allocation failure is followed by an unconditional write. |
| Missing string terminator | [Measure a fixed-width label](str_len_unterminated/) | A length scan assumes a three-byte label ends with a NUL byte. |
| Missing string terminator | [Copy three bytes as a C string](str_copy_unterminated/) | A string copy keeps reading even though the fixed-size source has no terminator. |
| Missing string terminator | [Compare a tag that matches the whole prefix](str_compare_unterminated/) | A comparison reaches past a tag because all stored bytes match and there is no NUL. |
| Missing string terminator | [Append after an unterminated prefix](str_concat_unterminated/) | Concatenation scans past the destination while looking for where to append. |
| Missing string terminator | [Search for a missing terminator or separator](str_search_unterminated/) | A separator search runs out of stored bytes while looking for a match or a NUL. |
| Missing string terminator | [Fill every slot in a text buffer](str_exact_fill/) | The copy consumes the final slot reserved for the terminator. |
| Missing string terminator | [Copy a prefix with strncpy](str_strncpy_truncation/) | A source as long as the destination makes strncpy omit the terminator. |
| Missing string terminator | [Parse a fixed-width decimal field](str_parse_fixed_digits/) | The decimal parser can continue beyond a two-digit field with no terminator. |
| Missing string terminator | [Scan with an unterminated accept set](str_scan_set_unterminated/) | The input word is terminated, but the accepted-character set is missing its terminator. |
| Missing string terminator | [Find the last separator](str_reverse_find_unterminated/) | A reverse search first scans through the whole string, including past a missing terminator. |
| Format-string type mismatch | [Print a wide integer with a narrow specifier](fmt_long_decimal/) | `%d` expects an `int`, but the value passed is a `long long`. |
| Format-string type mismatch | [Pass a floating-point reading to an integer specifier](fmt_fixed_point/) | `%d` expects an `int`, but the value passed is a `double`. |
| Format-string type mismatch | [Pass a string pointer to a character specifier](fmt_string_pointer/) | `%c` expects a promoted character value, but the argument is a pointer. |
| Format-string type mismatch | [Pass a promoted byte to a floating-point specifier](fmt_promoted_byte/) | The byte is promoted to `int` at a variadic call, while `%f` reads a `double`. |
| Format-string type mismatch | [Pass a float as a dynamic precision](fmt_precision_arg/) | The `*` in `%.*s` consumes an `int` precision, but the caller passes a `double`. |
| Format-string type mismatch | [Print a wide value with a narrow hexadecimal specifier](fmt_hex_wide/) | `%x` expects unsigned int, but the argument is unsigned long long. |
| Format-string type mismatch | [Print a reading through its pointer](fmt_pointer_value/) | `%d` expects the reading, but the caller supplies its address. |
| Format-string type mismatch | [Pass a character to a wide-string conversion](fmt_wide_character/) | `%ls` expects a pointer to wide characters, but the argument is one wide character. |
| Format-string type mismatch | [Swap a label and numeric argument](fmt_swapped_arguments/) | The integer and pointer arguments are reversed relative to their format specifiers. |
| Format-string type mismatch | [Pass a float as field width](fmt_dynamic_width/) | The dynamic width expects int, but the argument is double. |

## Run the translator

Run from the repository root with Ollama, Clippy, and Kani available.

```bash
# All 40 examples
./translate.sh --corpus buf_ptr_str

# One example from each issue
./translate.sh --corpus buf_ptr_str \
  oob_read_index null_lookup str_len_unterminated fmt_long_decimal
```

Passing translations, plans, and Kani reports go under
`examples/buf_ptr_str/generated-kani/<example>/`. Use `--attempts 10` to allow
ten attempts per example. A rerun skips verified examples and resumes pending work.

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
