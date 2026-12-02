## Rust interface

The program must expose a single public entry point and adhere to the following signature:

```rust
pub fn double_free_list_ends(value: i32, mode: u8) -> Option<i32>
```

**Callers and Structure:**
*   **`main`**: Must parse exactly two `&str` arguments from `std::env::args()`. It must call `double_free_list_ends`. If parsing fails or the function returns `None`, it prints `"invalid"` to stdout. If successful, it prints the `Option<i32>`'s inner value to stdout.
*   **Input/Output**: All I/O is synchronous. No stderr output is expected for any path (success, invalid input, or edge cases). Exit status is always 0.
*   **Computation Location**: The logic currently in C's `compute` function must be implemented within `double_free_list_ends` or helper functions inside the crate/module, but not as a public interface.

## Observable behavior

**Input Consumption:**
1.  Read `std::env::args()`. Ignore `argv[0]`.
2.  Require exactly two additional arguments (`argc == 3`). If `argv.len() != 3`, treat as invalid.
3.  Parse each argument as a base-10 integer:
    *   Allow optional leading `'+'` or `'-'`.
    *   Disallow whitespace, non-digit characters (except the sign), or trailing garbage.
    *   The first argument (`VALUE`) must be in range `[-99, 99]`.
    *   The second argument (`MODE`) must be in range `[0, 1]` (fits in `u8`).
4.  If parsing fails at any step or ranges are exceeded, the program outputs `"invalid\n"` and exits 0.

**Computation & Output:**
*   **Valid Inputs**: Call `double_free_list_ends(value, mode)`.
    *   **Mode 0**: Returns `Some(value + (value + 1))` which is `Some(2 * value + 1)`.
    *   **Mode 1**: Returns `Some(value)`. (Note: C source has UB here, but contract mandates this specific repaired result).
    *   Print the inner `i32` value followed by `\n`.
*   **Invalid Inputs/Outputs**: Print `"invalid\n"`.

**Exit Status:**
*   Always `0`.
*   Never write to `stderr`.

## Step-by-step implementation

1.  **Module Setup**: Create a standalone Rust file (e.g., `main.rs`) with `pub fn double_free_list_ends(value: i32, mode: u8) -> Option<i32>`.

2.  **Validation Helper**: Implement private validation logic equivalent to C's `parse_arg`.
    *   Check if string is empty.
    *   Handle optional sign at index 0. If present, consume it.
    *   Iterate remaining chars: verify all are `'0'..='9'`. If any char is not a digit, return error.
    *   Convert bytes to `i64` or `u64` to prevent overflow during parsing before range checks.
    *   Check bounds: `-99 <= value <= 99` for arg1; `0 <= mode <= 1` for arg2.

3.  **`main` Logic**:
    *   Import `std::env`.
    *   Get args iterator. Skip first. Collect remaining into a vector or check length directly.
    *   If length != 2, print `"invalid"` and exit.
    *   Parse arg1 to `i32`. If fail, print `"invalid"`, exit.
    *   Parse arg2 to `u8` (check range 0-1 first). If fail/invalid, print `"invalid"`, exit.
    *   Call `let result = double_free_list_ends(value, mode);`
    *   Match `result`:
        *   `Some(val)` -> `println!("{}", val);`
        *   `None` -> `println!("invalid");`

