# CS 487 final project: OpenTTD save-container reconstruction

Generated from the recorded experiment at 20261126T054536Z. This is a research report artifact, not a submission draft for the professor.

## Research question

Does execution-guided revision improve the functional accuracy and malformed-input robustness of an AI-generated Rust reconstruction of a compiled game archive reader?

This experiment uses a bounded slice of the OpenTTD save loader. The component reads the outer container and chunk directory. Game-state loading and MAP tile interpretation are out of scope. The C reference is an isolated component modeled on OpenTTD's documented format. It is not an unmodified OpenTTD binary.

## Method

| Item | Value |
| --- | --- |
| Endpoint | `http://127.0.0.1:8000/v1` served by Splash |
| Model | `unsloth/Qwen3.8-Flash-Next-UD-Q2_K_XL:UD-Q2_K_XL` |
| Request settings | `reasoning_effort=none`, temperature 0, max 8192 tokens per attempt |
| Prompt | frozen, sha256 `5cb772abbfa2a637` |
| Fixtures | 9 dev, 5 hidden, generated deterministically |
| Analysis evidence | Ghidra headless export, 11 functions, 0 decompilation failures |
| Conditions | A: compiler repair only. B: same initial prompt plus dev-test failure feedback |
| Attempt budget | 4 per condition |
| Scoring | bipartite verdicts on the same frozen hidden suite |

A structured Rust rejection on a malformed input that faults the sanitized C oracle is a `security_win`, not a differential failure. Valid fixtures must still match byte for byte to earn `true_equivalence`.

## Results

| Condition | Attempts used | Tokens | Hidden verdicts | Kani |
| --- | ---: | ---: | --- | --- |
| A | 1 | 7,497 | functional_bug 1, latent_hardened 1, security_win 2, true_equivalence 1 | SUCCESSFUL |
| B | 4 | 25,799 | latent_hardened 2, security_win 2, true_equivalence 1 | SUCCESSFUL |

B had 2 unresolved dev mismatches after its final attempt. A had 0 scored dev feedback by design, because condition A receives no behavioral feedback.

The only hidden verdict change was `hidden_multi_chunk`: A produced `functional_bug`, B produced `latent_hardened`. No other hidden fixture changed verdict. Both final candidates compiled as safe Rust and their Kani reports contain `VERIFICATION:- SUCCESSFUL`. Candidate hashes are `60900b8215d6361a` for A and `1f83b7230dd84149` for B.

## Interpretation

Feedback removed one hidden functional bug in this paired run. That is a positive but narrow observation. B used 18,302 more tokens and three extra inference turns, so the result does not separate feedback quality from additional inference time. B still failed two development cases, and the hidden suite has only five fixtures. This is not evidence that the reconstruction is equivalent to the reference or that vulnerabilities were eliminated.

The stronger result is methodological: the harness now supports binary stdin, a dev/hidden split, bipartite verdicts, per-attempt progress, saved prompts and responses, and Kani verification of generated candidates.

## Threats to validity

1. One paired run, one model, one target. No repeated trials in fresh contexts.
2. Extra inference time in B is confounded with feedback.
3. The target is an isolated C component modeled on the documented format, not the shipping OpenTTD binary.
4. No coverage-guided fuzzing campaign and no ASan-instrumented Rust candidate were part of this A/B run.
5. The Kani harness checks a tag-rejection property. It does not prove full parser equivalence.
6. The human-written control candidate proves the harness works. It is not a model result.
7. The model may have seen public format documentation during training. The defensible claim is source withheld during the experiment.

## Reproduction

```sh
cd /Users/vansh/Development/open/projects/krabbypattyv2
python3 targets/openttd_save/prepare_target.py
python3 targets/openttd_save/generate_fixtures.py
python3 targets/openttd_save/evaluate.py --suite dev
python3 targets/openttd_save/evaluate.py --suite hidden
python3 targets/openttd_save/run_ab_experiment.py \
  --endpoint http://127.0.0.1:8000/v1 \
  --model 'unsloth/Qwen3.8-Flash-Next-UD-Q2_K_XL:UD-Q2_K_XL' \
  --attempts 4 --max-tokens 8192 --evidence-limit 6000 --timeout 1800
python3 targets/openttd_save/verify_proof.py \
  --candidate targets/openttd_save/experiments/ab-latest/candidate_A.rs \
  --output targets/openttd_save/build/kani-report-A.log
```

## Evidence index

| Evidence | Absolute path |
| --- | --- |
| Experiment record | `/Users/vansh/Development/open/projects/krabbypattyv2/targets/openttd_save/experiments/ab-latest/experiment.json` |
| Condition A source | `/Users/vansh/Development/open/projects/krabbypattyv2/targets/openttd_save/experiments/ab-latest/candidate_A.rs` |
| Condition B source | `/Users/vansh/Development/open/projects/krabbypattyv2/targets/openttd_save/experiments/ab-latest/candidate_B.rs` |
| Hidden verdicts A | `/Users/vansh/Development/open/projects/krabbypattyv2/targets/openttd_save/experiments/ab-latest/hidden-A.jsonl` |
| Hidden verdicts B | `/Users/vansh/Development/open/projects/krabbypattyv2/targets/openttd_save/experiments/ab-latest/hidden-B.jsonl` |
| Dev feedback B | `/Users/vansh/Development/open/projects/krabbypattyv2/targets/openttd_save/experiments/ab-latest/dev-B.jsonl` |
| Kani A | `/Users/vansh/Development/open/projects/krabbypattyv2/targets/openttd_save/build/kani-full-A.log` |
| Kani B | `/Users/vansh/Development/open/projects/krabbypattyv2/targets/openttd_save/build/kani-full-B.log` |
| Ghidra evidence | `/Users/vansh/Development/open/projects/krabbypattyv2/targets/openttd_save/build/ghidra-evidence.txt` |
| Work log | `/Users/vansh/Development/open/projects/krabbypattyv2/WORKLOG.md` |
