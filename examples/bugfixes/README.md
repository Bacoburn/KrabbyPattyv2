# C-to-Rust bug-fix examples

Each of the ten examples contains a buggy C program with a purpose comment
and `cases.json` with its intended stdout, stderr, and exit status. The
cases exercise failures such as overlapping copies, stale buffer contents,
missing cleanup, and UTF-8 truncation. The included C runs use defined
behavior to make the logical errors observable.

The [hardening set](../hardening/) contains ten additional C programs with
working baselines and manual safety obligations. Select it with `--hardening`
to generate Rust that preserves the tested behavior.

## Generate and verify Rust fixes

From the repo root in WSL, with Ollama running:

```sh
./bugfix.sh batch_index
./bugfix.sh batch_index overlap_copy
```

The shortcut uses Ornith 1.5 9B for the brief and Qwen 3.8 27B for Rust. It
reuses passing results under `examples/bugfixes/generated-ornith-qwen38/`
and generates missing ones. Omit the example names to run all ten. Pass
an extra flag such as `--output-dir` to override a preset value.

Run the agent directly to use its built-in model and output defaults:

```sh
python3 -m examples.bugfixes.agent --reasoning-effort none --max-tokens 2048
```

The agent defaults to `qwen2.5-coder:14b` for briefs and
`hf.co/ornith-ai/Ornith-1.5-9B-GGUF:Q5_K_M` for Rust. Override the model
tags with `--planner-model` and `--model`. Both requests use the same
`--endpoint` (default `http://127.0.0.1:11434/v1`). Set
`--planner-reasoning-effort` and `--planner-max-tokens` to control the
brief request. The existing `--reasoning-effort` and `--max-tokens` apply
to Rust generation. Use a reasoning setting supported by the selected model.

Use `--fallback-model MODEL` to switch translators if a Rust request times
out. The fallback receives the same brief and handles the remaining Rust
attempts for that example. Both translators use the same
`--reasoning-effort`, `--max-tokens`, and `--model-timeout` settings.

The agent first confirms each C program matches a baseline case and
reproduces the bug on another case. It then asks Qwen to read the C code
and write a separate brief for each example. It collects the briefs
before switching to Ornith, which receives the original C and its brief.
Compiler diagnostics and failures on the baseline and bug case can
trigger repairs. For a compiler failure, the agent tries one single-span
edit marked machine-applicable by `rustc` before requesting another model
response. The resulting code still has to compile and pass the same checks.
The remaining cases are held back until the end.

A candidate is saved after every case passes. For example, the overlap
copy result appears at `examples/bugfixes/generated/overlap_copy/overlap_copy.rs`
with its Qwen brief in `translation-brief.md` in the same directory.
Rerunning checks existing results locally and generates the missing
ones. Use a different `--output-dir` for a fresh model comparison.

Pass one or more example directory names to generate or recheck a subset:

```sh
python3 -m examples.bugfixes.agent overlap_copy batch_index --reasoning-effort none --max-tokens 2048
python3 -m examples.bugfixes.check overlap_copy batch_index
```

Omit the example names to run the whole corpus. The links below show the
directory name for each example.
Pass the same `--output-dir` to both commands when using a custom
directory. The checker uses the expected outcomes as the specification
and can confirm when Rust intentionally differs from C. C runs under
UBSan, and Rust compilation forbids unsafe code. Run generated programs
in an isolated development environment.

| Example | Behavior under test |
| --- | --- |
| [In-place overlapping byte copy](overlap_copy/) | Copy the original bytes even when ranges overlap. |
| [Off-by-one record index](batch_index/) | Accept only published slots. |
| [Import error bypasses buffer cleanup](release_on_error/) | Release the scratch buffer on either exit path. |
| [Saved view aliases a reused record](record_snapshot/) | Preserve the earlier record after buffer reuse. |
| [Reused field retains stale suffix](stale_suffix/) | Replace the entire tag, including with an empty value. |
| [Fixed input buffer loses the rest of a record](line_capacity/) | Emit the complete input line. |
| [Frame admission ignores the footer](payload_footer/) | Count the footer against capacity. |
| [Partial sensor read publishes unused slots](short_read/) | Use only the received portion of the buffer. |
| [Preview truncates in the middle of UTF-8](utf8_preview/) | Limit the preview by Unicode scalar value. |
| [Binary tag compared as a C string](binary_tag/) | Compare every byte, including bytes after a NUL. |
