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
| `prepare_target.py` | Builds the stripped target and instrumented oracle, then records hashes and binary evidence. |
| `generate_fixtures.py` | 14 deterministic fixtures, split into 9 dev and 5 hidden. |
| `evaluate.py` | Bipartite differential harness with binary stdin and JSONL results. |
| `candidate.rs` | Human-written safe Rust control used to prove the harness works, not a model result. |
| `contract.md` | Interface and acceptance policy handed to the reconstruction model. |
| `proof.rs` | Kani harness shape for a generated candidate. |

## Run

```sh
cc -std=c11 -Wall -Wextra -Werror -fsyntax-only targets/openttd_save/save_scan.c
python3 targets/openttd_save/generate_fixtures.py
python3 targets/openttd_save/prepare_target.py
python3 targets/openttd_save/run_ghidra_export.py --docker
python3 targets/openttd_save/verify_proof.py
python3 targets/openttd_save/evaluate.py --suite dev
python3 targets/openttd_save/evaluate.py --suite hidden
```

`prepare_target.py` writes `build/save_scan_stripped`, `build/save_scan_oracle`,
`build/save_scan_x86_64` and `build/target-manifest.json`. The stripped binary
is the model-visible artifact; the oracle and original source stay
evaluation-side. The x86_64 build exists only for analysis tooling.

Ghidra 12.2 ships no native ARM decompiler on macOS, and its Linux release has
no ARM decompiler either. Use `--docker` with an x86_64 target and an AMD64
`eclipse-temurin:25-jdk` container. That path exports decompiled functions to
`build/ghidra-evidence.txt`. Running without `--docker` on this host analyzes
the ARM binary but cannot decompile it.

`evaluate.py` writes `results-dev.jsonl` or `results-hidden.jsonl` beside
itself. It exits nonzero if any fixture receives an unexpected verdict.
Development fixtures may be shown to the reconstruction model. Hidden
fixtures are scored only after the candidate is frozen; using them for repair
turns them into development data and requires a fresh held-out set.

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
must be stated in the report. Kani 0.68.0 is installed under `~/.cargo/bin` with its toolchain under
`~/.kani`; `verify_proof.py` writes `build/kani-report.log`. The verified run
reported `VERIFICATION:- SUCCESSFUL` for the human-written control. The human
`candidate.rs` proves the harness works; it is not a model reconstruction and
must not be reported as one.
