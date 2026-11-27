# Mister Queen C-to-Rust workflow

The [C reference](../misterqueen/) is Michael Fogleman's MIT-licensed
Mister Queen engine at upstream revision `24c402a8cb31c1dfa432c54d60a3b541f1472096`.
Qwen 3.6 writes a separate plan for each module starting with bitboards.
The [planner instructions](planner-prompt.md) ask it to trace the actual C
implementation, dependencies, invariants, edge cases, and verification.
Qwen3-Coder receives that plan together with the same C source and
[Rust interfaces](interfaces.md) and returns the corresponding Rust module.

## Run the workflow

Use Linux with Python 3.9+, GNU Make, GCC, and Rust with Clippy.
With Ollama running, start with the bitboard module from the repository root.

```bash
./translate-project.sh --through bitboard
```

Continue through board setup, make/unmake, and legal move generation with
the same command and a later stage. The defaults are `qwen3.6:35b-a3b` for
planning and `qwen3-coder:30b` for Rust.

```bash
./translate-project.sh --through movegen
```

Run `./translate-project.sh` to continue through evaluation, tables,
opening book, search, and the UCI loop. Use `--endpoint` if needed.
The script also understands `TRANSLATOR_ENDPOINT` and `OLLAMA_HOST`.
Use `--model` and `--planner-model` to choose other installed models.
Ollama controls the planner's output length by default. Use
`--planner-max-tokens` to set an explicit cap. The loaded model context
needs room for the module's C source, interfaces, plan, and Rust reply.
Repair requests also include the previous candidate. `ollama ps` shows
the loaded context during a request.

The default output directory is `example_projects/generated/misterqueen-models/`.
Each module's instructions are saved under `plans/<module>.md`, and
passing Rust modules are saved under `src/`. Later runs recheck saved
modules and reuse the saved plans for unfinished modules when the
planner prompt, input, and settings match. Otherwise they regenerate
the affected plan before requesting Rust.
`verification.log` shows the latest run's checks and repair diagnostics.
Use a fresh `--output-dir` to compare model settings. A full pass
publishes `misterqueen-rust` and its Rust entry point.

## Check parity with the C engine

- The bitboard stage compares 108,697 outputs with C, including every
  relevant blocker pattern for bishops and rooks, leaper attacks,
  hash keys, and the seeded PRNG. Literal magic and shift tables are
  copied from the C source into a generated data file. The model
  translates the engine logic using those tables.
- The move-generation stage runs the same four FEN positions and depths
  as the C perft driver. The expected node counts are 197,281, 97,862,
  43,238, and 422,333. The Rust check also verifies that the traversals
  restore the board.
- The UCI stage compares the engine handshake and three forced-mate
  sessions, including a position built by replaying UCI moves. It compares
  the selected move independently of timing and total search nodes.

Use `./translate-project.sh --check-only` after a complete translation to
recheck the crate without model calls. The checks exercise specific
positions and protocol sessions. The initial port covers standard UCI
play and keeps the upstream PGN book builder and diagnostic commands
outside that scope.