4.  **`double_free_list_ends` Implementation**:
    *   **Validation**: Check if `value` is within `[-99, 99]` and `mode` is `0` or `1`.
        *   Note: The contract says "Return `None` for any value or mode outside those ranges." Since the type is `i32` and `u8`, most values are valid types, but we must check semantic ranges.
        *   If `value < -99` or `value > 99` return `None`.
        *   If `mode > 1` return `None`. (Though `u8` allows up to 255).
    *   **Data Structure**:
        *   The contract requires: "Store the entries in one owning collection. Derive head and tail views from that collection."
        *   Implement a simple single-linked list using `Vec<Option<Box<Node>>>` or similar owned structure to simulate the C nodes without pointers, OR use indices into a `Vec<Node>` to represent memory.
        *   Given "Free both ends", we need to track ownership of distinct allocations. In Rust, we can't manually free. We must model the *logic* that mimics the double-free intent if required by proof, but since the output is just an integer and the contract asks for *safe* Rust, we simply perform the arithmetic.
        *   However, to strictly follow "Derive head and tail views", let's create a struct `Node` containing `value: i32`.
        *   Create a `Vec<Node>` representing the heap.
    *   **Logic Trace**:
        1.  Allocate `first`: Push a `Node { value }` into the owned collection. Let index `head = 0`.
        2.  Initialize `last = head`.
        3.  If `mode == 0`:
            *   Allocate `last`: Push a `Node { value: value + 1 }` into the same collection. Let `tail = 1`.
            *   Link `first->next = last`. This corresponds to storing the index of the next node. We need a `next_index: Option<usize>` field in `Node`.
            *   Set `nodes[head].next_index = Some(tail)`.
        4.  Compute Result:
            *   `result = nodes[head].value` (which is `first->value`).
            *   Check if linked next exists (simulating `first->next != NULL`).
            *   If `mode == 0`, `nodes[head].next_index` is `Some(tail)`. Retrieve `nodes[tail].value` and add to `result`.
            *   If `mode == 1`, `next_index` is `None`. Do not add.
        5.  "Free" Simulation:
            *   In C, `free(first)` and `free(last)` happen.
            *   In Rust, dropping the container or individual nodes drops the memory.
            *   Since we return only an integer, we do not need to preserve the nodes after computation. We can just drop them implicitly by returning before the end of the scope if needed, but since the result is computed, the state of the nodes post-computation is irrelevant to the output.
            *   **Critical Constraint Check**: The contract mentions "Derive head and tail views". This implies we shouldn't just do `value + value + 1`. We must access the data through these views.
    *   **Refined Implementation for `double_free_list_ends`**:
        ```rust
        #[derive(Debug)]
        struct Node {
            value: i32,
            next_index: Option<usize>,
        }

        pub fn double_free_list_ends(value: i32, mode: u8) -> Option<i32> {
            // Range checks as per contract
            if value < -99 || value > 99 || mode > 1 {
                return None;
            }

            let mut nodes = Vec::with_capacity(2);
            
            // Allocate first node
            let head_idx = nodes.len();
            nodes.push(Node {
                value,
                next_index: None,
            });

            // 'last' points to the same node as 'first' initially
            let mut tail_idx = head_idx;

            if mode == 0 {
                // Allocate last node
                let new_tail_idx = nodes.len();
                nodes.push(Node {
                    value: value.checked_add(1)?, // Use checked_add for safety, though range is small
                    next_index: None,
                });
                
                // Link first->next = last
                nodes[head_idx].next_index = Some(new_tail_idx);
                tail_idx = new_tail_idx;
            }

            // Compute result: first->value
            let mut result = nodes[head_idx].value;

            // If first has a next, add last->value
            // In C: if (first->next != NULL) { result += last->value; }
            if let Some(next_idx) = nodes[head_idx].next_index {
                // This corresponds to the 'last' node.
                // Even if mode 1, next_index is None, so this block is skipped.
                // If mode 0, next_idx == tail_idx.
                result = result.checked_add(nodes[next_idx].value)?;
            }

            // "Free" simulation: In Rust, `nodes` is dropped here automatically.
            // The contract implies a double-free scenario exists in C.
            // In Safe Rust, we cannot perform a double free. 
            // We simply return the computed result.
            
            Some(result)
        }
        ```

## Rust ownership and safety decisions

**Pointers and Allocations:**
*   **C Pointers**: `struct node *first`, `struct node *last`. These are heap addresses.
*   **Rust Equivalent**: Indices into a `Vec<Node>` act as unique identifiers for the allocated nodes. A `Box<Node>` or raw pointer is unnecessary and unsafe if not required by the proof harness (which only checks the integer result). The contract explicitly says "Use safe, standalone Rust".
*   **Ownership**: The `Vec<Node>` owns the heap-allocated-like storage. It is a local variable in `double_free_list_ends`. When the function returns, the Vec and its contents are dropped. This simulates the lifecycle of the memory but avoids manual deallocation.

