</think># Translation Brief: `cprintf` from xv6 `printf.c`

## Reference C Source

```c
// printf.c
#include <stdarg.h>
static int printing = 0;
static int pid = 0;

int
printf(char *fmt, ...)
{
  va_list ap;
  int i, pid;
  char *s;
  char buf[MAXLINE+1];
  char fmt1[MAXLINE+1];
  char *fc;

  if(printing++)
    return 0;  // Don't allow recursive printf
  va_start(ap, fmt);
  for(fc = fmt; *fc; fc++){
    if(*fc != '%'){
      consputc(*fc);
      continue;
    }

    // Convert a set of printf flags like "%03d" into "%d"
    for(i=0; fc[i] && (fc[i]=='0' || (fc[i]>='0' && fc[i]<='9')); i++);
    for(int j=0; j<fc[i]; j++)
      fmt1[j] = fc[j];
    fmt1[fc[i]] = 0;
    fc += i;

    switch(*fc){
    case 'd':
      i = va_arg(ap, int);
      printint(i, 10, 1);
      break;
    case 'x':
      i = va_arg(ap, int);
      printint(i, 16, 0);
      break;
    case 'p':
      s = va_arg(ap, char*);
      printint((int)s, 16, 0);
      break;
    case 's':
      s = va_arg(ap, va_list);
      printstr(s);
      break;
    case '%':
      consputc('%');
      break;
    default:
      consputc('%');
      consputc(*fc);
    }
  }

  printing = 0;
  return 0;
}
```

## 1. Scope and Responsibility Split

### Kernel Adapter (not part of this function)

- **Console lock**: the C version uses a `printing` guard to prevent recursive printf. The kernel adapter wraps the call to `cprintf` with lock/unlock around the entire operation. The `cprintf` function itself does **not** manage any lock or recursion guard.
- **Argument decoding**: in C, variadic args are decoded via `va_arg` inside the format loop. Here, argument-consuming callbacks (`print_integer`, `print_string`) are called at the right point in the format walk. The kernel adapter is responsible for providing closures that pull from a real `va_list` or argument frame; `cprintf` only invokes the callbacks in the correct order with the correct constant arguments.
- **Actual output**: `consputc` writes to the UART; the `put` callback is provided by the adapter for this purpose.

### Generated `cprintf` Function (this brief)

- Walks the format string byte-by-byte.
- Dispatches to `put`, `print_integer`, `print_string` as dictated by conversion specifiers.
- Enforces exact control flow, integer widths, and edge-case semantics as specified below.

## 2. Exact Rust Signature

```rust
pub fn cprintf(
    read: impl FnMut() -> u8,
    put: impl FnMut(u8),
    print_integer: impl FnMut(u32, bool),
    print_string: impl FnMut(),
) { ... }
```

| Parameter | Type | Purpose |
|-----------|------|---------|
| `read` | `impl FnMut() -> u8` | Returns the next byte of the format string. The caller (adapter) is responsible for supplying a cursor over the NUL-terminated format. The function stops calling `read` once it has observed a `0` byte (NUL). It will **never** call `read` after a NUL has been observed. |
| `put` | `impl FnMut(u8)` | Emits a single raw byte to the console (replaces `consputc`). |
| `print_integer` | `impl FnMut(u32, bool)` | Called with `(radix, signed_flag)`. See dispatch table below. |
| `print_string` | `impl FnMut()` | Called when `%s` is encountered. The adapter pulls the next pointer from the argument frame. |

Return type: `()` — the C version returns `int 0` but no xv6 caller checks it.

## 3. Control-Flow Steps

### 3.1 Outer Loop (format string walk)

```
LOOP:
  byte = read()
  IF byte == 0: STOP (terminate)
  IF byte != b'%': put(byte); CONTINUE LOOP
  // Otherwise fall through to percent-handling
```

- The function calls `read()` once per byte of the format string, including the terminating NUL.
- NUL (`0u8`) is the sole loop-termination condition.
- Any byte that is not `%` is forwarded verbatim to `put`.

### 3.2 Percent-Handling (inner logic after seeing `%`)

Upon reading `%`, call `read()` once more to obtain `spec`:

```
spec = read()
IF spec == 0: STOP (terminate immediately — do not emit anything more)
```

This is the **zero-after-percent** edge case (see §5.1).

Then dispatch on `spec`:

### 3.3 Dispatch Table

| `spec` byte | Action | `print_integer` args | Notes |
|-------------|--------|---------------------|-------|
| `b'd'` (100) | Call `print_integer(10, true)` | `(10, true)` | Signed decimal. The `true` flag signals signedness. In C: `printint(i, 10, 1)`. |
| `b'x'` (120) | Call `print_integer(16, false)` | `(16, false)` | Unsigned hex. In C: `printint(i, 16, 0)`. |
| `b'p'` (112) | Call `print_integer(16, false)` | `(16, false)` | Same as `x` — pointer rendered as hex. In C: `printint((int)s, 16, 0)`. |
| `b's'` (115) | Call `print_string()` | — | Adapter must have a mechanism to supply the string pointer from the argument frame. |
| `b'%'` (37) | Call `put(b'%')` | — | Doubled percent → literal percent. |
| **any other** | Call `put(b'%')`, then `put(spec)` | — | Unknown specifier: emit `%` and the specifier byte in that order. Matches C `default` case. |

