# Demo script for the CS 487 final project

Target length: 6 minutes. Use the repository at `/Users/vansh/Development/open/projects/krabbypattyv2` on branch `vansh/openttd-saveload`.

## 1. Problem and target (60 seconds)

State the research question: whether execution feedback improves an AI-generated Rust reconstruction of a compiled game archive reader. Show the isolated OpenTTD save-container component and say plainly that game-state loading and MAP tile interpretation are out of scope.

## 2. Binary evidence (60 seconds)

```sh
python3 targets/openttd_save/prepare_target.py
python3 targets/openttd_save/run_ghidra_export.py --docker
head -3 targets/openttd_save/build/ghidra-evidence.txt
```

Expected: `functions: 11`, `program: save_scan_x86_64`, `language: x86:LE:64:default`. Explain that Ghidra's release has no ARM decompiler on this host, so the x86_64 build of the same component is analyzed in an AMD64 container.

## 3. Harness and fixtures (60 seconds)

```sh
python3 targets/openttd_save/generate_fixtures.py
python3 targets/openttd_save/evaluate.py --suite dev
python3 targets/openttd_save/evaluate.py --suite hidden
```

Expected: 9 dev fixtures and 5 hidden fixtures, all verdicts matching the human-written control. Show the bipartite rule: C sanitizer crash plus Rust structured rejection is a security win.

## 4. A/B result (120 seconds)

Open `/Users/vansh/Development/open/projects/krabbypattyv2/targets/openttd_save/experiments/ab-latest/experiment.json` and show these facts:

| Item | A | B |
| --- | --- | --- |
| Attempts used | 1 | 4 |
| Tokens | 7,497 | 25,799 |
| Hidden functional bugs | 1 | 0 |
| Hidden true equivalence | 1 | 1 |
| Hidden security wins | 2 | 2 |

Show the single verdict change: `hidden_multi_chunk`, `functional_bug` to `latent_hardened`. Then show the caveat: B still had 2 dev mismatches and used 18,302 more tokens, so feedback is confounded with extra inference.

## 5. Proof and limits (90 seconds)

```sh
python3 targets/openttd_save/verify_proof.py \
  --candidate targets/openttd_save/experiments/ab-latest/candidate_A.rs \
  --output targets/openttd_save/build/kani-demo.log
```

Expected: `VERIFICATION:- SUCCESSFUL`. State that this proves a tag-rejection property only. Mention no fuzzing campaign, no third condition, one model, one run, and an isolated component rather than the shipping binary.

## 6. Close (30 seconds)

The durable contribution is the reproducible harness and evidence trail. The A/B observation is narrow and honestly bounded. Point to `/Users/vansh/Development/open/projects/krabbypattyv2/WORKLOG.md` for the full commit and verification history.
