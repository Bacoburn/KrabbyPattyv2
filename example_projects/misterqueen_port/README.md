# Mister Queen C-to-Rust workflow

The [C reference](../misterqueen/) is Michael Fogleman's MIT-licensed
Mister Queen engine at upstream revision `24c402a8cb31c1dfa432c54d60a3b541f1472096`.
The port starts with a Rust bitboard module that preserves the C attack
tables, Zobrist keys, and PRNG. The [module interfaces](interfaces.md)
define how the later modules fit together.

## Run the workflow

Use Linux with Python 3.9+, GNU Make, GCC, and Rust with Clippy.
From the repository root, run the verified seed without an Ollama server.

```bash
./translate-project.sh --through bitboard --check-only
```

With Ollama running, continue through board setup, make/unmake, and legal
move generation. The defaults are `qwen3.6:35b-a3b` for the project brief
and `qwen3-coder:30b` for Rust.

```bash
./translate-project.sh --through movegen
```

Run `./translate-project.sh` to continue through evaluation, tables,
opening book, search, and the UCI loop. Use `--endpoint` if needed.
The script also understands `TRANSLATOR_ENDPOINT` and `OLLAMA_HOST`.
Use `--model` and `--planner-model` to choose other installed models.
The loaded model context needs room for a module's C source, the interfaces,
and the Rust reply. Repair requests also include the previous candidate.
`ollama ps` shows the loaded context during a request.

Each passing module is saved to `example_projects/generated/misterqueen/src/`.
The next run rechecks saved modules and requests only missing modules.
Review a failed saved module in that directory before rechecking it or
use `--output-dir` to start in a separate directory. The most recent
run writes `verification.log` alongside the cached project brief.
A full pass publishes `misterqueen-rust` and its Rust entry point.

## Check parity with the C engine

- The bitboard stage compares 108,697 outputs with C, including every
  relevant blocker pattern for bishops and rooks, leaper attacks,
  hash keys, and the seeded PRNG.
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
