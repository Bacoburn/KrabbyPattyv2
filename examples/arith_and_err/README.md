# Arithmetic and error handling

These 40 standalone C11 programs cover the four topics on slide 3.
Each example includes a Rust contract and a Kani harness for its public
helper. The CLI uses the same helper and formats its returned value or error.

## Programs

| Issue | Example | Bug in C mode 1 |
| --- | --- | --- |
| Signed overflow | [Add a credit near the signed limit](ovf_add_balance/) | Adding a positive credit to INT32_MAX overflows. |
| Signed overflow | [Subtract from the signed minimum](ovf_sub_temperature/) | Subtracting a positive adjustment from INT32_MIN overflows. |
| Signed overflow | [Multiply a quantity by a rate](ovf_mul_quantity/) | The signed product exceeds INT32_MAX before it can be returned. |
| Signed overflow | [Reverse the sign of a delta](ovf_negate_delta/) | Negating INT32_MIN requires a positive value above INT32_MAX. |
| Signed overflow | [Take a coordinate's magnitude](ovf_abs_coordinate/) | The magnitude of INT32_MIN cannot be represented as a signed 32-bit value. |
| Signed overflow | [Advance a maximum sequence number](ovf_counter_increment/) | Incrementing a signed counter already at INT32_MAX overflows. |
| Signed overflow | [Average two high endpoints](ovf_midpoint/) | The intermediate sum overflows even though the midpoint fits. |
| Signed overflow | [Scale a score and subtract the input](ovf_composite_score/) | The product overflows before a subsequent subtraction brings the mathematical result back in range. |
| Signed overflow | [Double a signed value with a left shift](ovf_shift_scale/) | Left shifting a nonnegative signed value produces an unrepresentable result. |
| Signed overflow | [Accumulate two small adjustments](ovf_running_total/) | A later loop step overflows even though the first addition fits. |
| Invalid division | [Divide by a configured divisor](div_zero_ratio/) | A zero configuration value reaches the division. |
| Invalid division | [Average an empty collection](div_zero_average/) | The sample count is zero when the collection is empty. |
| Invalid division | [Compute a slot with a zero modulus](div_zero_remainder/) | An integer remainder operation also requires a nonzero divisor. |
| Invalid division | [Derive a bucket width by division](div_zero_bucket_width/) | The calculated bucket width rounds down to zero before it is used as a divisor. |
| Invalid division | [Calculate a rate across two timestamps](div_zero_elapsed/) | Equal timestamps produce a zero elapsed time. |
| Invalid division | [Divide the signed minimum by minus one](div_min_neg_one/) | The positive quotient of INT32_MIN divided by -1 exceeds INT32_MAX. |
| Invalid division | [Take the remainder of a signed overflow division](div_min_remainder/) | INT32_MIN % -1 has undefined behavior because the corresponding quotient is unrepresentable. |
| Invalid division | [Preserve an oversized quotient in a wider type](div_min_wide_quotient/) | Converting a quotient to a wider type after a narrow division is too late. |
| Invalid division | [Normalize by a difference](div_zero_normalize/) | Two equal reference readings make their difference zero. |
| Invalid division | [Average values whose weights can cancel](div_zero_weighted_mean/) | The signed weights sum to zero even though each weight is nonzero. |
| Implicit conversion | [Store a packet field in a byte](conv_u8_packet/) | Converting a value at least 256 to uint8_t drops its high bits. |
| Implicit conversion | [Convert a negative count to an unsigned size](conv_negative_to_size/) | Converting -1 to size_t turns an invalid count into a large unsigned size. |
| Implicit conversion | [Compare a signed delta to an unsigned limit](conv_signed_comparison/) | The comparison converts a negative delta to an unsigned value. |
| Implicit conversion | [Keep the sign of a spending deficit](conv_unsigned_subtraction/) | Unsigned subtraction wraps a deficit into a large positive balance. |
| Implicit conversion | [Fit a length into a 16-bit field](conv_u16_length/) | A value beyond the 16-bit unsigned range silently wraps when assigned. |
| Implicit conversion | [Narrow a signed sensor reading](conv_signed_narrow/) | An out-of-range conversion to int16_t has an implementation-defined result or signal in C. |
| Implicit conversion | [Store a fractional reading as an integer](conv_fractional_to_int/) | The conversion silently truncates a fractional reading that should be rejected. |
| Implicit conversion | [Round-trip an integer through a float](conv_float_precision/) | A binary32 float cannot preserve these odd integers above 2^24. |
| Implicit conversion | [Multiply a signed correction by an unsigned count](conv_mixed_product/) | The multiplication converts the negative signed factor to unsigned. |
| Implicit conversion | [Return a tick count as a signed value](conv_unsigned_to_signed/) | An unsigned count above INT32_MAX is implicitly converted to int32_t on return. |
| Ignored error | [Check lookup status before reading its output](err_missing_lookup/) | A failed lookup leaves the output at its default, and the caller prints that default as a successful lookup. |
| Ignored error | [Reject a numeric prefix followed by junk](err_parse_trailing/) | strtol returns a numeric prefix, and the caller ignores the unconsumed character. |
| Ignored error | [Check the range status of a numeric parse](err_parse_range/) | An overflowing strtol call returns LONG_MAX and sets ERANGE, but the caller accepts the saturated result. |
| Ignored error | [Check the number of fields parsed](err_short_parse/) | The scanner reads only one field, and the caller uses the initialized default for the missing second field. |
| Ignored error | [Check whether a formatted label fits](err_truncated_label/) | snprintf reports truncation, but the caller reports the partial label length as success. |
| Ignored error | [Propagate a failed append](err_capacity_full/) | Appending to a full array fails, and the caller reports the previous last element as the new one. |
| Ignored error | [Check a sentinel before using an offset](err_missing_separator/) | A search miss yields -1, which the caller adds to one and publishes as byte offset 0. |
| Ignored error | [Handle a rejected configuration update](err_invalid_setting/) | A range check rejects the proposed adjustment, and the caller treats the unchanged reading as the updated one. |
| Ignored error | [Check how much a bounded sink accepted](err_short_write/) | The write returns a short count, and the caller reports the requested count as if all bytes were written. |
| Ignored error | [Keep a missing sentinel out of a calculation](err_missing_metric/) | A missing-reading sentinel of -1 is used as an input to the score. |

## Run the translator

Run from the repository root with Ollama, Clippy, and Kani available.

```bash
./translate.sh --attempts 10 --corpus arith_and_err
```

For slides, translate one example from each topic.

```bash
./translate.sh --corpus arith_and_err \
  ovf_add_balance div_min_neg_one conv_u8_packet err_truncated_label
```

Passing Rust files, plans, and Kani reports go under
`examples/arith_and_err/generated-kani/<example>/`. Rerun to continue failed
or incomplete examples. Use a fresh `--output-dir` to generate new candidates.

## Demonstrate an example

The programs take `VALUE MODE`. Use mode 0 for the C demo. Mode 1 triggers
the teaching bug. That path has undefined behavior in the signed overflow
and invalid division examples. The conversion and error examples
demonstrate cases such as wrapping, truncation, or disregarding an error
status. The Rust contracts specify the result for both modes.

```bash
cc -std=c11 -O0 examples/arith_and_err/ovf_add_balance/ovf_add_balance.c \
  -o /tmp/kp-add-balance-c
/tmp/kp-add-balance-c 7 0

./translate.sh --corpus arith_and_err ovf_add_balance
rustc --edition=2021 examples/arith_and_err/generated-kani/ovf_add_balance/ovf_add_balance.rs \
  -o /tmp/kp-add-balance-rust
/tmp/kp-add-balance-rust 7 0
/tmp/kp-add-balance-rust 7 1
```

The defined C case and its Rust counterpart print `108`. The Rust mode 1
prints `overflow`.
