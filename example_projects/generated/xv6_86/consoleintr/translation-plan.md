1. Use the harness's InputAction directly.
2. Handle Ctrl-P, Ctrl-U, backspace, and delete before checking capacity.
3. Use wrapping counters. During Ctrl-U, peek only backwards through the uncommitted suffix and preserve a newline.
4. Normalize carriage return and commit on newline, Ctrl-D, or the 128th byte.
