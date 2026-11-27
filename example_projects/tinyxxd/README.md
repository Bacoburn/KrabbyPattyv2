# TinyXXD C-to-Rust target

This target uses the single-threaded TinyXXD 1.3.17 C CLI. The C source,
license, and authors file come from upstream revision
`da64dbf542cc27ba614e45fcaf82955fa4643d16`. [Upstream snapshot](https://github.com/xyproto/tinyxxd/tree/da64dbf542cc27ba614e45fcaf82955fa4643d16)

## Run the reference checks

From the repository root on Linux with GCC and Python 3.9+:

```bash
./translate-tinyxxd.sh --reference-only
```

The runner builds the pinned C source and exercises 55 cases. They cover
binary input, formatting flags, seek and length limits, reverse conversion,
file creation and truncation, reverse patching, and exit diagnostics.

## Translate and compare

Run with Ollama and Rust with Clippy available. The defaults are
`qwen3.6:35b-a3b` for planning and `qwen3-coder:30b` for translation.
The [planner prompt](planner-prompt.md) asks for a detailed handoff for each
chunk using its C functions, fixed Rust interface, and check coverage.
If Ollama is serving on a custom port, set `OLLAMA_HOST` or pass `--endpoint`.

Start with the plain hex formatter.

```bash
./translate-tinyxxd.sh --through plain
```

Run the full workflow to continue through reverse decoding, C include
formatting, normal hex, bits, little-endian hex, and CLI integration.

```bash
./translate-tinyxxd.sh
```

Each chunk gets up to 10 translation attempts by default. Override the
limit with `--attempts N`. Clippy compiles each candidate with unsafe code
forbidden. The first compiler failure or C comparison mismatch goes back
to the model for repair. Each formatter and decoder has a dedicated test
driver. The assembled CLI must pass all 55 cases for stdout, stderr, exit
status, and file contents.

The runner caches plans in `example_projects/generated/tinyxxd/plans/`
and checkpoints passing modules under `src/` in that directory. A retry
of the same command rechecks and reuses passing modules. The final pass
publishes the `tinyxxd` executable alongside `src/`. Use
`--check-only --through plain` to recheck the first chunk or
`--check-only` to verify the full port without model requests.
