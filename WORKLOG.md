# CS 487 final project work log

Purpose: one durable record of the project work in this repository. Read this
before resuming; verify live git state rather than trusting the table alone.

Last verified: 2026-11-25 by local git read-back, 33/33 unittest run, 9/9 dev
verdicts, 5/5 hidden verdicts, Kani proof success, 11 decompiled functions and 35/35 unittest run.

## Decisions and their evidence

| Decision | Evidence | Outcome |
| --- | --- | --- |
| Keep one bounded archive/container reader as the core | Submitted proposal and both research PDFs | One Rust reconstruction, differential testing, malformed-input analysis |
| Use OpenTTD save and map loading | Pasted Discord conversation with Ron: save and map loading assigned to Vansh, basic binaries to Ron | OpenTTD save-container slice is the active target |
| Start with the save-container and chunk-directory front end | OpenTTD `docs/savegame_format.md` and `src/saveload/saveload.cpp` | MAP tile interpretation and save-game state loading deferred |
| Treat C undefined behavior as non-goal behavior | Both research PDFs | Bipartite verdicts in `evaluate.py`; Rust rejection of a C-faulting input is `security_win` |
| Keep a Quake PAK fallback | Research plan recommended PAK first | `vansh/pak-reader` branch, not pushed |
| Keep the human-written Rust control separate | Contract and README | `candidate.rs` proves the harness only; it is never a model result |

## Commit record

| Date | Branch | Commit | Work | Verification | Remote |
| --- | --- | --- | --- | --- | --- |
| 2026-10-08 | artifact only | n/a | One-page proposal PDF and LaTeX | 13 content checks passed | submitted by user |
| 2026-11-24 | `vansh/contributions` | `f856b82` | `checked_product` C-to-Rust hardening example | strict C compile, 8 boundary cases, suite green | pushed |
| 2026-11-25 | `vansh/contributions` | `4e0fa1c` | `checked_divide` example with Kani proof shape | strict C, 9 cases, Rust semantics matched C | pushed |
| 2026-11-25 | `vansh/contributions` | `be9262c` | Corpus structure regression test | 28/28 suite, ad-hoc positive and negative controls | pushed, remote HEAD verified |
| 2026-11-25 | `vansh/pak-reader` | `08b1cc3` | PAK reader target scaffolding | strict C compile, deterministic fixtures | local only |
| 2026-11-25 | `vansh/openttd-saveload` | `541eaf5` | OpenTTD save-container target, 9 fixtures, bipartite harness, contract, Kani shape | strict C, 9/9 verdicts, 31/31 suite, ad-hoc script | local only |
| 2026-11-25 | `vansh/openttd-saveload` | `36bfb9d` | Dev/hidden split to 14 fixtures, target preparation script, expanded regression tests | 9/9 dev, 5/5 hidden, 32/32 suite | local only |
| 2026-11-25 | `vansh/openttd-saveload` | `36b3742` | Kani proof runner and Ghidra evidence export | Kani `VERIFICATION:- SUCCESSFUL`, 33/33 suite | local only |
| 2026-11-25 | `vansh/openttd-saveload` | `2c1b9d3` | AMD64 container path, x86_64 analysis target, toolchain docs | 11 functions decompiled, 0 failures, 33/33 suite | local only |
| 2026-11-25 | `vansh/openttd-saveload` | `40eee22` | Record installed toolchain and verification evidence | source-of-truth update | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `980cd45` | Paired A/B runner, score-only evaluation, first local oMLX run | A compiled in 2 attempts; hidden: 2 functional bugs, 2 Rust robustness bugs, 1 oracle fault unmatched; B exhausted 4 attempts without compiling; 33/33 suite | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `bc2c7fb` | LFM3 retry with 32768-token budget and 6000-char evidence prompt | A and B both compiled in 4 attempts; identical hidden failure distribution: 2 functional bugs, 2 Rust robustness bugs, 1 oracle fault unmatched | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `72ddda2` | Record retry result and dev feedback evidence | work log update | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `10e696f` | Raise A/B warmup to 128 tokens | ad-hoc stub verified reasoning-only warmup | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `e446314` | Log reasoning-only model responses as failed attempts | ad-hoc stub: 2 attempts logged, no abort | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `50eb460` | Regression tests for fenced code extraction and no-answer handling | 35/35 suite | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `56a7ac6` | Record A/B regression test coverage | work log update | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `648311b` | Record Splash A/B HTTP timeout | work log update | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `e87f002` | Per-attempt progress checkpoints in A/B runner | ad-hoc stub: 2 no-answer and 1 compiled checkpoints; 35/35 suite | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `f36d653` | Send `reasoning_effort=none` in A/B requests | live Splash probe: 0 reasoning tokens; ad-hoc payload check; 35/35 suite | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `b869a72` | Successful Splash A/B pilot with reasoning disabled | A and B compiled; hidden: 1 true_equivalence, 2 latent_hardened, 2 security_win; both Kani proofs SUCCESSFUL | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `924399d` | Full 4-attempt A/B experiment on Splash | A: 1 functional bug, 1 true equivalence, 1 latent hardened, 2 security wins; B: 0 functional bugs, 1 true equivalence, 2 latent hardened, 2 security wins; both Kani proofs SUCCESSFUL | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `8c08a39` | Generate report and demo artifacts from experiment evidence | numbers read from `experiment.json`; paths verified | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `7811c1d` | Record report artifacts | work log update | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `ae08fd4` | Format evidence numbers in report artifacts | ad-hoc report verification passed | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `3c65952` | Merge `origin/main` into feature branch locally | clean ort merge, no conflicts; 38/38 suite; push held | local only |
| 2026-11-26 | `vansh/openttd-saveload` | `391a6fc` | Merge two newer `origin/main` commits and push feature branch | clean ort merge; 38/38 suite; `origin/vansh/openttd-saveload` verified at `391a6fc` | pushed |
| 2026-11-26 | `main` and feature | `391a6fc` | Fast-forward `main` to feature and push `main` | 38/38 suite on `main`; `origin/main` verified at `391a6fc` | pushed |
| 2026-11-26 | `main` | `08ac0e2` | Record final merge and push | work log update; `origin/main` verified at `08ac0e2` | pushed |
| 2026-11-26 | `fix/barrier-portability` | `c20fc6a` | Replace nonportable `pthread_barrier_t` with mutex/condvar barrier | regression test first red then green; 40/40 suite; 135 sanitized C runs, 0 failures | local only |

