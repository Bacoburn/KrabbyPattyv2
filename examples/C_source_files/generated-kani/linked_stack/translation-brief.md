Rust interface
`pub fn stack_step(stack: &mut Vec<i32>, push: Option<i32>) -> Option<i32>` is the sole public function. The harness calls this repeatedly after parsing each command for symbolic stacks of length 0–4. It replaces the C `main`’s loop, managing state via the mutable vector.

Observable behavior
The C program reads "push"/"pop" from stdin. Success: "push N" prints nothing; "pop" prints the value or "empty". Exit status 0 on success, 1 if malloc fails or invalid format/token occurs (invalid input/rejection). Errors print to stderr in C ("allocation failed\n").

Implementation
Map the C linked list (`struct node`) to a `Vec<i32>`. `stack_step` handles both push and pop logic. If `push` is `Some(v)`, it performs a `stack.push(v)` (analogous to allocation/insertion). It returns `None` as specified by the contract, mirroring the C side-effect of updating state without printing. If `push` is `None`, it performs a pop: if the stack is empty, return `None` (mapping to "empty" output conceptually, though output happens outside the pure function in Rust typically). For concurrency (not present here, but per instruction), one would specify workers and joins; since this is sequential, no synchronization is needed. The `Vec` handles memory management automatically.

Boundary cases
1. Empty stack pop: Stack length 0. Expected: Returns `None`, corresponding to "empty" output.
2. Push after capacity limit: Though `Vec` grows, overflow on extreme indices might panic in unsafe contexts, but safe `push` handles reallocation.
3. Invalid input: The C code breaks and returns status 1 for non-"push"/"pop" commands or failed integer parsing. The Rust interface abstracts this; the caller must handle command validation before calling `stack_step`.
4. Truncated reads: C checks `scanf` return value. Rust string parsing must handle `Err` from `str::parse::<i32>`.
