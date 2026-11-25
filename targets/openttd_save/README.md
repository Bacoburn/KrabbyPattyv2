# OpenTTD save-container target

This directory holds the bounded OpenTTD target for the binary-to-Rust
reconstruction experiment. It was selected from the team discussion that
assigned OpenTTD save and map loading to Vansh and basic program binaries to
Ron. The first slice is the save-container and chunk-directory front end.
MAP tile interpretation and full save-game state loading are explicitly out
of scope for this slice.

## What is here

| File | Role |
| --- | --- |
| `save_scan.c` | Isolated C reference scanner, compiled stripped for binary-first analysis and instrumented for the oracle. |
| `generate_fixtures.py` | Ten deterministic valid and malformed savegame fixtures. |
| `evaluate.py` | Bipartite differential harness with binary stdin and JSONL results. |
| `candidate.rs` | Human-written safe Rust control used to prove the harness works, not a model result. |
| `contract.md` | Interface and acceptance policy handed to the reconstruction model. |
| `proof.rs` | Kani harness shape for a generated candidate. |

## Run

```sh
cc -std=c11 -Wall -Wextra -Werror -fsyntax-only targets/openttd_save/save_scan.c
python3 targets/openttd_save/generate_fixtures.py
python3 targets/openttd_save/evaluate.py
```

`evaluate.py` writes `results.jsonl` beside itself. It exits nonzero if any
fixture receives an unexpected verdict.

## Verdict policy

| C oracle | Rust candidate | Verdict |
| --- | --- | --- |
| Clean, exit 0 | Clean, identical bytes | `true_equivalence` |
| Clean, exit 0 | Structured rejection | `latent_hardened` |
| Sanitizer fault, crash or timeout | Structured rejection, exit 0 | `security_win` |
| Any clean result | Panic, timeout or mismatch | `functional_bug` or `rust_robustness_bug` |

A parser that rejects everything can look robust while being useless. Valid
fixtures must reach `true_equivalence`; malformed fixtures are the only place
where rejection is a success.

## Evidence and limits

Format facts come from the OpenTTD repository documentation and saveload
source, not from a running OpenTTD instance. `save_scan.c` is an isolated
reference modeled on that documented format, so the binary handed to the
model is this component, not an unmodified OpenTTD binary. That distinction
must be stated in the report. Kani is not installed locally, so `proof.rs`
is checked structurally until a verifier run is available.
