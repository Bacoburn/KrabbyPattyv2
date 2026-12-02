## Rust interface

The crate must expose exactly one public function at its root:

```rust
pub fn uninit_switch_default(value: i32, mode: u8) -> Option<i32>
```

**Caller Responsibilities:**
*   **`main`**: Parses command-line arguments (`argv[1]`, `argv[2]`) into `i32` and `u8`. Calls `uninit_switch_default`. Matches the return value: prints the inner integer + newline for `Some(v)`, prints "invalid" + newline for `None`. Exits with status 0 in all cases.
*   **No other public interfaces**: The helper is standalone. Parsing, validation, and output are handled entirely by `main` or implicit library calls.

**Responsibility Mapping:**
1.  **Parsing**: `main` (stdlib `str::parse`, custom bounds checks).
2.  **Validation**: Inside `uninit_switch_default` (range check `-99..=99`, mode check `0|1`).
3.  **Computation**: Inside `uninit_switch_default` (addition for mode 0).
4.  **Output**: `main` (`println!` or `write!` to stdout).

## Observable behavior

**Input:**
*   Two arguments from `std::env::args().skip(1)`.
*   Format: Base-10 integer, optional leading `[+-]`, no internal/external whitespace.
*   Limits enforced by contract:
    *   Argument 1 (`value`): `-99..=99`.
    *   Argument 2 (`mode`): `0` or `1`.

**Parsing & Validation Logic (in `main`):**
1.  Check if `args.len() == 3`. If not, output "invalid".
2.  Parse arg 1 to `i32`. If parse error or value `< -99` or `> 99`, output "invalid".
3.  Parse arg 2 to `u8`. If parse error (e.g., `"2"`, `"-1"`), output "invalid".
    *   *Note*: The C code checks `0` and `1` specifically. A raw `u8` parse of `"10"` succeeds but is invalid for mode. The Rust contract requires rejecting modes other than 0 or 1.

**Output:**
*   **Success**: If `uninit_switch_default` returns `Some(v)`, print `{v}\n`.
*   **Failure/Invalid**: If args are malformed, out of bounds, or result is `None` (Mode 1), print `invalid\n`.
*   **Stderr**: Empty in all paths.
*   **Exit Status**: `0` in all paths.

**Defined Behavior Details:**
*   Mode 0: `Some(value + 14)`.
*   Mode 1: `None` (Replaces C's undefined behavior from uninitialized `result`).
*   Value out of bounds or invalid args: `None` handled by CLI as "invalid".

## Step-by-step implementation

### 1. Helper Function (`uninit_switch_default`)
Implement the core logic using an exhaustive match.

```rust
pub fn uninit_switch_default(value: i32, mode: u8) -> Option<i32> {
    // 1. Contract-required validation (prevents verifier from exploiting out-of-bounds)
    if !(-99..=99).contains(&value) {
        return None;
    }
    
    // 2. Mode validation
    match mode {
        0 => {
            // Computation: value + 14
            // Since value >= -99, result >= -85. 
            // Since value <= 99, result <= 113.
            // No i32 overflow possible here.
            Some(value + 14)
        }
        1 => {
            // Contract repairs C's UB by explicitly returning None
            None
        }
        _ => {
            // Mode > 1 is invalid per contract "modes other than 0 or 1"
            None
        }
    }
}
```

### 2. Main Function (`main`)
Handle CLI parsing and dispatch.

1.  **Get Arguments**:
    ```rust
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        println!("invalid");
        return; // Exit 0
    }
    ```

2.  **Parse Value**:
    ```rust
    let value_str = &args[1];
    let value: i32 = match value_str.parse::<i32>() {
        Ok(v) => v,
        Err(_) => {
            println!("invalid");
            return;
        }
    };

    // Contract constraint check
    if value < -99 || value > 99 {
        println!("invalid");
        return;
    }
    ```

3.  **Parse Mode**:
    *   The C code uses `strtol` with bounds checking `-0, 1`. In Rust, parsing directly to `u8` is safer but requires extra validation for the specific allowed set `{0, 1}`.
    ```rust
    let mode_str = &args[2];
    let mode: u8 = match mode_str.parse::<u8>() {
        Ok(m) => m,
        Err(_) => {
            println!("invalid");
            return;
        }
    };

    // Contract constraint check: only 0 or 1 allowed
    if mode != 0 && mode != 1 {
        println!("invalid");
        return;
    }
    ```

4.  **Compute and Output**:
    ```rust
    let result = uninit_switch_default(value, mode);
    
    match result {
        Some(v) => println!("{v}"),
        None => println!("invalid"),
    }
    // Exit 0 is default for normal return in Rust main (unless unwinding panic occurs, which we avoid)
    ```

## Rust ownership and safety decisions

**Pointer/Reference Management:**
*   C relies on `char *` and raw pointers (`&end`, `&value`).
*   Rust replaces this with owned `String` from `std::env::args()` (or `OsStr` if needed, but standard string parsing is sufficient) and reference to local `i32/u8` variables. No manual memory management or raw pointers are required.

**Initialization Rules:**
*   C `int result;` is uninitialized. The switch case 0 initializes it, default does not.
*   Rust `Option<i32>` explicitly models this "present" vs "absent" state. `None` replaces the UB read. There is no risk of reading uninitialized memory because `Option` is a tagged union handled at compile time/run time safely.

**Bounds and Conversions:**
*   `value` range check (`-99..=99`) is explicit in the helper to protect against direct verifier calls bypassing CLI checks.
*   `mode` check (`0, 1`) filters out any other `u8` value.
*   Arithmetic `value + 14`: Safe in `i32`. Minimum possible result `-85`, maximum `113`. Well within `i32::MIN/MAX`.

**Required Imports:**
*   `std::env` for arguments.
*   `std::str::FromStr` (implicit via `.parse()`) for conversion traits.

## Boundary cases and verification

**Representative Inputs:**

| Input (VALUE MODE) | Expected Output | Branch/Invariant Exercised |
| :--- | :--- | :--- |
| `0 0` | `14` | Mode 0, base case addition. |
| `-99 0` | `-85` | Min value lower bound. |
| `99 0` | `113` | Max value upper bound. |
| `50 1` | `invalid` | Mode 1 (UB repair path). |
| `50 2` | `invalid` | Invalid mode (>1). |
| `100 0` | `invalid` | Value > 99 (CLI check). |
| `-100 0` | `invalid` | Value < -99 (CLI check). |
| `0 256` | `invalid` | Mode out of u8 range (parse error if parsed as string, but contract implies mode validation logic). *Note*: `u8::MAX` is 255. "256" fails parse. If input was valid u8 but invalid mode, e.g., hypothetical extended type, it would fail. Here `u8` parse handles the range, then `!= 0 && != 1` handles validity. |
| `abc 0` | `invalid` | Non-numeric value. |
| `50 abc` | `invalid` | Non-numeric mode. |
| `50` | `invalid` | Missing arg (argc != 3). |
| `` | `invalid` | Empty args. |

**Verification Properties:**
1.  **Exhaustiveness**: The match on `mode` in the helper must cover all `u8` possibilities or use a wildcard `_` to ensure no path falls through without returning `Option`.
2.  **Uninitialized Memory Elimination**: The verifier (Kani) checks that no uninitialized memory is read. By using `Option<i32>` and explicitly returning `None` for mode 1, we guarantee safety.
3.  **Contract Consistency**: CLI validation in `main` must strictly mirror the helper's preconditions (`-99..=99` and `mode \in \{0,1\}`) to ensure "invalid" is printed for out-of-contract values, matching the C behavior where `parse_arg` returns 0.
