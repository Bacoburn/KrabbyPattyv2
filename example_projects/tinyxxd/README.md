# TinyXXD C-to-Rust target

This target uses the single-threaded TinyXXD 1.3.17 C CLI. The C source,
license, and authors file come from upstream revision
`da64dbf542cc27ba614e45fcaf82955fa4643d16`. [Upstream snapshot](https://github.com/xyproto/tinyxxd/tree/da64dbf542cc27ba614e45fcaf82955fa4643d16)

## Run the reference checks

From the repository root on Linux with GCC and Python 3.9+:

```bash
./translate-tinyxxd.sh --reference-only
```

The runner builds the pinned C source and exercises 41 cases. They cover
binary input, formatting flags, seek and length limits, reverse conversion,
file creation and truncation, reverse patching, and exit diagnostics.
Each case runs in a separate directory with deterministic inputs.

## Translate and compare

Run with Ollama and Rust with Clippy available. The defaults are
`qwen3.6:35b-a3b` for the plan and `qwen3-coder:30b` for the Rust file.
The [planner prompt](planner-prompt.md) asks for concrete recipes for
each format, argument precedence, file semantics, and Rust ownership.
Qwen3-Coder receives the generated plan for the first implementation
and for repairs.
Start with a 32K Ollama context so the source, plan, and generated code
can share a context window. If Ollama is serving on a custom port,
set `OLLAMA_HOST` or pass `--endpoint`.

```bash
./translate-tinyxxd.sh
```

Clippy compiles without unsafe code. Each case then compares stdout,
stderr, exit status, and file contents byte for byte against C. The
first mismatch goes back to the model as repair feedback. The runner
copies the four literal lookup tables into `tinyxxd_data.rs` so the
model can use the exact C data. It saves the plan in
`example_projects/generated/tinyxxd/translation-brief.md`. Changing the
planner prompt, its input, or planner settings refreshes the saved plan
the next time the runner generates Rust. After all
cases pass, it publishes `tinyxxd.rs`, `tinyxxd_data.rs`, and `tinyxxd`.
Use `--check-only` to verify a saved candidate without calling the models.