## Current artifacts

All paths are absolute under `/Users/vansh/Development/open/projects/krabbypattyv2`.

| Path | Role |
| --- | --- |
| `targets/openttd_save/save_scan.c` | Isolated C save-container reference |
| `targets/openttd_save/generate_fixtures.py` | 9 dev and 5 hidden fixtures |
| `targets/openttd_save/evaluate.py` | Bipartite harness, `--suite dev|hidden|all` |
| `targets/openttd_save/prepare_target.py` | Stripped target, sanitized oracle, hash manifest |
| `targets/openttd_save/candidate.rs` | Human-written safe Rust control |
| `targets/openttd_save/contract.md` | Reconstruction interface and policy |
| `targets/openttd_save/proof.rs` | Kani proof shape |
| `targets/openttd_save/README.md` | Scope, verdicts, evidence limits |
| `tests/test_openttd_target.py` | Target regression tests |
| `targets/openttd_save/build/` | Generated binaries and manifest, gitignored |
| `targets/openttd_save/results-*.jsonl` | Generated verdict receipts, gitignored |

Earlier evidence lives outside this repo:

| Path | Role |
| --- | --- |
| `/Users/vansh/Development/_hermes-artifacts/2026-10-08-cs487-project-proposal/` | Submitted proposal, notes, verification receipt |
| `/Users/vansh/.hermes/attachments/CS 487 Final Project — Research Direction and Execution Plan.pdf` | Nov 4 research plan |
| `/Users/vansh/.hermes/attachments/Cybersecurity Course Project Plan.pdf` | Broader architecture research |
| `/Users/vansh/.hermes/attachments/pasted_content_2026-11-25_08-11-13-119_530889.txt` | Pasted Discord conversation with Ron |