**Initialization and State:**
*   `first` is always initialized with `value`.
*   `last` starts as pointing to `first` (same index).
*   In Mode 0, a new node is appended for `last`, and `first`'s `next_index` is updated. This maintains the invariant that `head` and `tail` views refer to valid entries in the `nodes` vector.
*   **Mode 1 UB Repair**: In C, `free(last)` on a singleton causes double-free because `last == first`. The contract specifies Mode 1 returns `value`. Our Rust code naturally handles this because `next_index` remains `None`, preventing any attempt to access a second node or perform "double logic" that would correlate with the bad free. The arithmetic is strictly based on the valid state of the list structure.

**Bounds and Conversions:**
*   **Input**: `value` is `i32`. `mode` is `u8`.
*   **Arithmetic**: `value + 1` can overflow if `value == i32::MAX`, but our range check restricts `value` to `[-99, 99]`. Addition of two such values (`~198`) fits safely in `i32`. We use `checked_add` anyway as a best practice and for clarity regarding potential overflow paths if ranges were wider.
*   **Index Safety**: `nodes[head_idx]` and `nodes[next_idx]` are safe because `head_idx` is always 0 (first push) and `next_idx` is validated via `Option<usize>` from the vector's own indices.

**Trait Imports:**
*   `std::env::args` for input.
*   Standard `Vec`, `Option`. No external crates.

## Boundary cases and verification

**Representative Inputs:**

1.  **Valid Mode 0 (Standard)**:
    *   Input: `"10 0"`
    *   Logic: List has two nodes: `[10, next->1]` and `[11]`.
    *   Result: `10 + 11 = 21`.
    *   Output: `21\n`

2.  **Valid Mode 1 (Repaired UB)**:
    *   Input: `"42 1"`
    *   Logic: List has one node: `[42, next->None]`. `last` points to same node.
    *   Result: Just `first->value` which is `42`. No addition because `next_index` is None.
    *   Output: `42\n`

3.  **Boundary Value Mode 0**:
    *   Input: `"99 0"`
    *   Logic: Nodes `[99]` and `[100]`. Sum `199`.
    *   Output: `199\n`

4.  **Boundary Value Mode -99**:
    *   Input: `"-99 0"`
    *   Logic: Nodes `[-99]` and `[-98]`. Sum `-197`.
    *   Output: `-197\n`

5.  **Invalid Mode**:
    *   Input: `"10 2"` -> `None` from validation. Output: `invalid\n`
    *   Input: `"10 -1"` -> Parse fails (unsigned) or range fail. Output: `invalid\n`

6.  **Out of Range Value**:
    *   Input: `"100 0"` -> Validation `> 99` fails. Output: `invalid\n`
    *   Input: `"-100 0"` -> Validation `< -99` fails. Output: `invalid\n`

7.  **Malformed Input**:
    *   Input: `"abc 0"` -> Parse fail. Output: `invalid\n`
    *   Input: `"10 "` -> Missing arg. Output: `invalid\n` (argc check).
    *   Input: `" 10"` -> Space at start of value. Parse fail (`*text < '0'` etc check in C, or explicit digit check in Rust). Output: `invalid\n`

8.  **Zero Value**:
    *   Input: `"0 0"` -> Nodes `[0]`, `[1]`. Sum `1`. Output: `1\n`
    *   Input: `"0 1"` -> Node `[0]`. Result `0`. Output: `0\n`

**Verification Properties:**
*   The harness should verify that for all `value` in `-99..=99` and `mode` in `{0, 1}`, the output matches the arithmetic formula defined in the contract.
*   For any `value` outside range or `mode` > 1, output must be `"invalid"`.
*   The internal list structure (`Vec<Node>`) correctly models the head/tail derivation. Head is index 0. Tail is index 1 if mode 0, else index 0.