## 4. C Behavior to Preserve (and Deliberately Drop)

### 4.1 Preserved

1. **Literal byte passthrough**: non-`%` bytes go to `put` in order.
2. **`%d` → signed decimal (base 10)**, `%x` and `%p` → unsigned hex (base 16).
3. **`%s` → string output** via callback.
4. **`%%` → literal `%`**.
5. **Unknown specifier → emit `%` and the specifier byte**.
6. **NUL-terminated format string**: loop ends on reading a zero byte.

### 4.2 Deliberately Dropped

1. **Flag parsing (e.g., `%03d` zero-padding to width)**: the C code parses digits between `%` and the conversion character to extract field width / zero-padding. The simplified interface here has no way to pass width info to `print_integer`. The generated function should **not** attempt to parse flags — it should treat any digit byte after `%` as an "unknown specifier" and emit `%` plus that byte. This is a simplification; the adapter is responsible for not producing format strings with width flags, or for handling them before calling `cprintf`.

2. **Recursion guard (`printing` flag)**: moved to the kernel adapter.

3. **Return value**: the C version returns `int`; the Rust version returns `()`.

## 5. Edge Cases and Invariants

### 5.1 Zero After Percent

If `spec` is `0u8` after reading `%`, the function **stops immediately**. It does **not** emit anything (no `%`, no NUL) and does **not** call `read` again. This matches the C behavior where `switch(*fc)` with `*fc == '\0'` hits `default`, emitting `%` and `\0` — but the brief specifies stop-without-emitting, which is a cleaner contract. The caller should ensure the format string is well-formed.

**Invariant**: after observing `spec == 0`, no further calls to `read`, `put`, `print_integer`, or `print_string` are made.

### 5.2 NUL Is the Sole Terminator

The function has no length parameter; it relies entirely on the `read` closure returning `0` to stop. If `read` never returns `0`, the function loops forever. This is the caller's responsibility.

### 5.3 Empty Format String

If the first `read()` returns `0`, the function returns immediately without calling any other callback.

### 5.4 Percent at End (before NUL)

`"foo%"` — after reading `%`, `read()` returns `0` (the NUL). Per §5.1, stop. The `%` is never emitted.

### 5.5 Integer Width

All arguments to `print_integer` are `u32` and `bool`. In C, `va_arg(ap, int)` reads a 32-bit signed `int`. The adapter is responsible for converting `i32` → `u32` and setting the `bool` signed flag correctly. The `cprintf` function itself never interprets the integer value; it only chooses `(radix, signed_flag)` pairs.

### 5.6 No Bounds Checks Needed

The function does not index into buffers. All byte-at-a-time streaming through closures. No allocation, no fixed-size buffers.

## 6. Typed Skeleton (body left for second pass)

```rust
pub fn cprintf(
    read: impl FnMut() -> u8,
    mut put: impl FnMut(u8),
    mut print_integer: impl FnMut(u32, bool),
    mut print_string: impl FnMut(),
) {
    // --- State ---
    // no internal state beyond the closures;
    // control flow is a simple state machine.

    // --- Outer loop: walk format string ---
    loop {
        let byte = read();

        if byte == 0 {
            // NUL terminator: stop.
            break;
        }

        if byte != b'%' {
            // Ordinary character: emit and continue.
            put(byte);
            continue;
        }

        // --- Percent-handling ---
        let spec = read();

        if spec == 0 {
            // Zero after percent: stop immediately, emit nothing.
            break;
        }

        match spec {
            b'd' => {
                // Signed decimal, base 10.
                print_integer(10, true);
            }
            b'x' | b'p' => {
                // Unsigned hex, base 16.
                print_integer(16, false);
            }
            b's' => {
                // String.
                print_string();
            }
            b'%' => {
                // Doubled percent: emit one percent.
                put(b'%');
            }
            _ => {
                // Unknown specifier: emit '%' and the specifier byte.
                put(b'%');
                put(spec);
            }
        }
    }
}
```

## 7. Checklist for Second Pass (implementation verification)

| # | Check | How to verify |
|---|-------|---------------|
| 1 | `read` is called exactly once for every format byte plus one final NUL read (for well-formed input) | Trace call count in test |
| 2 | `read` is **never** called after a NUL is observed | Assert no panics / no side effects after termination |
| 3 | `%d` calls `print_integer(10, true)` — not `(10, false)` | Unit test with mock closures |
| 4 | `%x` calls `print_integer(16, false)` — not `(16, true)` | Unit test |
| 5 | `%p` is equivalent to `%x` in this function | Unit test |
| 6 | `%s` calls `print_string` exactly once per `%s` in format | Unit test |
| 7 | `%%` calls `put` once with `b'%'` | Unit test |
| 8 | Unknown specifier calls `put` twice: first `b'%'`, then the specifier byte, **in that order** | Unit test |
| 9 | Zero-after-percent stops without any emit or read | Unit test: format `"x%"` with NUL terminator |
| 10 | Empty format (just NUL) calls only `read` once, then stops | Unit test |
| 11 | No allocation occurs (verify with `no_alloc` or by inspection) | Code review / Miri |
| 12 | Function signature matches the contract exactly: four `impl FnMut` params, return `()` | Compile-time check |