## Installed toolchain

| Tool | Version or build | Location |
| --- | --- | --- |
| Kani | 0.68.0, nightly-2026-08-21 toolchain | `~/.cargo/bin`, `~/.kani` |
| JDK | Temurin 25.0.5.1 | `/opt/homebrew/opt/openjdk@25` |
| Ghidra | 12.2 PUBLIC 2026-10-16 | `/Users/vansh/Development/open/infra/tools/ghidra_12.2_PUBLIC` |
| Docker image | `eclipse-temurin:25-jdk`, AMD64 | local Docker cache |

Ghidra's release has no ARM decompiler on macOS or Linux. `run_ghidra_export.py
--docker` therefore analyzes an x86_64 build of the same component in an AMD64
container and writes `build/ghidra-evidence.txt`.

## Held work

1. Push `vansh/openttd-saveload` and `vansh/pak-reader` only with explicit approval. No PR has been opened.
2. Run Kani on each generated candidate. The control proof passes; model outputs still need their own runs.
3. Feed `build/ghidra-evidence.txt` into the model-visible workspace for an actual reconstruction run. The export itself is done.
4. A/B runner and two LFM3 runs are complete. Neither condition produced a correct hidden verdict, and feedback did not change the outcome. Bigger models could not load under oMLX: `Qwen3.8-Flash-Next-UD-Q2_K_XL` needed 15.3 GB and `Inkling-2-Mini-oQ4e-mtp` needed 17.16 GB. Splash now serves the original Flash model at `http://127.0.0.1:8000/v1` with an 18 GB cap; three earlier Splash starts failed for missing draft, memory pressure, and a 16 GB cap short by about 200 MB. The first Splash A/B attempt aborted because a reasoning-only response had no final content; the runner now logs such responses as failed attempts. The rerun (`proc_100d22fc60de`) exited with `socket.timeout` after a 900 s HTTP request and wrote no new artifacts; Splash itself stayed healthy at `http://127.0.0.1:8000/v1`. The 1-attempt pilot (`proc_ff3cb7050372`) then spent all 8192 tokens on reasoning in both conditions and emitted no Rust source; a live probe showed `reasoning_effort=none` reduces that to 0 reasoning tokens. The 1-attempt pilot with reasoning disabled produced compiling candidates in both conditions with identical hidden verdicts (1 true equivalence, 2 latent hardened, 2 security wins), and both passed Kani. B saw one dev failure but had no remaining attempt, so the pilot did not demonstrate a benefit from feedback. The full 4-attempt run did show one measurable effect: A left `hidden_multi_chunk` as a functional bug while B improved it to `latent_hardened`. B used 25,799 tokens versus A's 7,497 and still had two unresolved dev failures, so the gain is narrow and confounded by extra inference.
5. Interpret MAP chunk tile data if the scope extends beyond the container front end.
6. State in the report that `save_scan.c` is an isolated component modeled on the documented OpenTTD format, not an unmodified OpenTTD binary.

## Evidence boundaries

- `candidate.rs` is a human-written control. Passing it proves the harness works, not that a model reconstructed anything.
- Generated binary hashes in `target-manifest.json` are per-build and can change with the output path.
- Discord DMs were not directly readable through the managed bot. The pasted conversation is the source for the OpenTTD decision.
- The PAK branch is an alternative, not the active target.

- The requested model `Qwen3.8-Flash-Next-UD-Q2_K_XL` needs 15.3 GB against a 10.9 GB Metal budget. No replacement model ID was confirmed before the clarification timed out; `LFM3-1.7B-calibrated-oQ8e` was used as a labeled fallback, not as the user's choice.
- The A/B result is a failed reconstruction run, not evidence that feedback is useless. The model's first attempts spent about 7k reasoning tokens and produced truncated source.
