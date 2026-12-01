# Translation and verification harness

This guide applies to the standalone C11 to Rust 2021 CLI (`translator.py`). The project-specific targets have their own commands, execution contracts and, where applicable, proof harnesses. Use trusted, self-contained source files and run both paths in an isolated environment: the harness compiles and executes the supplied programs. A temporary directory and `-F unsafe-code` are not a sandbox.

## Contents

<!-- generated:toc -->
- [Verify an existing candidate without a model](#verify-an-existing-candidate-without-a-model)
  - [Compare two candidates or two models](#compare-two-candidates-or-two-models)
  - [Four fixture families, each proven passable before any rate about it means anything](#four-fixture-families-each-proven-passable-before-any-rate-about-it-means-anything)
- [Keep references fixed across repairs](#keep-references-fixed-across-repairs)
  - [What the notes do and do not cover](#what-the-notes-do-and-do-not-cover)
  - [The contract has to cover the inputs that do not parse](#the-contract-has-to-cover-the-inputs-that-do-not-parse)
  - [Measuring an arm instead of inferring from one run](#measuring-an-arm-instead-of-inferring-from-one-run)
  - [Two runs hit the 2500-token cap; none hit it in the 5000-token batch](#two-runs-hit-the-2500-token-cap-none-hit-it-in-the-5000-token-batch)
  - [The trait-scope failure had a documentation source after all](#the-trait-scope-failure-had-a-documentation-source-after-all)
  - [One run at the new digest compiled first try, which is not a measurement](#one-run-at-the-new-digest-compiled-first-try-which-is-not-a-measurement)
  - [Sixteen checked-divide runs at 20,000 tokens](#sixteen-checked-divide-runs-at-20000-tokens)
  - [Offline re-grade: 3 of 16 runs passed both splits](#offline-re-grade-3-of-16-runs-passed-both-splits)
  - [The re-grade is a command now, not a procedure](#the-re-grade-is-a-command-now-not-a-procedure)
  - [A launcher error was almost recorded as a model result](#a-launcher-error-was-almost-recorded-as-a-model-result)
  - [Token limits are counted separately in new runs](#token-limits-are-counted-separately-in-new-runs)
  - [Rebuilding the command behind an archived arm](#rebuilding-the-command-behind-an-archived-arm)
  - [The guide's own commands are checked, not just rewritten](#the-guides-own-commands-are-checked-not-just-rewritten)
  - [The C side of the notes was missing, and the pins had never been checked against their pages](#the-c-side-of-the-notes-was-missing-and-the-pins-had-never-been-checked-against-their-pages)
  - [Three more runs at 20000 tokens, and the single pass did not survive them](#three-more-runs-at-20000-tokens-and-the-single-pass-did-not-survive-them)
  - [The second family found a bug class the first family could not, in its first arm](#the-second-family-found-a-bug-class-the-first-family-could-not-in-its-first-arm)
  - [A second program family, and what one family could never show](#a-second-program-family-and-what-one-family-could-never-show)
  - [Proving a translation against a contract, and the PATH that hides the prover](#proving-a-translation-against-a-contract-and-the-path-that-hides-the-prover)
  - [Which docs to use](#which-docs-to-use)
- [When a model returns nothing](#when-a-model-returns-nothing)
  - [Repair requests name the reply shape they need](#repair-requests-name-the-reply-shape-they-need)
  - [Multi-block replies can stage the candidate that is already in them](#multi-block-replies-can-stage-the-candidate-that-is-already-in-them)
  - [The arm reached behavioral grading for the first time](#the-arm-reached-behavioral-grading-for-the-first-time)
- [Collect fresh verification evidence](#collect-fresh-verification-evidence)
- [Apply FABRICA's method, not its benchmark claims](#apply-fabricas-method-not-its-benchmark-claims)
  - [A capped run says what consumed the cap](#a-capped-run-says-what-consumed-the-cap)
  - [Grade every arm at once, and read the development and held-out columns side by side](#grade-every-arm-at-once-and-read-the-development-and-held-out-columns-side-by-side)
  - [A passing run can still miss the contract](#a-passing-run-can-still-miss-the-contract)
  - [The notes may be doing nothing, and that is measurable](#the-notes-may-be-doing-nothing-and-that-is-measurable)
  - [A cap says how many runs stopped, not why](#a-cap-says-how-many-runs-stopped-not-why)
  - [A capped run may already hold a complete program, and the harness was deleting it](#a-capped-run-may-already-hold-a-complete-program-and-the-harness-was-deleting-it)
  - [A build failure has a code, and the codes are what tell you what to fix](#a-build-failure-has-a-code-and-the-codes-are-what-tell-you-what-to-fix)
  - [The two models fail in opposite shapes on a program neither has seen](#the-two-models-fail-in-opposite-shapes-on-a-program-neither-has-seen)
  - [The tables here are generated, not typed](#the-tables-here-are-generated-not-typed)
  - [Every arm on disk, in one table, read out of the summaries](#every-arm-on-disk-in-one-table-read-out-of-the-summaries)
  - [A capped run now says how much of the budget was thinking](#a-capped-run-now-says-how-much-of-the-budget-was-thinking)
  - [A fixed cap is not fixed effort across models](#a-fixed-cap-is-not-fixed-effort-across-models)
  - [The contract gate measured its own default, twice](#the-contract-gate-measured-its-own-default-twice)
  - [A second model passes the fixture five times out of five](#a-second-model-passes-the-fixture-five-times-out-of-five)
  - [An unfinished candidate is not a wrong one, and now says so](#an-unfinished-candidate-is-not-a-wrong-one-and-now-says-so)
  - [The sentence about tools is what the envelope obeyed](#the-sentence-about-tools-is-what-the-envelope-obeyed)
  - [A clause about comments produced a tool call instead](#a-clause-about-comments-produced-a-tool-call-instead)
  - [A stronger stop instruction moved the reply by three percent](#a-stronger-stop-instruction-moved-the-reply-by-three-percent)
  - [When a cap is a wall, doubling it doubles the text](#when-a-cap-is-a-wall-doubling-it-doubles-the-text)
  - [The first number from a second program, and it is zero](#the-first-number-from-a-second-program-and-it-is-zero)
  - [A second fixture has to be built before a second number means anything](#a-second-fixture-has-to-be-built-before-a-second-number-means-anything)
  - [Here, a repair round is what makes a candidate compile at all](#here-a-repair-round-is-what-makes-a-candidate-compile-at-all)
  - [Across the whole archive, the repair loop rescues about a fifth of the runs that need it](#across-the-whole-archive-the-repair-loop-rescues-about-a-fifth-of-the-runs-that-need-it)
  - [A repair usually repeats the error rather than moving it](#a-repair-usually-repeats-the-error-rather-than-moving-it)
  - [A repair that names the error stops repeating it](#a-repair-that-names-the-error-stops-repeating-it)
  - [The second fixture did not replicate it, and the fixture is why](#the-second-fixture-did-not-replicate-it-and-the-fixture-is-why)
  - [The recovery gate works, and has never had a reply it could rescue](#the-recovery-gate-works-and-has-never-had-a-reply-it-could-rescue)
  - [The repair request used to carry the answer](#the-repair-request-used-to-carry-the-answer)
  - [The verification command is discoverable, not remembered](#the-verification-command-is-discoverable-not-remembered)
  - [What withholding the answer changed, measured](#what-withholding-the-answer-changed-measured)
  - [Every Rust claim in the context document is compiled or run](#every-rust-claim-in-the-context-document-is-compiled-or-run)
  - [A byte-versus-char paragraph moved the failures and not the passes](#a-byte-versus-char-paragraph-moved-the-failures-and-not-the-passes)
  - [The context document buys API facts, not correctness](#the-context-document-buys-api-facts-not-correctness)
  - [Two notes, twelve runs each, and no measurable difference](#two-notes-twelve-runs-each-and-no-measurable-difference)
  - [Refusal is data, not a panic](#refusal-is-data-not-a-panic)
  - [An arm summary reports the contract too, or says nobody looked](#an-arm-summary-reports-the-contract-too-or-says-nobody-looked)
  - [A timed-out proof has to take its solver with it](#a-timed-out-proof-has-to-take-its-solver-with-it)
  - [The contract has to be in the prompt, not only in the proof](#the-contract-has-to-be-in-the-prompt-not-only-in-the-proof)
  - [Five of eight candidates passed both splits and satisfied no contract](#five-of-eight-candidates-passed-both-splits-and-satisfied-no-contract)
  - [A contract's operations decide whether its proof costs seconds or hours](#a-contracts-operations-decide-whether-its-proof-costs-seconds-or-hours)
  - [Before an arm's number means anything, the fixture has to be passable](#before-an-arms-number-means-anything-the-fixture-has-to-be-passable)
  - [The no-notes arm, run once against the pinned-notes arm](#the-no-notes-arm-run-once-against-the-pinned-notes-arm)
  - [What this harness implements from that method](#what-this-harness-implements-from-that-method)
- [Where a small text model fits](#where-a-small-text-model-fits)
<!-- /generated -->

## Verify an existing candidate without a model

```sh
python3 translator.py input.c --cases checks.json --verify-rust saved.rs
```

A case declares stdin and can pin stdout, stderr and exit status. For example, for a program that subtracts two integers:

```json
[
  {"stdin":"4 3\n","stdout":"1\n","stderr":"","exit_code":0},
  {"stdin":"-2 -4\n","stdout":"2\n","stderr":"","exit_code":0}
]
```

For a byte-copy program that writes nothing to stderr, a supported non-UTF-8 case can be written as:

```json
[{"stdin_hex":"00ff0a","stdout_hex":"00ff0a","stderr_hex":"","exit_code":0}]
```

Use one representation per stream: `stdin`/`stdout`/`stderr` encode JSON strings as UTF-8, while `stdin_hex`/`stdout_hex`/`stderr_hex` decode raw bytes. Hex uses complete byte pairs, allows upper- or lowercase digits, and accepts neither spaces nor a `0x` prefix. `""` means an empty stream, not an omitted expectation. Use binary cases only if the program's contract supports those bytes. A Rust port that calls `read_to_string` can reject valid binary input even if every text case passes. In JSON grading, the split check compares the decoded bytes, so `"stdin":"A"` overlaps with `"stdin_hex":"41"`.

The verifier compiles C with UBSan, checks its results against explicit expectations, compiles the existing Rust source with unsafe code forbidden, and compares both programs' stdout, stderr and exit code. It can also run seeded integer cases using the same `--fuzz-count`, `--seed` and `--int-range` flags as translation. It does not read or write model responses, call a server, rewrite the source or produce a new Rust file. An explicit oracle mismatch, failed build or behavioral mismatch gives a nonzero harness exit. A successful program exit is not sufficient for a match. A passing verification covers the supplied cases, not full equivalence. Empty stderr and exit code zero are useful explicit expectations when they are part of the contract.

For comparisons, use the all-case JSON mode instead of the default fail-fast output:

```sh
python3 translator.py input.c --cases holdout.json --verify-rust saved.rs --json --dev-cases dev.json
```

The JSON summary has `schema_version`, `status`, `candidate_build`, `verdict_counts`, `inputs` and `cases`. `inputs` identifies the exact bytes graded: SHA-256 and size of the C source, grading manifest, the candidate Rust file and, when passed, the development manifest, plus the fuzz count, seed and ranges. It is present on every status, including a failed build or reference failure, so two reports can only be compared when their `inputs` digests match. A digest is the identity of the bytes graded, not evidence they are the right bytes. `case_count` is present once the fixture file has loaded and includes seeded cases, if enabled. `verdict_counts` is a sorted tally of the verdicts across all graded cases; it is the direct per-category view, and its values sum to the graded case count without counting a failed build or reference failure as zero score. Use it to report how many failed, how many failed for the same reason, and how many passed, instead of averaging a single number. If fixture loading, the C reference, or the Rust build fails, `cases` is empty; this is not a score of zero correct cases. Once scoring starts, each row has a case label, both exit codes when available, the names of differing fields, and a verdict. A different positive exit on a reference-success case is `unexpected_nonzero_exit`; count it as a false rejection only if the contract and observed behavior establish rejection. Signals and execution errors have separate verdicts. `output_mismatch` means the exit codes agree but the streams do not. `match` requires all three fields to agree. Fixture contents and raw stdout/stderr are omitted. The CLI exits 0 on `pass`, 1 for a grading failure or mismatch, and 2 for command-line usage errors.

### Compare two candidates or two models

Generate each arm from the same C source with the same context file and digest, keep each `--print-config` record, then grade each candidate with `--verify-rust --json`. Two reports are comparable only when their `inputs` digests match for the C source, the grading manifest and the fuzz settings, and their `--print-config` records differ only in the intended variable, such as the model ID. A differing graded digest means a different experiment, not a different result. Compare `verdict_counts` alongside each arm's `inputs`, not a single averaged number, and report each arm's record beside its tallies. Change one variable at a time: swapping the model while also editing the candidate changes two things at once. A censored-versus-uncensored comparison of the same architecture is a single-variable study of the graded behavior, not evidence about refusal behavior on other tasks.

Use the fixture manifest, not exit codes alone, to split supported inputs from expected rejections. Put exact expected stdout, stderr and status in the fixtures when possible. Keep the holdout fixture file and grader output out of repair prompts and context notes. This mode grades standalone stdin programs, not the OpenTTD target's separate file-based harness.

`--dev-cases` is optional and only accepted with `--verify-rust --json`. Pass the exact manifest used for development. The grader compares stdin bytes before invoking either compiler, including seeded inputs on the grading side. It returns `fixture_overlap` and counts distinct overlapping inputs without printing them. An unreadable or invalid development manifest returns `invalid_dev_cases`. This does not check semantically equivalent inputs, duplicate fixtures within a split, or material leaked through notes or prompts. Any development inputs from elsewhere need to be listed in the manifest for the check to cover them.

### Four fixture families, each proven passable before any rate about it means anything

A pass rate is about a program as much as about a model, so the number of distinct programs is the
denominator that matters, and for most of this harness's history it was three. Every fixture directory holds
a `reference.rs` that the harness itself grades, which is what rules out the other explanation for a zero:
a fixture asking for something no correct translation produces.

| fixture | cases | dev | held-out | reference |
| --- | --- | --- | --- | --- |
| `checked_divide` | 8 | 6 | 2 | passes both splits |
| `csv_field_count` | 10 | 6 | 4 | passes both splits |
| `bitmap_flags` | 10 | 5 | 5 | passes both splits |
| `run_length_encode` | 10 | 5 | 5 | passes both splits |

```sh
python3 -B scripts/check_fixture.py tests/fixtures/checked_divide --source examples/C_source_files/checked_divide/checked_divide.c
python3 -B scripts/check_fixture.py tests/fixtures/csv_field_count --source examples/C_source_files/csv_field_count/csv_field_count.c
python3 -B scripts/check_fixture.py tests/fixtures/bitmap_flags --source examples/C_source_files/bitmap_flags/bitmap_flags.c
python3 -B scripts/check_fixture.py tests/fixtures/run_length_encode --source examples/C_source_files/run_length_encode/run_length_encode.c
```

`run_length_encode` was added because the arms had been grading one program per capability: division
semantics, CSV field counting, a bitmask. A streaming byte encoder exercises different code, `getchar` until
EOF and a run-length split at 255, and it was built the way the others were: declared inputs in
`cases.json`, expected bytes produced by the C reference rather than typed, and a hand-written `reference.rs`
accepted by `check_fixture.py` before any arm ran against it. Ten cases over four reverse-order and
boundary inputs is still a small fixture; it widens the program denominator by one, and it does not make a
result on it general.

## Keep references fixed across repairs

```sh
python3 translator.py input.c --cases dev.json --output candidate.rs \
    --model '<exact-model-id>' --context-file docs/c11-rust2021-context.txt \
    --context-sha256 5a9436decd48fb0d641bdc042c3fcd42e86ff457683c86d799c39d36e92de307
```

The default endpoint is `http://127.0.0.1:11434/v1` (an Ollama-style port). A local oMLX server on `127.0.0.1:8080` needs `--endpoint http://127.0.0.1:8080/v1` on every translation run; without it the failure is an opaque `Connection refused`, not a config error. `--print-config` records the resolved endpoint, so compare that field before diagnosing anything else about a failed arm.

The optional UTF-8 file is limited to 16,384 bytes. It is read once, then sent as user-provided reference data on the initial request and each repair request. With the option omitted, no such file is sent. The file is **sent to the configured inference endpoint**, so review its content and the source before using a nonlocal endpoint. The harness does not fetch docs, call an MCP server, or filter secrets from supplementary context. The system prompt tells the model to treat reference text as data; that framing is not an enforcement or data-loss-prevention boundary.
### What the notes do and do not cover

The four original pins cover arithmetic, primitives, operators and `std::io`. None of them covers
the two compile failures the live arm actually produced, so each was documented from a new pin
rather than guessed at:

- `E0433` (use of unresolved module `io`) is now covered. The failure came from narrowing
  `use std::io::Read;` to `use std::io::{Read, Write};`, which keeps the two trait names and
  drops the `io` module name, after which `io::stdin()` no longer resolves. The Rust Reference
  item-scopes page states that names from outer modules are not in scope inside a nested module
  and a path must be used to refer to an item in another module, so that URL became a fifth
  pinned source in `c11-rust2021-context.sources.json`, fetched 2026-11-30 at 53,295 bytes
  (`97eb4395...`), with two claims read in place. The notes gained one paragraph carrying a
  worked example of both the failure and its two fixes.
- `E0599` (no method `read_to_string` found for struct `Stdin`) is now covered too, by the sixth
  pin: the Rust Book, chapter 10.2, at 1.100.0. It states that calling a trait method differs
  from calling a regular method only in that the user must bring the trait into scope as well as
  the types, and its example imports the type and the trait together in one `use`. The failure is
  the dominant one in this arm, so this is the pin whose effect the next measured arm should
  carry. The candidates rejected earlier stay rejected and stay recorded: the E0599 error-index
  page documents only the case where a type does not implement the method, the `std::io` page says
  nothing about scope, `std/trait.Read.html` 404s at this version, and the Reference traits page
  carries no in-scope rule. The rustc hint (`use std::io::Read;`) stays visible in the repair
  request either way.

  Its provenance needed one extra disclosure. The claim is not a raw byte match: the page's HTML
  source puts line breaks inside the first sentence and an inline `<code>` element inside the
  second, so a naive byte search for either sentence fails and the check is a whitespace-
  normalized match. The sidecar records that as the check method instead of leaving a future
  reader to conclude the sentence is absent.

After reviewing the notes, run `shasum -a 256 docs/c11-rust2021-context.txt` and record the digest once with the experiment settings. Reuse that recorded value for each comparable run, rather than recomputing it at launch. `--context-sha256` checks the exact file bytes, including line endings, before either compiler or the model is called. A matching hash establishes that the notes did not change, not that the notes are correct.

The notes travel with `docs/c11-rust2021-context.sources.json`, which records each pinned source's URL, HTTP status, byte size, SHA-256 of the retrieved bytes, retrieval date, and the claims checked against that fetch. The digest is therefore traceable to a fetched document rather than to an edit history. To re-pin: fetch the versioned URL, hash the retrieved bytes, re-read each claim against the fetched text, correct the notes and the claims list together, then recompute the notes digest. Never edit a note without re-reading its cited source. The previous revision of these notes cited the operator expressions page for checked, wrapping and byte-order arithmetic, which that page does not document; the methods were confirmed on the primitive integer page instead, and the claims moved there. That check is the reason the sources file exists.
### The contract has to cover the inputs that do not parse

Three iterations of the live arm reached the same wall: the candidate compiled, matched the
arithmetic cases, and then diverged on the input that does not parse, where the reference
returns 1 with every stream empty and the candidate wrote a message of its own. The system
prompt asked for byte-exact stdout, stderr and exit status only "for all valid inputs", so the
malformed path was never constrained; the model's own reasoning shows it deciding to add a
diagnostic rather than reproducing the rejection. The clause now applies to every input, and a
second sentence names the rejection path explicitly: reproduce it exactly, including when the
bytes are empty, never a diagnostic of your own. Deliberately no specific rejection is
prescribed, because the two fixtures here disagree about it: this arm's reference is silent and
exits 1, while the test fixture's reference writes a line to stderr and exits 2. One instruction
has to cover both, so it demands sameness rather than a shape. The rule is pinned by
`test_the_contract_covers_unparseable_input_without_prescribing_one_rejection`, which asserts
both new phrases and rejects a prompt that would prescribe "print nothing" or "exit 1".

Two runs under the new contract do not establish a cause. The first failed all three attempts
on trait-scope `E0599` before grading; the second produced the first gradeable candidate this
arm has had, passing four dev cases and four held-out cases including the silent rejection,
which it implements as a bare `std::process::exit(1)`. Identical settings, different outcomes,
so the honest statement is that the passing candidate satisfies the clause that was missing and
that the clause's effect is not measured. It also still carries `.expect("failed to read input")`,
a latent panic with a message that this fixture never triggers.

The arm is gradeable as of this iteration, which is the precondition the fine-tuning sentence
below is waiting on.


### Measuring an arm instead of inferring from one run

Identical settings produced a trait-scope failure, a grading failure and a full pass on different
runs of this arm, so no single run could carry a claim about a change. `scripts/repeat_arm.py`
holds the settings identical across runs, writes one log per run, and tallies what each run did.
Set the development manifest with the runner's `--cases` before `--`. The runner refuses forwarded
`--cases`, `--output`, `--verify-rust`, and `--print-config` before creating the output directory,
so forwarded options cannot swap the recorded manifest or the translation mode. Other options
are passed to `translator.py`, which requires full long option names. The classifier reads each run's
own output only and orders the outcomes so a compile error in an early attempt cannot hide the
fact that a later attempt reached grading; an unrecognized failure is labelled `unknown` rather
than dropped. The classifier's ordering and its counting of repairs and staged blocks are pinned
by `RepeatArmTest`.
For explicitly named `--model`, `--context-sha256`, and `--max-tokens`, the identity records the
last occurrence, matching the translator when the same option is supplied more than once.
Prefer supplying each identity option once, especially when reading archived summaries.

Baseline, five runs with the shape-only repair instruction: `build_failed: 5`, every run
`E0599` on `read_to_string` for `Stdin`, all three attempts, never reaching grading, never
hitting the token cap. The repair request already carried rustc's suggestion and the exact line
`use std::io::Read;`, so the next change put an action clause in front of the shape instruction
("apply the changes the compiler's diagnostics suggest, including any missing import").

Five runs after that clause: `build_failed: 2`, `failed_other: 2`, `passed: 1`. The two
`failed_other` runs ended on attempt 1 at the 2500-token cap; today's classifier would call
them `token_limit`. No terminal cap was observed in the five baseline runs. These ten runs do
not establish that the clause caused the caps. The raised-cap follow-up is recorded below.

### Two runs hit the 2500-token cap; none hit it in the 5000-token batch

Three arms at otherwise identical settings, five runs each, from
`scripts/repeat_arm.py`:

| arm | `--max-tokens` | outcome tally |
| --- | --- | --- |
| shape-only repair instruction | 2500 | `build_failed: 5` |
| with the compiler-fix action clause | 2500 | `build_failed: 2`, `failed_other: 2`, `passed: 1` |
| action clause, raised cap | 5000 | `build_failed: 2`, `passed: 3` |

Two runs in the 2500-token action-clause batch reached the cap before compiling. None of the
five runs at 5000 ended at the cap; two still failed with the trait-scope error `E0599`. The
observed cap exits show that the cap stopped those individual requests, not that the action
clause caused longer replies or that 5000 eliminates this failure mode.

The three runs that passed were graded offline on the held-out split as well as the dev split,
and all three pass four of four cases on both, including the case whose reference rejects its
input silently. That is the first time this arm has produced more than one candidate that holds
up outside the cases it was tuned against, and it says nothing yet about translation skill in
general, which remains one seven-line program.

Treat these as exploratory counts. A cap-only comparison would hold the instruction, notes,
model, harness revision, and fixtures fixed while changing only the cap. Choose the target
effect and run budget before collecting data; no fixed number of runs guarantees a conclusion.

Arm arguments go after a bare `--`. `repeat_arm.py` takes five options of its own and forwards
everything else to `translator.py`, so an invocation that passes `--endpoint` or `--model` before
the separator exits immediately with `repeat_arm.py: error: unrecognized arguments: --endpoint`.
Measured 2026-11-30: that exit happens before the output directory is created, so nothing is lost
but the time spent noticing, which is the actual risk if the batch is launched and left. Check the
first run's row exists in the output directory before walking away from an arm.

An arm that runs without notes records `context_sha256: none`. That is a describable condition, not
a missing field: isolating what the notes do needs both an arm with the pinned digest and an arm
with none, and until this was allowed the runner refused the second arm at startup, before its
output directory existed. A notes file forwarded without its digest is still refused, because then
the row would describe a file whose bytes were never pinned.

### The trait-scope failure had a documentation source after all

The last wakeup left the `E0599` trait-scope gap recorded as deliberately open, on the grounds
that four candidate sources did not cover it. That record was too quick. The Rust *Book*, not the
Reference, carries the rule, and it is versioned to the same release: `book/ch10-02-traits.html`
at 1.100.0, 55,368 bytes, `5e368fd75a30d165...`, sixth pin. The page states that the only
difference between calling a trait method and calling a regular method is that the user must bring
the trait into scope as well as the types, and its example imports the type and the trait together
in one declaration. That is exactly the failure this arm has had in every arm so far, including
both failures in the five-run cap measurement.

The discipline that found it is the same one that rejected the others: fetch, hash, then read the
claims in the retrieved bytes, and record which candidates were rejected and why. Two candidates
were checked and rejected *this* time, not assumed: `reference/items/use-declarations.html` and
`std/prelude/index.html` both resolved at 1.100.0 and neither states the rule.

One provenance detail is recorded rather than smoothed over: neither claim matches a naive byte
search of the fetched HTML, because the page's source puts line breaks inside the first sentence
and an inline `<code>` element inside the second. The claim is verified by a whitespace-normalized
match, and the sidecar says so. Had this been checked with `grep` alone it would have been recorded
as absent, which is how the previous, wrong record came about.

The new notes explicitly state the trait-import rule. A future failure at this digest cannot be
explained by the rule's absence from the notes, but the pin does not tell us why the model failed
to apply it. Do not pool runs across digests as replicates. A test of the notes themselves would
change only the notes and measure both arms with the same harness and grading split.

### One run at the new digest compiled first try, which is not a measurement

The smoke run at the new digest passed: one run, zero repairs, no `E0599`, no `E0433`, and the
candidate's first line is `use std::io::{self, Read, Write};`, which is the shape the new
paragraph describes. It was graded offline on the holdout split and passes four of four there
too.

Record what that does and does not carry. At the old digest and the same 5000-token cap, two of
five runs were `build_failed` on the trait-scope error, so one clean run is not distinguishable
from the run-to-run spread in the previous arm. The notes also changed between the two, which
means the earlier five-run arm is no longer a same-experiment control: its `inputs.digest` differs.
The finding worth keeping is narrower and does not depend on the pin: this arm has never yet
produced a first-attempt compile with zero repairs at any digest, so the observation "attempt 1
compiled" is new, not merely unrepeated.

Testing the cap on this family requires matched runs at both caps with the same notes and
harness. The `checked_divide` arm below is a separate experiment, not that comparison.

### Sixteen checked-divide runs at 20,000 tokens

`scripts/repeat_arm.py --runs 16` used the `checked_divide` dev cases, three attempts, temperature
0.1, low reasoning effort, `LFM3-1.7B-calibrated-oQ8e`, notes digest `6a1c1ca9…`, and harness
revision `0627ea8`. The runner recorded **11 `passed`, 4 `build_failed`, and 1
`reached_grading_failed`**. Nine passes needed no repairs. The observed dev pass rate was
11/16 (68.8%); the 95% Clopper–Pearson interval is 41.3–89.0% under an independent binomial
sampling model. It is not an interval for holdout performance.

The four build failures started with `E0425`, `E0599`, `E0599`, and `E0308`. The runner's
`first_error_code` records the earliest diagnostic, not necessarily the final one. The remaining
failure compiled but omitted a required trailing newline. The earlier 0/3 arm used a different
notes digest and harness revision; it is not a matched control. Neither arm isolates an effect
of the C11 notes or the token cap.

### Offline re-grade: 3 of 16 runs passed both splits

The original arm graded only on dev. For the re-grade, group saved candidates by full SHA-256
and run the offline JSON grader on one reviewed, self-contained source per group. Compare exit
status, stdout, and stderr against the C oracle. The holdout check rejects exact stdin overlap
with dev:

```sh
python3 -B translator.py examples/C_source_files/checked_divide/checked_divide.c \
  --verify-rust /path/to/candidate.rs --json \
  --cases tests/fixtures/checked_divide/holdout.json \
  --dev-cases tests/fixtures/checked_divide/dev.json
```

For the dev re-grade, use `--cases tests/fixtures/checked_divide/dev.json` and omit
`--dev-cases`. Neither invocation sends data to a model. Count both the unique sources and the
original runs represented by those sources:

| Outcome | Original runs | Distinct sources |
| --- | ---: | ---: |
| Passed dev and holdout | 3 | 3 |
| Passed dev only | 8 | 4 |
| Built but failed both splits | 1 | 1 |
| Did not build | 4 | 4 |
| Total | 16 | 12 |

Runs 4, 9, and 15 passed both splits. The four distinct dev-only passes all required exactly two
input tokens where the C reference consumes the first two conversions without requiring input
to end there. The pinned notes already cover the C behavior; this arm cannot tell us whether
the notes helped.

### The re-grade is a command now, not a procedure

Everything above was a procedure a reader had to follow by hand. `scripts/grade_arm.py` performs
it: it groups the arm's saved candidates by SHA-256, grades each one on both manifests through
`translator.py`, and prints the two denominators side by side with exact intervals.

```sh
python3 -B scripts/grade_arm.py --summary /path/to/run-summary.json \
  --dev tests/fixtures/checked_divide/dev.json \
  --holdout tests/fixtures/checked_divide/holdout.json \
  --source examples/C_source_files/checked_divide/checked_divide.c
```

On the archived sixteen-run arm it prints `dev passes per run 11/16 (0.41-0.89) per distinct
7/12 (0.28-0.85)` and `both splits per run 3/16 (0.04-0.46) per distinct 3/12 (0.05-0.57)` in about
twenty-five seconds, and exits 0 because the re-grade agrees with every recorded development
outcome. Disagreement is exit 1 with the run numbers listed. A missing candidate or manifest is
exit 2, because an absent file is not a failing translation. `--no-run` prints the grouping and
the recorded outcomes without compiling anything.

Two runs that saved identical bytes share a program number. Six of the eleven development passes
come from two programs, so "11 of 16" describes draws, and "7 of 12" describes the programs a
reader would actually get.

### A launcher error was almost recorded as a model result

A relaunch reused the output directory from an interrupted attempt. Seven saved logs show the
translator refusing to overwrite existing candidates before contacting the model. The relaunch
was stopped, so those logs are launcher failures, not a scored 16-run arm. The runner now checks
for prior run artifacts before launching, classifies translator overwrite refusals as
`refused_stale_output`, and records the harness revision in each row.

### Token limits are counted separately in new runs

A run ending with the translator's token-limit error is tallied as `token_limit`, even if an
earlier attempt emitted a compiler diagnostic. That diagnostic is still available as
`first_error_code`; it does not describe why the run ended. Older summaries retain their original
labels, so check the terminal log line before comparing token-limit counts across revisions.

### Rebuilding the command behind an archived arm

A summary records the identity and the forwarded arguments, so the arm can be rerun from the
record alone:

```sh
python3 scripts/reproduce_arm.py <run-summary.json> \
  --source examples/C_source_files/checked_divide/checked_divide.c \
  --cases tests/fixtures/checked_divide/dev.json \
  --output-dir <fresh-directory>
```

It prints the command and does not run it. The source and manifest are passed by path because a
basename cannot locate a file, and each must end in the name the summary recorded. Before printing
anything it recomputes the identity from `arm_args` and refuses if the recorded model, cap, notes
digest, program or manifest disagrees with them: a summary in that state describes two arms, and
picking one would be a guess. It also refuses a non-empty output directory, because the runner
will not add runs to one that already holds a run. When the recorded harness revision differs from
the current checkout, that line goes to stderr rather than blocking, since the runner's own
contract is what an older row means. Run against the archived `repeat-divide-16b` summary, it
reproduced the arm's sixteen runs, model, cap and notes digest exactly.

### The guide's own commands are checked, not just rewritten

Commands in this file are instructions, so they are tested as such:

```sh
python3 scripts/check_docs.py
```

It reads the fenced shell blocks and, for each command that names a script here, requires every
long option to appear in that script's own `--help`, every path that starts at `docs/`, `examples/`,
`tests/` or `scripts/` to exist, and a full `--context-sha256` digest to match the notes file the
same command names. Placeholders such as `input.c` and `/path/to/candidate.rs` are the reader's own
files and are not paths of this checkout. Prose is not scanned, so historical digests and removed
flags discussed as history do not count as instructions. Wakeup 32 found a stale digest in an
example by hand; `DocsCommandTest` is the mechanical version, and its four cases include mutations
that must be reported, so a checker that silently stopped matching cannot pass. The first version
of this check skipped `--verify_rust` because the token did not match a strict flag pattern, which
is the failure mode it now has a test for.

### The C side of the notes was missing, and the pins had never been checked against their pages

The notes pinned five rustdoc pages and described the C program only as input to translate, so the
rules the two observed failure classes actually came from were not in the reference the translator
reads. The C11 committee draft is now a pin of the same kind: the arithmetic sentence and the
`fscanf` sentences that govern both failure classes are quoted as sentences from the page, with the
same retrieval record the rustdoc pins carry.

Writing the pin exposed a worse problem. `scripts/check_pins.py` re-fetches each source, compares
bytes and SHA-256, and re-checks every recorded claim against the fetched text. Every page's bytes
and SHA-256 were unchanged, and **none of the recorded claims under five rustdoc pins matched the
page's own text**, because they were written as statements about what the notes said rather than as
sentences from the page: `Integer operators panic when they overflow in debug mode` is close to the
page and is not the page, and the sentence that carries the trait-scope claim is `The only
difference is that the user must bring the trait into scope as well as the types`, which does not
contain the recorded claim's words. The claims are now verbatim substrings taken programmatically
from the fetched text, which is why some of them carry the page's own spacing around inline code
spans, and the paraphrases are kept in the sidecar under
`claims_replaced_because_they_paraphrased` so the correction is visible rather than silent.

Two more defects came out of the same run. The same standard had been pinned twice, as `http` and
as `https`, resolving to identical bytes, so one source occupied two rows. And the `u32` pin's
`checked_div` claim had been written by cutting the sentence short at a clause boundary that looked
like the end, so it asserted a sentence that is not the page's.

Run `python3 -B scripts/check_pins.py` for the live audit. PDF pins require `pdftotext` from
Poppler. If extraction is unavailable or fails, the audit exits 1 even when the PDF's byte count
and SHA-256 match. A matching digest cannot show that the extracted text contains a quoted claim.
The offline suite tests sidecar consistency and that extraction failure cannot produce a pass;
it does not verify claim text against the current upstream documents.

Notes grew 3,446 → 4,581 bytes, digest `e5c4a667…` → `b5a734f2…` → `6a1c1ca9…` across this window,
and a digest change still disqualifies an earlier arm as a same-experiment control, so no arm here
is evidence for or against the C-side paragraphs.

### Three more runs at 20000 tokens, and the single pass did not survive them

Wakeup 25 left one run at `--max-tokens 20000` that passed the dev split, which reads like the cap
was the problem. Three more runs at the same setting say otherwise: **0 of 3 passed**, with one
`build_failed`, one `failed_other` and one `reached_grading_failed`. Run-to-run variation dominates
on this family, and the earlier pass was a sample, not a cap effect. The guide says this now rather
than letting a single run stand as the finding.

| run | outcome | first error | repairs | what the log shows |
| --- | --- | --- | --- | --- |
| 1 | `reached_grading_failed` | E0433 | 2 | compiled, then `2147483648 0` versus `undefined` on case 3 |
| 2 | `failed_other` | none | 0 | token limit again, at 20000 rather than 5000 |
| 3 | `build_failed` | E0433 | 2 | the model emitted `i8::stdin()` and `use std::io;` |

Run 1 is the interesting one, and it survived because of the fix in wakeup 25. The candidate widens
to `i64` and then guards `a == i64::MIN && b == -1`, so the guard is checked on the widened domain
and never fires for the real edge: `-2147483648` is not `i64::MIN`, so it divides and prints
`2147483648 0`. That is a bug class a widening translation creates, distinct from the missing guard,
and it is invisible on the subtraction family. On holdout it passes 3 of 4 and fails the same
planted case as before, `1 2 3`.

Run 3 says something about the repair contract that needs its own arm before anything changes.
rustc's E0433 suggestion here is `i8::stdin()`, a suggestion that is simply wrong, and the repair
instruction tells the model to apply what the diagnostics suggest. It did: the reply contains
`i8::stdin()` and the correct `use std::io;` in the same error dump. The clause is what makes the
model apply a bad hint, and this arm cannot tell whether the clause is net-helpful on this family,
so it is recorded as an open measurement, not changed on a hunch.

The runner now records which program, cap and notes digest produced each run, and refuses to start
an arm it could not describe: three runs at 5000 and three at 20000 on the same family were not
comparable until each row said its own cap and digest. The refusal is covered by tests, including a
real invocation that stops at `repeat_arm.py: error: the runner must be able to describe every run
in one line`.

### The second family found a bug class the first family could not, in its first arm

Three runs on `checked_divide` at the recorded settings (`--attempts 3 --max-tokens 5000
--temperature 0.1 --reasoning-effort low`), model `LFM3-1.7B-calibrated-oQ8e`, notes digest
`e5c4a667...`. None passed, and the failures are not the first family's failures:

| run | outcome | what happened |
| --- | --- | --- |
| 1 | `failed_other` | Model hit the 5000-token limit before producing a candidate; no compiler diagnostic was recorded. |
| 2 | `reached_grading_failed` | compiled, then printed `2147483648 0` where the C reference prints `undefined` |
| 3 | `build_failed` | `error[E0433]` with rustc suggesting `i8::stdin()` |

`reached_grading_failed` is a class the harness had never recorded: a run that compiled and then
failed a case, which is a functional bug rather than a build failure. Run 2's bug is the exact
edge this family was chosen for: `a == i32::MIN && b == -1` unchecked, so division wraps instead
of printing `undefined`.

That run's evidence was then destroyed, and by the harness itself. `translate()` kept the model's
source inside a `TemporaryDirectory` and copied it to `--output` only after every case and every
fuzz case passed, so a failing run left nothing behind at all, and the only artifact that could
diagnose the one failure class that shows a real bug was deleted with the directory. A test
asserted that behaviour, and it is rewritten rather than bypassed: the candidate is now written
out as soon as one exists, a failing run prints where it is, the run still fails, and nothing
describes the file as a verified translation.

One further run, at `--max-tokens 20000` because 5000 died on the cap again: attempt 1 failed the
same case 3, the repair fixed it, and the candidate then passed 4 dev cases and 25 seeded cases.
Graded on the holdout split it passes 7 of 8.

| split | pass | the failure |
| --- | --- | --- |
| dev | 4/4 | |
| holdout | 7/8 | `1 2 3` wants `0 1`, the model answered `invalid` |

That is the deliberate trap, doing the job it was planted for. The candidate parses into a vector
and rejects anything that is not exactly two tokens, where the reference's `scanf` stops after two
conversions and ignores the rest. It is the first candidate in the harness's history whose dev and
holdout results disagree, and the first translation that is wrong in a way the subtraction family
cannot express: that family has no input whose rejection depends on how many extra fields the
reader tolerates.

What this arm does and does not support. It supports: the second family exposes a failure mode the
first family could never produce, within its first three runs; the 5000 cap binds on this family
too; and the repair loop can fix a real semantic bug when the failure is legible to the model. It
does not support any claim about the cap of 200 000 versus 5 000, or about the notes, because the
two runs used different caps and nothing on this family has a baseline. Four runs against one
family, two of which never reached the compiler, is a discovery, not a measurement.

### A second program family, and what one family could never show

The harness has graded one program for its entire history. Eight cases from one seven-line
subtraction mean the "gradeable" claim is one shape repeated: parse two integers, subtract, and
reject unparseable input by exiting 1 silently. No statement about translation skill could be made
from that, and no fine-tuning split could either, because a family that is both the tuning source
and the grading source would be tuned against the thing it is graded on.

So there is a second family now, in `tests/fixtures/checked_divide/`, four dev and four holdout
cases, from the 523-byte `examples/C_source_files/checked_divide`. It was chosen for three reasons
that the subtraction family does not have: three output classes (`q r`, `undefined`, `invalid`) so
the output space is larger than pass or fail, a representability edge where `INT32_MIN / -1` must
print `undefined` and a naive Rust translation panics instead, and a rejection class that differs
from subtraction's, which is what the contract clause about exact reproduction is really for.

How its expectations were produced, because "verified" needs a method. Each expected output was
derived from the C source by reading it, before any program was run. The source was then compiled
with `clang -std=c11 -O0 -g -fsanitize=undefined -fno-sanitize-recover=undefined` and every case
run: eight of eight matched and no run printed a UBSan diagnostic. The suite repeats that compile
and compare on every run in `FixtureFamilyTest`, so the fixture cannot drift from the reference
without a red test. `proof.rs` was considered as a control candidate and rejected: it is a Kani
proof harness, not a standalone binary, so the harness cannot grade it.

One case is a deliberate trap. `1 2 3` expects `0 1`, because the reference's `scanf` stops after
two conversions and ignores the rest, while a translation written as "split the input and require
exactly two tokens" prints `invalid` and fails. That is the kind of divergence a translator must
notice, and it is invisible in the subtraction family.

A test caught a real collision: the first draft reused the stdin bytes `bad` for the unparseable
case, which is exactly what the subtraction family uses, and the two families reject the same bytes
differently. The case moved to `nope` and the property is now asserted, so no two families may
share a stdin string.

The lesson applied to this arm: two families still do not make a generalization claim, and the
guide says so rather than letting a second fixture imply progress. What they do give is the ability
to ask whether a change travels across programs, which the next arm measures.

### Proving a translation against a contract, and the PATH that hides the prover

The ownership corpus in `examples/mem_ownership_lifetimes/` grades with a different oracle: each
fixture carries a `contract.md`, a `proof.rs`, and the C program. The proof is a Kani harness that
asserts the contract over all `i32` values and `u8` modes, and it begins with
`#[path = "candidate.rs"] mod candidate;`. So the proof cannot run until a translation exists, and
when one does, the harness either proves the whole input space or prints a counterexample naming
the assertion.

```sh
kani proof.rs
```

Two things bit this session and are worth internalizing. First, `command -v kani` returned nothing
and that was read as "Kani is not installed", which made a whole gap look blocked. It was not:
`~/.cargo/bin/kani` reports Kani Rust Verifier 0.68.0 with CBMC 6.11.0, and `~/.cargo/bin` is
simply absent from the PATH a non-login shell gets. A missing prover and a missing PATH entry look
identical to `command -v`, and only one of them is a gap in the evidence. Check the binary by
absolute path before concluding anything.

Second, a harness that always passes proves nothing. The set here was checked with planted bugs:
three reference implementations verify (`VERIFICATION:- SUCCESSFUL`, exit 0), the same three, each
with one wrong mode return, fail with `assertion failed: candidate::… == expected` (exit 1), and
all 20
verify against contract-derived implementations in about eight seconds. The third group only shows
the harnesses are satisfiable, because its candidates come from the same expression the assertion
uses; the planted bugs are what show the harness discriminates.

What this buys is an oracle for the cases the C reference cannot judge. Every corpus mode 1 is
undefined behavior in C, so sanitizers can only report that the C side is broken, never what the
right answer is. The contract states the repaired behavior, and Kani checks the translation against
it across the entire input space rather than a sample.

Third, a proof that accepts a correct candidate is compatible with a proof that accepts everything.
The planted bugs are three hand-written cases; `scripts/mutate_oracle.py` generalizes them, applying
deterministic semantic mutations to a candidate and requiring the proof to reject each one:
the two match arms swapped, the guarded lower bound lowered by one, and the same bound raised by
one. Every mutant that still verifies is reported as a surviving mutant rather than as a kill, and
the sweep exits nonzero if any survives or if no mutation applied at all.

```sh
python3 -B scripts/mutate_oracle.py <fixture>/contract-derived --candidate <fixture>/contract-derived/candidate.rs
```

Measured on this corpus: 23 candidates (3 reference, 20 contract-derived), 3 mutations each, 69
mutant proofs, **69 rejected and none surviving**, about 30 seconds of prover time. That answers the
objection above for three mutation classes: these harnesses are not satisfied by a wrong mode
return or a shifted domain. It does not say they would reject a real mistranslation, since mutated
candidates are still built from the same code the proofs were written around, and it covers only
the mutations the script can express.

### Which docs to use

| Question | First source | How to pin it |
| --- | --- | --- |
| Does Rust provide this API? What does it guarantee? | [Rust standard library](https://doc.rust-lang.org/1.100.0/std/) | Match `rustc --version`; use that release in the URL. `rustup doc --path --std` only helps when the active toolchain is the one that compiles the harness and has its docs installed, which is not the case here (see below). |
| What does the borrow checker require of this ownership pattern? | [The Rustonomicon](https://doc.rust-lang.org/nomicon/) and the [Reference chapter on destructors](https://doc.rust-lang.org/1.100.0/reference/destructors.html) | The Nomicon is not versioned by release; the Reference is. Record which one the claim came from. |
| Why did this translation fail to compile? | [Rust error index](https://doc.rust-lang.org/error_codes/) | Quote the error code and the compiler release; the index follows current stable, so confirm the wording against the pinned release's page. |
| Does Rust 2021 allow or define this construct? | [Rust Reference](https://doc.rust-lang.org/1.100.0/reference/) | Match the compiler release and record the edition separately. |
| What must a user import or bring into scope to use a language feature? | [The Rust Programming Language](https://doc.rust-lang.org/1.100.0/book/) at the rustc release | The Reference defines constructs without saying what callers must import; the Book carries the in-scope rules. Cite the chapter and edition. |
| What does C11 define before translation? | [WG14 N1570, public C11 committee draft](https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf) | Cite section numbers. Distinguish defined, implementation-defined and undefined behavior. |
| What does the reference toolchain check? | [Clang UBSan documentation](https://clang.llvm.org/docs/UndefinedBehaviorSanitizer.html) | Record the actual compiler and flags; upstream documentation is not proof of coverage in a specific executable. |

A docs MCP such as [Context7](https://context7.com/docs/overview) is useful for discovering relevant pages and examples. Use public API names in remote queries, not project source, diagnostics or private tests. Open the official sources, select short excerpts, and record the version, URL and hash of the resulting local notes file. Feed that fixed file to the harness rather than letting retrieval change during a comparison. Neither Context7 nor any other remote service is needed to replay a candidate.

Measured 2026-11-30 against `/websites/doc_rust-lang_stable_std` (source reputation High, 85,947 snippets): a query for `read_to_string`, `read_until` and byte-oriented reading returned the current stable semantics, and `read_to_string` erroring on invalid UTF-8 and `read_until` retaining the delimiter both match the pinned 1.100.0 pages. The resolver reported `Version note: /websites/doc_rust-lang_stable_std has no indexed documentation for version 1.100.0; current documentation is served instead.` It therefore cannot pin the compiler release this harness compiles with, and a silent fallback to current docs is exactly the drift a comparison must reject. Keep Context7 as a discovery and cross-check aid; keep the versioned URLs and the hash-pinned notes file as the authoritative reference. Re-run this check if the pinned `rustc` version changes.

Offline documentation is not automatically documentation of the right release. Measured 2026-11-30 on
the machine that runs this harness: `rustc --version` reports `1.100.0 (0ef1bc386 2026-11-09) (Homebrew)`,
which rustup does not manage, and `rustup toolchain list` shows two toolchains. Only
`nightly-2026-08-21` has `share/doc/rust/html` (907 MB); the active stable toolchain has none. So
`rustup doc` here opens a different release from the one that compiles the candidates, and a local
docs server indexing those files would inherit the same drift that makes Context7 unusable as a pin.
Offline is a property of where the bytes live, not of whether they describe 1.100.0.

Fetching a pinned URL is not proof its content is unchanged; it is proof the page still resolves. Checked 2026-11-30 with plain HTTP GET: the 1.100.0 std, `BufRead`, `from_utf8` and Reference pages, the N1570 PDF, the UBSan page, the three Liquid pages, and both arXiv form of FABRICA all returned `200`. A later `404`, redirect to a different version, or a moved URL means this guide's citations are stale and the affected notes must be re-pinned.

For byte-oriented C input, start with N1570 §7.21.7.2 (`fgets`) or §7.21.8.1 (`fread`) and the target's input contract. On Rust 1.100.0, [`BufRead::read_until`](https://doc.rust-lang.org/1.100.0/std/io/trait.BufRead.html#method.read_until) retains the delimiter byte; it is not a drop-in `fgets` because it does not impose the C buffer bound. Use [`str::from_utf8`](https://doc.rust-lang.org/1.100.0/std/str/fn.from_utf8.html) only when the contract calls for validated text. If the C contract accepts arbitrary bytes, a UTF-8 requirement changes which inputs the Rust translation accepts.

Record the environment once, and record it mechanically:

```sh
python3 translator.py input.c --cases holdout.json \
  --context-file docs/c11-rust2021-context.txt --context-sha256 <digest> \
  --print-config > run-record.json
```

`--print-config` prints one JSON record: the SHA-256 and size of the C source, the grading manifest, the reference notes, the expected notes digest under `context_sha256` when `--context-sha256` is given, the `structure_summary` flag recording whether the deterministic source summary is sent to the model, the resolved `rustc` and C compiler versions, the exact Rust and C flag lists, the model ID and endpoint, the resolved generation bounds (`max_tokens`, `temperature`, `reasoning_effort`, each null when the flag is omitted), fuzz settings, and the timeouts. A `--verify-rust --json` report carries the same identity as its own `inputs` block, so each graded artifact self-describes; use `--print-config` for a translation run, where the report is not JSON. It reads files and queries compiler versions, but builds nothing and requests nothing, so a source that cannot compile still records. Compile flags are defined once in `translator.py` and appear in both the build commands and the record, so a flag change cannot drift between them. Store the record beside the report, and re-run it when any input changes; a changing digest means a different experiment. It does not validate that the recorded values are the ones you want.

The record path applies the same context checks as a translation run: the notes are size-checked and, when `--context-sha256` is given, verified byte-for-byte before anything prints, and a mismatch exits 1 with no record rather than recording an unchecked digest. Measured 2026-11-30: before that check existed, `--print-config` printed a record and exited 0 for a stale digest, writing the correct digest into the record without ever comparing it, so the artifact of a run whose pin was mistyped looked identical to a correct one. `context_sha256` and `context.sha256` are equal in every record, and unequal only in a failed run that produced no record at all.

`--print-config` belongs to the same mutually exclusive group as `--output` and `--verify-rust`, and `--dev-cases` is still gated to `--verify-rust --json`. A development manifest digest therefore is not part of this record: hash it yourself with `shasum -a 256 dev.json`, or read it from a `--verify-rust --json` run's `--dev-cases` handling. Combining the two flags is a usage error, not a merged record.

## When a model returns nothing

An endpoint can answer in an envelope the harness does not accept, and an empty `message.content` is otherwise undiagnosable. Measured 2026-11-30 against `LFM3-1.7B-calibrated-oQ8e` on the local oMLX endpoint: the request took 18.2s and returned `finish_reason` `tool_calls` with the Rust source inside `tool_calls[0].function.arguments` and no content field, and the harness reported:

```
Translation failed: model returned no answer text; finish_reason='tool_calls'; reply carried tool_calls: write
```

That message names the finish reason and any tool names, and nothing more. A tool call is not accepted as a translation: the contract asks for Rust in `message.content`, and a tool-call payload is a different reply shape, not the requested file.

Where the tool call comes from was narrowed read-only on 2026-11-30 against the same live endpoint, so the blocker is not opened as a server-config investigation first: the harness itself sends no `tools` field (`request_completion` in `translator.py` posts only `model` and `messages`); `GET /v1/mcp/tools` returns `{"tools":[],"count":0}`, so no MCP tool is injected by the server; and `GET /admin/api/models/LFM3-1.7B-calibrated-oQ8e/generation_config` exposes only `temperature`, `top_k`, `repetition_penalty` and `max_context_window`, with no tool toggle to flip. The tool-call-shaped reply therefore originates in the served model's own behavior, not in anything this harness or a registered MCP tool advertises.

What was measured on 2026-11-30, correcting an earlier one-line summary of that finding: the reply shape is **prompt-dependent**, so "serve it with tool calling disabled" is not actionable as written. On the first request, the reference-notes-plus-summary path returned content (7.4k to 29.6k chars, ending at the 8192-token cap), while the no-notes path returned `finish_reason='tool_calls'` with empty content in 1.1 s. On the repair turn after a failed candidate, the same model returned tool calls even on the notes path. Both arms therefore failed to produce a gradeable candidate, by opposite mechanisms: one rambles past the token cap, the other answers with a tool call. Measured results and the fixture that caught signed-overflow UB in the C oracle are in `/Users/vansh/Development/_hermes-artifacts/2026-11-30-lfm3-arm-retry/STATUS.md`.

A request knob removes the tool-call reply entirely (measured 2026-11-30, same model and endpoint). The otherwise identical repair request that returned `tool_calls` in 1.1 answered in `message.content` with 821 tokens when the request carried `reasoning_effort: low`; the first request under the same setting returned 328-545 tokens ending in `stop`, with no tool calls. So the tool-call shape is a request property, not a constant of the served model. What still blocks a grade is verbosity and shape: with `--max-tokens 900` the first reply was a complete program carrying one `E0599` (`read_to_string` on `Stdin` without `use std::io::Read;`), and the repair reply returned the corrected file wrapped in three separate code blocks interleaved with prose, which the extractor returns verbatim rather than guessing at, so it does not compile. Neither is a translation-quality result; the blocker sequence for the next run is set the reasoning level, raise the token cap until the reply ends in `stop`, then count a reply shape before counting a verdict.

### Repair requests name the reply shape they need

The repair message used to say only "Return a corrected complete Rust file." That wording was answered with an explanation, an interleaved code snippet and then the program again, which no single-block extractor can pick from. The request now names the shape it needs, exactly one fenced `rust` block and nothing else (`REPAIR_INSTRUCTION` in `translator.py`, asserted by the repair test so the wording cannot drift back).

Measured 2026-11-30, this makes the repair loop usable rather than only differently shaped. An arm run with `--reasoning-effort low --max-tokens 2500 --attempts 3` issued two repair requests and neither returned `tool_calls`, where the same loop at server defaults returned `tool_calls` after the first failed candidate. The candidates then failed with ordinary Rust knowledge gaps, `E0599` a missing `Read` import and then `E0433` an unresolved `io` module after the import was narrowed, which are semantic errors from an extracted block, not the syntax error a verbatim fenced reply produces.

The wording does not guarantee the shape. A later probe with the same instruction and the same failing candidate returned 12 fenced blocks and `finish_reason='length'`, which the extractor returns verbatim. Replying in one block is a request, not a contract, so the reported blocker is still reply shape and Rust knowledge, not translation quality, and no arm has compiled.

### Multi-block replies can stage the candidate that is already in them

The option recorded just above as a future decision is now implemented, in the narrow form that
needs no tie-case decision (`recover_from_blocks` in `translator.py`, with `fenced_source_blocks`
as the one fence scanner both paths share so they cannot drift apart). When a reply carries more
than one fenced block, each block is put through `check_explicit`, the same gate the candidate
faces, and a block is adopted **only when exactly one passes the build and the cases**. When none
or several pass, the caller requests a repair as before, because choosing among several
correct-looking blocks would invent which one is the file. The deciding evidence is the harness's
own gate, not a guess about intent, and the unchanged no-recovery path is pinned by a test so the
repair still runs when no block builds.

This is verified by tests, not yet by a live multi-block reply. The run in the next section
answered in single blocks each time, so the recovery path was never engaged and no build was spent
on it. The rule costs nothing when it does not apply, because a reply carrying one block skips it
entirely.

### The arm reached behavioral grading for the first time

Same settings (`--reasoning-effort low --max-tokens 2500 --attempts 3`), the 2026-11-30 re-run:
attempts 1 and 2 failed with the same `E0599` missing `Read` import, and **attempt 3 built and
passed cases 1-3**, then failed case 4 where `bad` input made the C reference exit 1 silently while
the candidate wrote `error: expected two integers on stdin` to stderr. So the failure moved from
compilation to behavior, which is the oracle working as designed rather than a harness defect, and
which no earlier arm reached. It is not attributed to the recovery change, which was not engaged in
that run: it is a different outcome of the same arm, and like the others it leaves the arm
ungradeable.

Practical routes, in order: request `--reasoning-effort low` (and bound generation with `--max-tokens` and `--temperature`), then use a model and endpoint that answer in message content on every turn, or accept extraction of `tool_calls[0].function.arguments` as a candidate input in a future change that says so explicitly. Do not treat that extraction as done today.

The first graded example of this behavior is recorded in `/Users/vansh/Development/_hermes-artifacts/2026-11-30-harness-first-live-arm/STATUS.md`; the extracted source failed to compile.

## Collect fresh verification evidence

Run the suite through one canonical entry point:

```sh
sh scripts/check_and_verify.sh
```

That script refuses to run against a dirty tree, runs the documented suite (`python3 -m unittest discover -v`), runs `check_docs.py`, `check_pins.py` and `sync_doc_tables.py --check` when those scripts and an artifact root are present, and prints the verified commit alongside the fresh output, so a "verified" claim always maps to a specific commit. Before the documentation gate existed, a commit could carry a green suite and a stale generated table: it happened, and `sync_doc_tables.py --check` failed only after the commit had been made. Each documentary check is skipped when its script is absent, so the script still runs from a copy that carries only itself. It contains no test exclusion and no local skip hack: the suite exits 0 as it stands, so nothing needs bypassing. A pass is fresh evidence only for the commit it names, not for later edits.

Never pipe this script. `bash scripts/check_and_verify.sh | tail -4` reports the exit status of
`tail`, so a failing suite reaches the push that follows it: that happened on 2026-11-30, when a
no-op test still pushed a commit whose suite had one failure. Redirect to a file and read the file
back instead, or run it unpiped.

Two refusals were missing until they were observed producing false passes on 2026-11-30. The run
printed `VERIFICATION PASSED at 36de26a: suite green` with `note: could not read the test count`,
because the evidence file had already been removed by the script's own exit trap, and the count
`sed` could not read was allowed to fall through to a pass. Separately, an `--amend` during the
suite left the pass labelled with the older commit while the push carried the newer one. So the
script now fails when no `Ran N tests` line is readable, and fails when HEAD differs at the end of
the run from the commit it started on. `SUITE_CMD` exists only so `tests/test_translator.py` can
exercise those refusals end to end in a throwaway repository; leave it unset when collecting
evidence.

Static analysis is environment-dependent. `pyright-cli` is not installed here and `npx --offline` fails (npm registry cache miss, verified 2026-11-30), so the script prints a clean skip rather than treating the missing binary as a pass. `STRICT_STATIC=1` turns that skip into a failure for environments where pyright is expected. When pyright is available, run it with the pinned arena:

```sh
pyright -P docs/pyrightconfig.json -p . ./translator.py
```

`docs/pyrightconfig.json` roots module resolution at the repository root through `executionEnvironments`. That pin is the fix for the false error this command produced earlier: with no config at the root, pyright resolved modules outside the project and emitted `/tmp`-style diagnostics that blocked a correct tree. The config file records the environment caveat in a `"//"` key, because pyright reads the file as data, not as a guarantee the tool is present.

## Apply FABRICA's method, not its benchmark claims

[FABRICA, arXiv:2608.25124v1](https://arxiv.org/html/2608.25124v1) is a CUDA-to-CSL study. It separates domain references, development feedback, and held-out inputs and keeps optimization behind a correctness gate. For this project:

1. Write the contract and representative development cases first. Use independent expected outputs when possible. A broken or unsupported reference is not a Rust failure.
2. Use `--cases dev.json` for generation and repairs. Use a separate file with fresh cases through `--verify-rust --json --dev-cases dev.json` after the final candidate. Check for near-duplicate inputs yourself. Do not include holdout input, expected output, or reference solutions in context notes or feedback.
3. Record build, supported-input agreement, expected rejection, and bounded proof outcomes separately. Do not optimize candidates until they pass the checks that matter. Keep model, context bytes, build flags, candidate bytes, cases and seeds with results; `--print-config` captures most of that record mechanically.
4. To study context quality, start with equal-budget no-notes vs pinned-notes arms. To study repair feedback, give the two arms the same initial candidate and revision budget; change only the feedback. Combining these interventions changes two things at once.

### A capped run says what consumed the cap

`token_limit` on its own points at the wrong fix. Every capped run measured in this harness so far was
the model answering with a tool call and no text, which a larger cap only delays, and the arm that did
raise 5000 to 12000 changed nothing. The cap line now carries the evidence:
`[finish_reason='length', completion_tokens=8000, 7000 characters of text]`, and
`repeat_arm.py` records it as `limit_detail` on the run's row, so the next arm can separate "lost the
budget to a tool call" from "lost it to long text" from its own log instead of re-running to find out.

### Grade every arm at once, and read the development and held-out columns side by side

`arm_inventory.py` pools what the run summaries recorded, which is the development outcome only. The
held-out split and the contract verdict live in the saved candidates, so `scripts/grade_table.py`
resolves each arm's fixture from its own identity block, grades it, caches the result next to the arm
keyed by the summary's sha256, and prints one pooled table.

```sh
python3 scripts/grade_table.py /Users/vansh/Development/_hermes-artifacts/2026-12-0*
```

```
<!-- generated:grades -->
model                        fixture               cap        notes    prompt arms runs     dev    both  contract
-----------------------------------------------------------------------------------------------------------------
Inkling-2-Mini-4bit          bitmap_flags        32000 pin:b244dc8f   builtin    1    1     1/1     1/1       1/1
Inkling-2-Mini-4bit          bitmap_flags         8000 pin:b244dc8f   builtin    2    4     0/4     0/4         -
Inkling-2-Mini-4bit          checked_divide      32000 pin:b244dc8f   builtin    1    2     2/2     2/2       2/2
Inkling-2-Mini-4bit          checked_divide       8000 pin:b244dc8f   builtin    1    3     1/3     1/3       1/1
Inkling-2-Mini-4bit          csv_field_count      8000         none   builtin    1    5     5/5     5/5       5/5
Inkling-2-Mini-4bit          csv_field_count      8000 pin:b244dc8f   builtin    2    5     5/5     5/5       5/5
Inkling-2-Mini-4bit          run_length_encode    8000 pin:b244dc8f   builtin    1    5     0/5     0/5         -
LFM3-1.7B-calibrated-oQ8e    bitmap_flags        16000 pin:b244dc8f   builtin    1    6     0/6     0/6       0/2
LFM3-1.7B-calibrated-oQ8e    bitmap_flags         8000 pin:b244dc8f   builtin    1    6     0/6     0/6       0/3
LFM3-1.7B-calibrated-oQ8e    checked_divide      12000 pin:1ae1fd3f   builtin    1    3     0/3     0/3         -
LFM3-1.7B-calibrated-oQ8e    checked_divide       5000 pin:1ae1fd3f   builtin    1    3     0/3     0/3         -
LFM3-1.7B-calibrated-oQ8e    checked_divide       5000 pin:3071be07   builtin    1    3     0/3     0/3         -
LFM3-1.7B-calibrated-oQ8e    checked_divide       8000         none   builtin    2   17    3/17    3/17      0/15
LFM3-1.7B-calibrated-oQ8e    checked_divide       8000 pin:3071be07   builtin    1    3     0/3     0/3       2/3
LFM3-1.7B-calibrated-oQ8e    checked_divide       8000 pin:48ef3ae9   builtin    2   15    3/15    2/15      3/12
LFM3-1.7B-calibrated-oQ8e    checked_divide       8000 pin:b244dc8f   builtin    6   65   15/65    8/65     17/59
LFM3-1.7B-calibrated-oQ8e    csv_field_count     16000 pin:b244dc8f   builtin    1    3     0/3     0/3       0/1
LFM3-1.7B-calibrated-oQ8e    csv_field_count     32000 pin:b244dc8f   builtin    1    5     0/5     0/5       0/3
LFM3-1.7B-calibrated-oQ8e    csv_field_count      8000 pin:b244dc8f   builtin    2   11    0/11    0/11         -
LFM3-1.7B-calibrated-oQ8e    csv_field_count      8000 pin:b244dc8f p:37a2aa3f    1    6     0/6     0/6         -
LFM3-1.7B-calibrated-oQ8e    csv_field_count      8000 pin:b244dc8f p:47e55123    1    6     0/6     0/6         -
LFM3-1.7B-calibrated-oQ8e    csv_field_count      8000 pin:b244dc8f p:f1d11b7e    1    6     0/6     0/6       0/1
LFM3-1.7B-calibrated-oQ8e    length_prefixed      3000 pin:5a9436de   builtin    1   24    0/24    0/24      0/16
LFM3-1.7B-calibrated-oQ8e    length_prefixed      8000 pin:5a9436de   builtin    2   48    8/48    8/48      4/35
LFM3-1.7B-calibrated-oQ8e    length_prefixed      8000 pin:b244dc8f   builtin    2   48    9/48    9/48      4/35
LFM3-1.7B-calibrated-oQ8e    run_length_encode    8000 pin:b244dc8f   builtin    1    5     0/5     0/5         -
<!-- /generated -->
```

Four things the columns separate that a single pass count cannot:

- **The `notes` column is part of the condition, and adding it corrected a published figure.** LFM3's
  "6 of 42 on `checked_divide` at cap 8000" was a pool of three different pinned-notes revisions
  (`3071be07` 3 runs, `48ef3ae9` 15, `b244dc8f` 24). The totals still sum to 6 of 42 development, 4 of 42
  both, 9 of 37 contract, but no single condition produced that number, so the pool is now three rows and
  the earlier sentence was wrong to call it one arm.
- **6 of 42 on development is 4 of 42 on both splits.** Per condition: `b244dc8f` is 3/24 on development
  and 2/24 on both, `48ef3ae9` is 3/15 and 2/15. One candidate in each passes every development case and
  fails a held-out one. That gap is what the held-out set is for, and it is invisible in the `passed`
  column of a run summary, which only ever knows the development cases.
- **A candidate can satisfy the contract and still fail behaviour, and the reverse.** The contract column
  totals 9 of 37 while behaviour totals 4 of 42; the contract is a shape check, not a correctness check,
  which is why the two are reported apart.
- **A dash is a fact.** `-` means no candidate existed to check, which is different from `0/n`. Three of
  the bitmap and checked_divide rows have nothing to grade, so the contract column has no denominator.

A dash and a zero must never be confused, so the table never prints `0/0`.

### A passing run can still miss the contract

The contract gate compiles the candidate as a library and calls the helper the contract names, so a run can pass
every case and still fail the contract on one keyword. On `length_prefixed` that is most of the passes: the
fixture asks for `pub fn frame_stats`, every passing run declared that function, and most of them left the
visibility off, which is legal in a standalone program and therefore never mentioned by rustc. The same check
on `checked_divide` finds no such run, so this is a property of what the fixture asks for, not of the models.

<!-- generated:contract -->
arm                       passing runs  declares the helper  exposes it  private  absent
----------------------------------------------------------------------------------------
length_prefixed, control  6             6                    1           5        0
checked_divide, control   2             2                    2           0        0
checked_divide, hint      6             6                    6           0        0
<!-- /generated -->

The reason this is worth a table rather than a sentence: a private helper is a silent contract failure. Nothing
in the compile, grade, or repair loop can see it, so the arm records a pass and the contract column quietly
disagrees. Whether the arm should grade the contract before it calls a run passed is an open question, and it
would be a new flag rather than a change in what an existing arm means.

### The notes may be doing nothing, and that is measurable

The recurring question behind this harness is whether better Rust and C context actually buys passes. It
is answerable by ablating the notes and changing nothing else: same model, same fixture, same cap, same
cases, same contract, same attempt budget, only `--context-file` omitted.

```
Inkling-2-Mini-4bit  csv_field_count  8000  pin:b244dc8f  2 arms   5 runs  5/5 dev  5/5 both  5/5 contract
Inkling-2-Mini-4bit  csv_field_count  8000  none          1 arm    5 runs  5/5 dev  5/5 both  5/5 contract
```

Five of five with the 7 KB pinned notes, five of five without them, first attempt each time and no
repairs. On this fixture the model does not need the notes, so the notes are not the reason for the pass
and a "context server" would have nothing to explain here.

The same ablation on the model that fails, `LFM3-1.7B-calibrated-oQ8e` on `checked_divide` at cap 8000,
one notes revision (`b244dc8f`), the built-in prompt in both arms, five runs each:

```
LFM3-1.7B-calibrated-oQ8e  checked_divide  8000  pin:b244dc8f  builtin  1 arm  5 runs  0/5 dev  0/5 both  0/5 contract
LFM3-1.7B-calibrated-oQ8e  checked_divide  8000  none          builtin  1 arm  5 runs  1/5 dev  1/5 both  0/5 contract
```

Zero of five with the notes, one of five without; Fisher exact two-sided p = 1.00. So on this pair the
notes are not merely insufficient, they are indistinguishable from absent, and the single no-notes pass is
noise rather than a demonstration that the notes hurt. The arm does not show that documentation cannot
help LFM3; it shows that this document, at this budget, does not.

Both tables in this section are transcripts of `grade_table.py` on the two ablation roots; reproduce them
with:

```
python3 -B scripts/grade_table.py /Users/vansh/Development/_hermes-artifacts/2026-12-02-notes-ablation /Users/vansh/Development/_hermes-artifacts/2026-12-02-lfm3-notes-ablation
```

Older rows predate prompt digests in `identity`, and are read from their recorded `arm_args` instead:
arguments with no `--system-prompt-file` mean the built-in prompt, a named file is hashed, and a named file
that no longer exists is reported `unknown` rather than guessed at. The backfill is mechanical, so a row
that says `builtin` really was run that way.

What this does not show, and should not be quoted as showing:

- That notes never help. It shows they are not load-bearing on `csv_field_count` for a 4-bit Mini model
  that already knows `libc`'s string functions. `checked_divide` and `bitmap_flags` are the fixtures where
  the notes might matter, and the model that fails them (LFM3) fails on budget and format, not on
  knowledge: its capped runs spend the whole cap writing text. `cap_shape.py` puts numbers on that: LFM3's
  capped runs on `csv_field_count` at cap 8000 write a median of 27 to 30 KB of code with
  `reasoning_tokens=0`, and at cap 16000 a median of 56 KB, still capped. The 91 % reasoning share belongs
  to Inkling's capped `bitmap_flags` run at 1.6 KB of text, not to LFM3. That earlier sentence attributed
  one model's failure shape to the other and is corrected here.
- That the notes are useless to a weaker model in general. The matched LFM3 pair above answers it for one
  fixture at one cap: no detectable effect, one pass either way. It does not answer it for a model at the
  boundary of ability, which is where documentation would have to pay for itself.

So the honest ordering, if more context is on the table, is: ablate first on a fixture where the model
sits at the boundary, then decide whether to build retrieval. Two arms of five runs cost about twenty
minutes of local compute; a context server costs a service to keep alive.

### A cap says how many runs stopped, not why

`token_limit` is one label over three different failures, and they need opposite fixes. A run can spend its
budget on reasoning it does not show you, on a tool call that never returns, or on plain verbosity. Each
capped run already records which, in its `limit_detail`; `cap_shape.py` reads it back per arm:

```
python3 -B scripts/cap_shape.py /Users/vansh/Development/_hermes-artifacts/2026-12-0*
```

The two models in this guide fail in opposite shapes, which no pass count could tell you:

| model | fixture | cap | capped | median text | KB range | median tokens | reasoning share |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Inkling-2-Mini-4bit | `bitmap_flags` | 8000 | 1 | 1.6 KB | 1.6 | 8000 | 0.910 |
| LFM3-1.7B-calibrated-oQ8e | `csv_field_count` | 8000 | 6 | 28.6 KB | 27.5-29.8 | 8000 | 0.000 |
| LFM3-1.7B-calibrated-oQ8e | `csv_field_count` | 16000 | 2 | 56.1 KB | 56.1 | 16000 | 0.000 |
| LFM3-1.7B-calibrated-oQ8e | `csv_field_count` | 32000 | 2 | 59.4 KB | 0.6-118.2 | 32000 | 0.497 |
| Inkling-2-Mini-4bit | `run_length_encode` | 8000 | 5 | 0.0 KB | 0.0 | 8000 | 1.000 |
| LFM3-1.7B-calibrated-oQ8e | `run_length_encode` | 8000 | 5 | 29.6 KB | 29.1-30.0 | 8000 | 0.000 |

Inkling reasons itself out of the cap and shows almost nothing for it; LFM3 writes twenty-eight kilobytes of
C-style Rust and never closes the fence, so doubling the cap to 16000 doubles the text instead of finishing
it. `--reasoning-effort low` therefore cannot help LFM3, and a measured arm confirms it: five of five runs
on `csv_field_count` at cap 8000 with effort low were `token_limit`, all with `reasoning_tokens=0`.

Raising the cap far enough stops being a verbosity problem and turns into two different ones. At cap 32000
the same fixture gives three `build_failed` runs (`E0425`, `E0599`, `E0308`) and two `token_limit` runs whose
shapes disagree: one wrote 118 KB of text having reasoned nothing, the other produced 608 characters after
31 831 reasoning tokens, which is the reasoning loop LFM3 does not exhibit at cap 8000. That disagreement is
why the table carries a range column: the median of 59.4 KB is the mean of two runs, neither of which is
near it, and an arm whose runs cluster within a kilobyte of each other shows that too. A median alone would
have hidden the one finding this arm produced. Passes: none at
8000, 16000 or 32000. The cap is not the binding constraint on this fixture; the fourth attempt at a larger
budget would buy more of the same.

### A capped run may already hold a complete program, and the harness was deleting it

The cap is not always the whole story. LFM3's capped replies are 27 to 31 KB of text, and the first kilobyte of
one of them is a `fn frame_stats` with a plausible byte loop: the model writes a program, then keeps talking
until the budget runs out. Until now every such run was a total loss, because a truncation raised before the
reply was ever looked at. `--recover-fenced-truncation` looks: if the reply closed a fenced block that declares
`fn main`, that block becomes the candidate, and the run is graded like any other. The flag is off by default
because an arm recorded without it must keep its meaning, and a salvaged run prints where its candidate came
from and is counted in `run-summary.json` under `salvaged_from_truncation`.

The first rule was "exactly one closed fenced block", and it salvaged nothing: the recorded replies carry up to
52 fence lines, because the model illustrates its own argument with snippets after the program. The rule is now
the largest closed Rust block that declares `fn main`. `scripts/replay_salvage.py` applies it to replies that
were already recorded, so the question is answered without spending a single token of generation:

```sh
python3 -B scripts/replay_salvage.py /Users/vansh/Development/_hermes-artifacts/2026-12-02-byte-char-doc/doc-24 \
  --input-c examples/C_source_files/length_prefixed/length_prefixed.c \
  --cases tests/fixtures/length_prefixed/dev.json --json <out>.json
```

<!-- generated:salvage -->
| arm | capped | recovered | builds | passes | no closed program |
| --- | --- | --- | --- | --- | --- |
| doc-24 (context 5a9436de) | 11 | 8 | 0 | 0 | 3 |
<!-- /generated -->

Eight of the eleven capped runs do contain a program, and none of the eight compiles. That is the result: on
this fixture the salvage recovers text the harness was throwing away, and the text is not a near-miss that one
repair would finish. Run 1 is representative — it calls `io::read` on a `Vec` slice and reads a length byte
from an empty buffer, which is a wrong model of the API rather than a typo. The three runs it cannot recover
(11, 12, 15) opened a single fence and never closed it, so the program really was cut in half.

The live arm answers the other half, on the same fixture and settings with only the flag changed:

<!-- generated:truncation -->
| arm | passed | build failed | disagreed with a case | capped | salvaged |
| --- | --- | --- | --- | --- | --- |
| without the flag | 5 | 8 | 0 | 11 | 0 |
| with the flag, cap 8000 | 3 | 17 | 3 | 1 | 6 |
| with the flag, cap 3000 | 0 | 12 | 4 | 8 | 7 |
<!-- /generated -->

The cap stops being the dominant outcome: eleven capped runs become one, six replies are salvaged, and every
salvaged block reaches the compiler and the grader, which is information the arm did not have before. Passes
still fall, 5 to 3 (Fisher 0.461, capped 1 of 24 against 11, Fisher 0.188), and that fall is sampling noise
rather than a cost of the flag: a model that stops early with a good answer is unaffected by what the harness
does with a rambling reply. The two numbers that moved causally are the capped count and the seventeen build
failures, because salvaged blocks are mostly code that does not compile, and one of the six did pass after two
repairs.

The third row asks whether the cap can come down now that the program is kept: it cannot. At 3000 tokens eight
replies are cut before the fence closes, so salvage has nothing to recover, and passes go to none of twenty-four
(Fisher 0.234 against the 8000 arm; capped 8 against 1 at 0.023). The 8000 cap is buying the closed block, not
the narration.

So the flag is worth keeping for what it does to measurement, not for what it does to the pass count. An arm
recorded with it grades nearly every run; an arm recorded without it silently drops half its runs and reports a
pass rate over the survivors. That is the same error as the capped-run denominator fixed earlier, one level up.

### A build failure has a code, and the codes are what tell you what to fix

`run-summary.json` records `build_detail.error_code` for every failed build, which a pass count hides just as
thoroughly as the cap hid the reason for a token limit. `scripts/error_shape.py` reads it back:

```sh
python3 -B scripts/error_shape.py /Users/vansh/Development/_hermes-artifacts/2026-12-0*
```

| fixture | cap | arm | runs | failed | compiler errors |
| --- | --- | --- | --- | --- | --- |
| `checked_divide` | 8000 | `runs-12` | 12 | 11 | `E0599` x4, `E0428` x3, `E0277` x3, `E0308` x1 |
| `checked_divide` | 8000 | `no-notes` | 5 | 4 | `E0277` x2, `E0308` x1, `E0614` x1 |
| `csv_field_count` | 32000 | `lfm3-csv-32000` | 5 | 3 | `E0425` x1, `E0599` x1, `E0308` x1 |

Two readings, both bounded by five to twelve runs per arm and neither generalising past this model. On
`checked_divide` the failures cluster: `E0599` (no method on this type) and `E0428` (defined multiple times)
point at the same habits, a trait method the model assumes exists and a definition it emits twice, and
`E0277` (unsatisfied trait bound) is the trait-scope problem the notes section already describes. On
`csv_field_count` at cap 32000 there is no cluster at all: three failures, three different codes, which is
what a model that has not got the program right looks like rather than a model with one repeated mistake.
An error histogram over three runs is a lead for the next arm, not a diagnosis.

### The two models fail in opposite shapes on a program neither has seen

`run_length_encode` at cap 8000 ends the same way for both models, five capped runs and no passes, and the
cap-shape table shows they get there from opposite directions. Inkling's five capped runs emitted a median of
**0.0 KB** with a reasoning share of 1.000: it spent the whole budget thinking and returned nothing to build.
LFM3's five wrote 29.6 KB of text with no reasoning at all. The pairing reproduces on a fourth program what
`bitmap_flags` and `csv_field_count` showed separately, so it is a property of the two models rather than of
one fixture.

What it does not say is that either model cannot translate this program. A run that never emits text has not
failed to translate, it has failed to answer, and both arms are at the same cap that LFM3 already exceeded on
`csv_field_count` without passing. Until an arm runs here with a budget that is not binding, the honest
reading of 0/5 is "the cap decided this", not "the model cannot do this".

A dash in the table means no capped run in that arm carried a `limit_detail`, which is different from a
median of zero.

### The tables here are generated, not typed

Both tables above are copies of what the tools print, and a copy drifts. The first hand-written version
of the grading table was missing its separator row, had narrower columns, and abbreviated the outcome
list with `...`; the inventory table was three runs off in one denominator a few hours earlier. So the
tables are now rendered from the artifacts into marked blocks:

```sh
python3 scripts/sync_doc_tables.py docs/TRANSLATION_HARNESS.md --check   # exit 1 on drift
python3 scripts/sync_doc_tables.py docs/TRANSLATION_HARNESS.md --write   # rewrite in place
```

`--check` fails on any difference, including trailing whitespace, and prints the lines that disagree.
Grading is read from the caches beside each arm, so the check never compiles anything and cannot itself
change a number; if a cache is missing it errors rather than regenerating a figure quietly. The
generators read the artifact directories that hold `run-summary.json`, never the document, so a drifted
table cannot become its own source. The one exception is the contents block at the top, which is generated
from this document's own headings: it carries no numbers, so the only thing it can be wrong about is which
sections exist, and it goes stale the moment a heading is renamed.

### Every arm on disk, in one table, read out of the summaries

`scripts/arm_inventory.py` scans `run-summary.json` files and groups arms by the four fields that make
them comparable: model, program, cap, and cases. Nothing is typed from memory, so a rate cannot drift
away from the arm that produced it.

```sh
python3 scripts/arm_inventory.py /Users/vansh/Development/_hermes-artifacts/2026-12-0*
```

```
<!-- generated:inventory -->
model                          program                   cap        notes    prompt arms runs pass   rate  outcomes
-------------------------------------------------------------------------------------------------------------------
Inkling-2-Mini-4bit            bitmap_flags.c          32000 pin:b244dc8f   builtin    1    1    1  1.000  passed 1
Inkling-2-Mini-4bit            bitmap_flags.c           8000 pin:b244dc8f   builtin    2    4    0  0.000  token_limit 4
Inkling-2-Mini-4bit            checked_divide.c        32000 pin:b244dc8f   builtin    1    2    2  1.000  passed 2
Inkling-2-Mini-4bit            checked_divide.c         8000 pin:b244dc8f   builtin    1    3    1  0.333  passed 1, token_limit 2
Inkling-2-Mini-4bit            csv_field_count.c        8000         none   builtin    1    5    5  1.000  passed 5
Inkling-2-Mini-4bit            csv_field_count.c        8000 pin:b244dc8f   builtin    2    5    5  1.000  passed 5
Inkling-2-Mini-4bit            run_length_encode.c      8000 pin:b244dc8f   builtin    1    5    0  0.000  token_limit 5
LFM3-1.7B-calibrated-oQ8e      bitmap_flags.c          16000 pin:b244dc8f   builtin    1    6    0  0.000  build_failed 2, token_limit 4
LFM3-1.7B-calibrated-oQ8e      bitmap_flags.c           8000 pin:b244dc8f   builtin    1    6    0  0.000  build_failed 3, token_limit 3
LFM3-1.7B-calibrated-oQ8e      checked_divide.c        12000 pin:1ae1fd3f   builtin    1    3    0  0.000  token_limit 3
LFM3-1.7B-calibrated-oQ8e      checked_divide.c         5000 pin:1ae1fd3f   builtin    1    3    0  0.000  token_limit 3
LFM3-1.7B-calibrated-oQ8e      checked_divide.c         5000 pin:3071be07   builtin    1    3    0  0.000  token_limit 3
LFM3-1.7B-calibrated-oQ8e      checked_divide.c         8000         none   builtin    2   17    3  0.176  build_failed 9, passed 3, reached_grading_failed 3, token_limit 2
LFM3-1.7B-calibrated-oQ8e      checked_divide.c         8000 pin:3071be07   builtin    1    3    0  0.000  reached_grading_failed 3
LFM3-1.7B-calibrated-oQ8e      checked_divide.c         8000 pin:48ef3ae9   builtin    2   15    3  0.200  build_failed 9, passed 3, token_limit 3
LFM3-1.7B-calibrated-oQ8e      checked_divide.c         8000 pin:b244dc8f   builtin    6   65   15  0.231  build_failed 38, passed 15, reached_grading_failed 6, token_limit 6
LFM3-1.7B-calibrated-oQ8e      csv_field_count.c       16000 pin:b244dc8f   builtin    1    3    0  0.000  build_failed 1, token_limit 2
LFM3-1.7B-calibrated-oQ8e      csv_field_count.c       32000 pin:b244dc8f   builtin    1    5    0  0.000  build_failed 3, token_limit 2
LFM3-1.7B-calibrated-oQ8e      csv_field_count.c        8000 pin:b244dc8f   builtin    2   11    0  0.000  token_limit 11
LFM3-1.7B-calibrated-oQ8e      csv_field_count.c        8000 pin:b244dc8f p:37a2aa3f    1    6    0  0.000  token_limit 6
LFM3-1.7B-calibrated-oQ8e      csv_field_count.c        8000 pin:b244dc8f p:47e55123    1    6    0  0.000  token_limit 6
LFM3-1.7B-calibrated-oQ8e      csv_field_count.c        8000 pin:b244dc8f p:f1d11b7e    1    6    0  0.000  build_failed 1, token_limit 5
LFM3-1.7B-calibrated-oQ8e      length_prefixed.c        3000 pin:5a9436de   builtin    1   24    0  0.000  build_failed 12, reached_grading_failed 4, token_limit 8
LFM3-1.7B-calibrated-oQ8e      length_prefixed.c        8000 pin:5a9436de   builtin    2   48    8  0.167  build_failed 25, passed 8, reached_grading_failed 3, token_limit 12
LFM3-1.7B-calibrated-oQ8e      length_prefixed.c        8000 pin:b244dc8f   builtin    2   48    9  0.188  build_failed 17, passed 9, reached_grading_failed 9, token_limit 13
LFM3-1.7B-calibrated-oQ8e      run_length_encode.c      8000 pin:b244dc8f   builtin    1    5    0  0.000  token_limit 5
<!-- /generated -->
```

Two corrections this table forced, both made in place above:

- **"Thirty zero-pass runs" was twenty-seven.** Four prompt arms at cap 8000 (6 runs each) plus one arm at
  16000 (3 runs). The claim that LFM3 never passes `csv_field_count` survives; the denominator did not.
- **LFM3 does pass a fixture: 6 of 42 on `checked_divide` at cap 8000.** So "zero passes" is a fact about
  `csv_field_count` and `bitmap_flags` only. Any sentence claiming LFM3 cannot translate at all is wrong,
  and the honest form is "0 of 27 on `csv_field_count`, 0 of 6 on `bitmap_flags`, 6 of 42 on
  `checked_divide`". The interesting inversion is that the fixture it fails completely is the one with a
  byte-level streaming contract, not the one with the checked arithmetic.

The table also shows why pooling by model alone would be dishonest: cap 5000, 8000, 12000 and 16000 arms
of the same model are separate rows.

### A capped run now says how much of the budget was thinking

The previous section rests on `text_chars: 0` meaning "the reasoning ate the budget". That is an
inference from an empty string. The server reports the split in `usage.completion_tokens_details`, so
`token_limit_detail` now records `reasoning_tokens=N` next to `completion_tokens`, and
`repeat_arm.limit_detail` carries it as a number (None, not 0, when the server does not report it).

First run under the new field, Inkling-2-Mini-4bit on `bitmap_flags`, cap 8000, one attempt:

```
token_limit {'finish_reason': 'length', 'completion_tokens': 8000,
             'text_chars': 1606, 'tool_call': False, 'reasoning_tokens': 7284}
```

91% of the budget went to reasoning before 1,606 characters of text appeared. "The budget went to
thinking" is now a recorded number in the arm summary rather than a reading of an empty string, and a
later arm can quote the share instead of the character count.

Arms recorded before this field existed carry `reasoning_tokens: null`; nothing retroactive can be
recovered from their logs, and the guide's earlier claims about them remain inferences and are labelled
as such.

### A fixed cap is not fixed effort across models

The same model on the other two fixtures, same notes, contract, prompt and cap:

| fixture | runs | dev | both splits | contract | candidates |
| --- | --- | --- | --- | --- | --- |
| `csv_field_count` | 5 | 5/5 | 5/5 | 5/5 `api-ok` | 5 |
| `checked_divide` | 3 | 1/3 (0.01-0.91) | 1/1 distinct | 1/1 `api-ok` | 1 |
| `bitmap_flags` | 3 | 0/3 (0.00-0.71) | n/a | n/a | 0 |

Five of six capped runs are `token_limit`, and four of those five recorded **zero visible characters**
with `completion_tokens: 8000`: the reasoning consumed the whole budget before any code was emitted. LFM3
fails by writing twenty-seven thousand characters of deliberation inside the code block; Inkling fails by
producing nothing visible at all. A cap held equal across the two models is therefore not effort held
equal, and a cross-model claim has to say which one it is holding.

`checked_divide` run 2 passed dev, holdout and the contract with `api-ok`. That contract names
`checked_div` and `checked_rem`, so the candidate had to make a real call under the stricter gate, and it
did. Until that run, the only thing that had ever satisfied the call-form rule was the hand-written
reference.

Then the same model, same fixtures, same notes, prompt and contract, at cap 32000: `bitmap_flags` **one
run, passed on the first attempt**, and `checked_divide` **two runs, both passed on the first attempt**,
every one dev and holdout and `api-ok` with no repair used. So the three bitmap caps and the two
checked_divide caps at 8000 were budget, not capability, and the quotes are "0 of 4 at 8000, 1 of 1 at
32000" and "1 of 3 at 8000, 2 of 2 at 32000".

That also corrects a sentence earlier in this document which said the cap "is not the lever". It was
measured on LFM3, which writes commentary inside the code block and writes more of it when given more
room. For a reasoning model the cap binds before the code starts. Both statements are true of their own
model, and the general rule is that a cap result is a statement about a model's use of its budget, never
about the task.

### The contract gate measured its own default, twice

Grading the second-model arm turned up a candidate that met the `csv_field_count` contract exactly and
was reported `no-checked-op`. Two faults, both in `check_contract.py`:

1. `required = arguments.require_op or list(CHECKED)` made `checked_div` / `checked_rem` /
   `checked_div_rem` mandatory for **every** fixture, so the csv and bitmap contracts were scored against
   a rule that appears nowhere on their pages. Their `no-checked-op` verdicts were the gate's default, not
   the contract's requirement.
2. The test was `token in body`, and the body includes the signature, so `pub fn checked_div_rem(...)`
   satisfied "uses a checked operation" while the function divided with `/`. A declaration was being read
   as a call.

The gate now reads the operation out of the contract. No token named, no operation required, and it says
so in words. A token named, and the candidate must contain a **call** of the form `.checked_div(`,
`.checked_rem(` or `.checked_div_rem(`. `--require-op` remains an explicit override.

Rates already published that this touches, and how to read them now:

| arm | published | corrected reading |
| --- | --- | --- |
| csv cap-16000, built-in | contract 0/1 | signature-only result; quote it as behaviour (dev 0/3) |
| bitmap arms | any `no-checked-op` | the gate's default, not the contract |
| checked_divide arms | contract rate stands | now stricter: a declaration no longer counts as a use |
| csv second-model | `no-checked-op` | `api-ok` under the corrected gate |

The rule this earns: a gate reads its criterion from the artefact it grades, and an identifier that
appears in a declaration is not evidence that it is used.

### A second model passes the fixture five times out of five

The open question after twenty-seven zero-pass runs was whether `csv_field_count` is hard or LFM3 is unable.
`Inkling-2-Mini-4bit` ran the same fixture, notes (`b244dc8f…`), contract, built-in prompt, cap 8000,
temperature 0.1, low reasoning effort: **5 of 5 runs pass dev and holdout**, five distinct candidates,
two of them after a repair attempt.

| model, built-in prompt, cap 8000 | passes | rate |
| --- | --- | --- |
| LFM3-1.7B-calibrated-oQ8e | 0 of 6 | 0/6 |
| Inkling-2-Mini-4bit | 5 of 5 | 5/5 |

Fisher exact, two-sided, 5/5 against 0/6: p = 0.0022. Pooling all LFM3 csv arms gives 0 of 27 (four
prompt arms, 6 runs each, at cap 8000, plus 3 at cap 16000) and p = 4.97e-06 against Inkling's 5 of 5, but that compares four prompts to one, so the built-in-to-built-in number is the one to
quote.

Three caveats the numbers do not carry on their own. Inkling spends reasoning tokens before its answer,
so 8000 covers thinking and code together and the arms are not cap-equivalent; with `max_tokens` 16 it
returned empty content after 14 reasoning tokens. Cold load was 20.3 s and sustained decode about
29 tokens/s, so a timed comparison must discard warm-up. And loading Inkling evicts LFM3, so the next
LFM3 arm begins cold.

What it settles: the fixture, reference, cases and contract are passable by a competent local model, and
the harness detects a pass when one occurs, including through the repair path. What it does not: any rate
for either model beyond what was measured, or anything about the other two fixtures, which Inkling has
not run.

### An unfinished candidate is not a wrong one, and now says so

Iteration 60 ended with a run whose candidate contained a match arm of literal `{ ... }`: `rustc`
reported `unexpected token: ...` and `E0586`, the repair reproduced the placeholder, and the summary
recorded `build_failed (E0586)` exactly as it records a type error. Those two need different fixes, and
the summary could not tell them apart.

`elision_note()` now inspects the candidate that failed to compile and, when it carries `{ ... }`,
`todo!()`, `unimplemented!()` or `/* ... */`, appends to the compile message:

```
; the candidate elides code ({ ... }) instead of writing it
```

`repeat_arm.build_detail()` records `{"error_code": ..., "elision": true|false}` on every build failure,
so an elided candidate is countable from the summary alone. Verified end to end on a deliberately elided
candidate: `rustc`'s own text is kept and the note is the last line, which keeps the message-last rule
the arm's classifier depends on.

### The sentence about tools is what the envelope obeyed

Fourth prompt arm on `csv_field_count`, six runs, cap 8000: `docs/no-tools-prompt.txt` (sha256
`f1d11b7e…`) says there are no tools, nothing is executed, do not emit `tool_call` / `function` /
`parameter` tags, and the whole answer is one fenced block. It carries no clause about comments.

| arm | tally | median chars | envelopes | fences | comment share |
| --- | --- | --- | --- | --- | --- |
| built-in | 6 caps | 29,339 | 0/6 | 6/6 | 27–99% |
| stop contract | 6 caps | 28,381 | 0/6 | 6/6 | 40–99% |
| no comments | 6 caps | 28,393 | 6/6 | 0/6 | 25–98% |
| no tools | 5 caps, 1 build failure | 28,256 | 0/6 | 5/6 | 4–90% |

The envelope follows the sentence that names it: six of six without the sentence, zero of six with it.
Comment share also fell, so the arm moved two things at once and only the envelope is cleanly
attributable. The rate did not move: 5 caps against 6 is Fisher p = 1.000, and the one run that produced
a candidate never compiled.

That run is the new information. Its first attempt emitted a match arm whose body was literally
`{ ... }`; `rustc` answered `unexpected token: ...` and `E0586 inclusive range with no end`, and the
repair attempt reproduced the same `{ ... }` while adding a second `csv_step` (`E0428`). A model that
elides the part it has not worked out is failing differently from a model that deliberates in comments,
and the two should be counted apart the moment they appear rather than pooled as "did not build".

Thirty runs of this fixture have now produced zero passes across five prompts. That is a statement about
this model, not about the fixture: the hand-written reference passes both splits, and only a second
model can separate a hard task from an incapable one.

### A clause about comments produced a tool call instead

Third prompt arm on `csv_field_count`, six runs, cap 8000: `docs/no-comment-prompt.txt` (sha256
`37a2aa3f…`) forbids comments inside the block and asks again for exactly one fenced block.

| arm | caps | median characters | comments, share of non-empty lines | tool-call envelope |
| --- | --- | --- | --- | --- |
| built-in | 6/6 | 29,339 | 27–99% | 0 of 6 |
| stop contract | 6/6 | 28,381 | 40–99% | 0 of 6 |
| no comments | 6/6 | 28,393 | 97, 98, 98, 98, 25, 32% | **6 of 6** |

Comments did not fall. The envelope changed: all six replies open `<tool_call>` `<function=write>`
`<parameter=content>` and stream the file as parameter text, so no fence is opened and nothing can be
extracted. The model read this prompt as an instruction to write a file, and a server with no tools
delivers the call as plain text with no closing tag.

The harness used to record these runs as `finish_reason=length, 27575 characters of text`, which is
accurate and misleading: the run did not write prose, it wrote a call nobody executes. The cap line now
says `the text is a tool-call envelope` and the arm summary carries `"tool_call": true`, so the next
arm can tell a tool-call loop from a verbose answer without re-reading a log.

Three arms have now been explained after the fact as "the model rambles", and this one shows how that
reading goes wrong: the classification was inherited from the first fixture, where the caps really were
empty tool calls with no text. A summary field that names the shape of the failure is worth more than a
paragraph about it.

### A stronger stop instruction moved the reply by three percent

Two six-run arms on `csv_field_count`, identical except the system instruction: the built-in one, and
`docs/stop-contract-prompt.txt`, which says the reply begins with the opening fence, ends with the
closing fence, contains no analysis, plan, examples, walkthrough, self-check or second block, and that
generation stops after the fence.

| arm | median characters of text | caps | passes |
| --- | --- | --- | --- |
| built-in prompt | 29,339 | 6/6 | 0/6 |
| stop contract `47e55123…` | 28,381 | 6/6 | 0/6 |

Three percent of a 29,000-character reply is about forty words. Both arms cap on every run, and the
stop arm's first run still ends inside an analysis that restates the fixture's contract clause by
clause, which is the data the harness handed it in the same request.

The prompt is nonetheless a variable now, not a literal: `--system-prompt-file` replaces the
instruction, `build_messages()` is separable and tested, and an arm can record the digest of the exact
words it sent. A prompt claim is measurable before it is believable.

### When a cap is a wall, doubling it doubles the text

`csv_field_count`, six runs at cap 8000: six caps, zero candidates, 28,150 to 30,494 characters of
text each. Three runs at cap 16000: two caps at 57,462 and 57,402 characters, one build failure, zero
passes.

The scaling is the point. A run that writes 29,339 characters at 8000 tokens and 57,462 at 16000 is
not being cut off mid-answer; it is narrating without end, and the cap only decides where the log
stops. Doubling a cap is therefore a cheap and decisive test, and it belongs before any claim that a
larger budget would help:

| cap | characters of text | passes |
| --- | --- | --- |
| 8000 | 28,150-30,494 across six runs | 0/6 |
| 16000 | 57,402-57,462 across two runs | 0/3 |

The kept partial text is what makes this readable, and what it shows is not what was first assumed.
Eleven of the twelve capped replies were probed by cutting the fenced body at every top-level `}`
(up to twenty-five cut points each) and compiling from the longest cut down: **zero compile**. The
function body is never closed, so there is no finished answer underneath the narration and nothing to
salvage. The budget goes into comments inside `csv_step`: across the twelve replies, 64% of non-empty
lines are `//` comments, and two replies are 99% comments, deliberating about the transition table
("So for state == QUOTED and byte != '\"' ...") until the cap lands.

### The first number from a second program, and it is zero

`bitmap_flags`, 6 runs, same model and notes and cap as the `checked_divide` arms: **0/6 dev, 0/6 both
splits, 0/3 contract**, with 3 build failures and 3 caps. Nothing from one program carries to the
other, and the failure mode changes with the program: every `checked_divide` cap was a tool call with
no text, while every `bitmap_flags` cap spent all 8000 tokens on 29,000 to 31,000 characters of text.

That is what `limit_detail` was for. The same label described two different failures, and without the
field both would have been written down as "verbose" and answered with a larger cap.

The partial text itself was still being thrown away, because the runner keeps only the terminal
message. `report_failure` now prints whatever the failure carries above the message, and the message
stays last because the classifier reads the last line.

### A second fixture has to be built before a second number means anything

Case manifests existed only for `checked_divide`, so every rate above is one program. A fixture needs
three things, and the missing two are now scripted:

- **inputs**, declared per split in `cases.json` under the example directory, because a generated
  stream needs a grammar per program and a wrong grammar builds a wrong fixture;
- **expected output**, produced by running the C reference with the validator's own flags
  (`scripts/build_cases.py --source examples/C_source_files/bitmap_flags/bitmap_flags.c --cases
  examples/C_source_files/bitmap_flags/cases.json --out tests/fixtures/bitmap_flags`), never
  transcribed by hand, so a case cannot ask for something the reference does not do;
- **a reference translation that passes both splits**, written by hand and proved with
  `scripts/check_fixture.py`, because a fixture nobody has passed cannot support a claim about a
  model.

The builder refuses a held-out input that repeats a development one, refuses fewer than three inputs
per split, refuses a repeat inside a split, and writes non-text bytes as `stdout_hex` so binary output
survives. `bitmap_flags` is the first example through it: 10 cases, dev and holdout both passed by a
hand-written reference, and a contract that names `update_flags`.

### Here, a repair round is what makes a candidate compile at all

Twelve runs with `--attempts 1` against twelve with `--attempts 3`, everything else identical:

| arm | dev pass | both splits | contract |
| --- | --- | --- | --- |
| `--attempts 3` | 3/12 (0.05-0.57) | 2/12 (0.02-0.48) | 4/11 (0.11-0.69) |
| `--attempts 1` | **0/12 (0.00-0.26)** | **0/12 (0.00-0.26)** | **0/11 (0.00-0.28)** |

Zero of twelve single-shot completions compiled and passed; the control spent its budget on 11 build
failures and one cap. Fisher exact on dev, 3/12 against 0/12, is p = 0.217: the direction is clear and
the size is not, which is the same honesty the earlier tables carry.

`E0428` (`the name 'checked_div_rem' is defined multiple times`) also appears with one attempt, so
duplicate definitions come from a single completion and are not a repair artifact.

### Across the whole archive, the repair loop rescues about a fifth of the runs that need it

The `attempts` comparison above is one condition. Every arm row records `repairs`, so the same question can
be asked of all 39 arms in the archive at once, and had never been asked:

```sh
python3 -B scripts/repair_effect.py /Users/vansh/Development/_hermes-artifacts/2026-*
```

| scope | arms | runs | needed a repair | rescued | rate |
| --- | --- | --- | --- | --- | --- |
| pooled | 42 | 229 | 113 | 24 | 0.212 |
| LFM3-1.7B-calibrated-oQ8e | 28 | 185 | 95 | 17 | 0.179 |
| Inkling-2-Mini-4bit | 9 | 25 | 3 | 3 | 1.000 |
| arms with no recorded model | 5 | 19 | 15 | 4 | 0.267 |

A rescued run is one that failed at least one attempt and still ended `passed`; the denominator is runs that
needed a repair, not runs overall, so a zero-repair arm has no rate rather than a rate of zero. Twenty-three of
the twenty-four rescues happened in arms run with `--attempts 3`, and fifteen of them needed **two** repairs,
which means `--attempts 2` would have recorded those as failures. The default is three for a measured
reason.

The pooled line mixes models, fixtures and harness revisions, so it describes the archive and not any one
condition. Inkling's 1.000 is three runs out of three and says almost nothing; LFM3's 11 of 65 is the arm
with enough runs to mean something, and 17 of 95 reads as one rescue in six. Eight of those twenty-four rescues
are weaker than the rest: those runs had been shown the reference's expected bytes by a repair request,
which is corrected below. A ninth run whose log carries a `C:` line is in the post-fix arm, where the log
keeps the record and the request did not.

### A repair usually repeats the error rather than moving it

The rescue rate says a repair sometimes works. It does not say what the second attempt did with the first
attempt's diagnostics, so each run log's attempt blocks are read and the dominant rustc error code of the
first failed attempt is compared with the last one: `repeated` when the code is unchanged, `moved` when the
failure changed shape instead of going away, `behaviour` when the last attempt compiled and disagreed with the
reference, `capped` when the run ended on the token limit, and `other` when the failure carried nothing the
log can classify.

<!-- generated:trajectory -->
scope                      runs  needing a repair  rescued  repeated  moved  behaviour  capped  other  rate
------------------------------------------------------------------------------------------------------------
pooled                     308   279               34       69        41     17         108     10     0.122
Inkling-2-Mini-4bit        25    14                3        0         0      0          11      0      0.214
LFM3-1.7B-calibrated-oQ8e  283   265               31       69        41     17         97      10     0.117

repeated (69) is the largest class, 1.7x moved (41), 2.0x rescued (34).
<!-- /generated -->

The pool here is the December arms (`2026-12-0*`), the same roots this guide's other generated tables use;
the archive-wide repair table above spans every 2026 root and so pools more arms and more runs. The line
under the table is computed from it rather than written by hand. Read it as a description of this
archive, not as a property of the model: the dominant trajectory of a repair is "same error again", which is
the opposite of what a repair loop is for. The hint arm above is the one exception measured so far, and it is
a single arm inside this pool rather than a property of the loop. A capped run counts as needing a repair even when the cap hit before any error was logged, because it did fail
and the cap is the failure. That was not always true here: an earlier version of this table dropped capped runs
whose first attempt had no failed block, which excluded the hardest runs from the denominator and made every
rescue rate look better than it is. Rates quoted before this correction are not comparable with the table below.

Two classes keep their own names because they mean different things:
`behaviour` is a repair that got the compiler satisfied and the output wrong, which is the class a compile
error hint cannot reach, and `other` is a log with no code and no mismatch marker, which is a gap in what the
harness records rather than a property of the model. Every class is counted rather than dropped, which is why
they sum to the runs needing a repair. A repair instruction that is silent about *what the previous attempt
got wrong* is the obvious suspect, and the section below tests it.

### A repair that names the error stops repeating it

The trajectory finding has an obvious intervention: tell the model which code it just hit. `--repair-hint`
adds one line to the repair request naming the dominant rustc code and how many attempts in the run have
shown it. It names codes only, so a mismatch report, which has none, gets no hint and the withheld bytes stay
withheld.

Two twelve-run arms on `checked_divide`, identical apart from the flag:

- **passes** 6/12 against 2/12, Fisher one-sided 0.096
- **contract `api-ok`** 6/11 against 2/10, 0.119

<!-- generated:hint -->
scope                      runs  needing a repair  rescued  repeated  moved  behaviour  capped  other  rate
------------------------------------------------------------------------------------------------------------
2026-12-02-repair-postfix  12    11                1        3         4      0          2       1      0.091
2026-12-02-repair-hint     12    10                4        1         4      0          1       0      0.400
<!-- /generated -->

The pass counts are read from the two `runs-12/run-summary.json` files, whose rows are frozen; the class
counts above are generated from the same logs, so the mechanism result cannot drift away from the arm it
describes. That mechanism result is the `rescued` column: with the flag, repeats fall and rescues rise, over two
arms of the same size at the same settings. The rate movement points the same way and is not significant at
twelve runs, so it is stated with its p value rather than as an improvement. Passes that needed no repair at all are part of the
arm's floor, not its effect.

The result is one fixture's, and not by choice. LFM3 does not fit the other three: `csv_field_count` is
`token_limit` on every 8000-token run tried (5/5 in the arm that was stopped after five, 6/6 and 6/6 in
earlier arms, 2/3 at 16000, 2/5 at 32000), and
`bitmap_flags` at 16000 is 4/6 `token_limit` with two compiling failures and no pass, so four of its six runs
never produced a repair to observe. `run_length_encode` passes nowhere at 8000 with either model. Until a
smaller fixture exists, the hint's evidence is `checked_divide` only, which is a capacity limit rather than a
measurement choice.


### The second fixture did not replicate it, and the fixture is why

`length_prefixed` gave the flag a second program that LFM3 can fit, and 24 runs per arm at the same settings:

- **control** 6 passed, 5 capped, 9 build failures, 4 grading failures
- **`--repair-hint`** 3 passed, 8 capped, 8 build failures, 5 grading failures

Passes 6/24 against 3/24, Fisher 0.461; capped 5 against 8, 0.517. Neither arm differs from the other beyond
noise, and the direction of the pass count is the opposite of the first fixture. Thirteen of the forty-eight
runs stopped on the cap, so this arm is bound by capacity before it can say anything about the flag, and the
honest reading is that `length_prefixed` does not test the hint. The hint's evidence remains the twelve
`checked_divide` runs, and the mechanism result there stands on its own logs.

### The recovery gate works, and has never had a reply it could rescue

A reply with several fenced blocks cannot compile as a whole, so `recover_from_blocks` builds each block
and adopts one only when it is the unique one that passes. It is on the critical path and had no test of its
own: the only test beside it pinned the log detector at `tests/test_translator.py:995`, not the gate that
decides by building.

`tests/test_recovery.py` now exercises it against rustc in six cases, and it passes all six: one broken block
beside one passing block yields the passing block; two passing blocks yield nothing, because choosing between
them would invent which is the file; a single block is left to the extractor and stages no files; a reply with
no blocks yields nothing; a block that compiles but prints the wrong bytes is refused, which is the difference
between compiling and passing; and the gate stages exactly `staged-0.rs` and `staged-1.rs` into the workspace
and writes nothing else.

What the archive says about it is the other half. `used_recovery` is false in all 193 rows, and the message it
keys on appears zero times in 211 archived run logs, two independent readings of the same fact. Ten of those
logs contain two or more fenced blocks, so the gate was eligible, and it adopted a candidate in none of them:
every one of those replies was cut off at the token cap, and a truncated reply cannot pass a build, which
means the gate's only eligibility so far has been in the one situation where it cannot help.
### The repair request used to carry the answer

`compare` reports a mismatch with both streams side by side, `C:    exit=0, stdout=b'...'` and
`Rust: exit=0, stdout=b'...'`, which is exactly what a reader needs and exactly what the model must not
receive. `translate` pasted that text into the repair request, so a run that failed on an output mismatch was
told the expected output before being asked to try again. A pass earned that way is a weaker measurement than
it appears: the model no longer had to infer what the reference prints. It also meant that any held-out split
handed to `--cases` would have had its expectations written into a prompt, which the project's own rule
forbids.

The size of it, measured from the run logs: 186 repair requests in the archive, 170 caused by a compile
failure and 16 by an output mismatch, so 16 requests carried the reference's bytes across 16 distinct runs.
Eight of those 16 runs passed and every one of them counted as a repair rescue, which is 8 of the archive's
18. The rescue rate in the section above was computed before this was found and its rescued passes are not
uniformly clean evidence.

`repair_safe` now strips any `C:` or `Rust:` line from a mismatch before it enters a request and replaces it
with a sentence saying the reference output differs and its bytes are withheld. Compiler diagnostics pass
through untouched, because a type error is information the model is meant to act on while an expected
stdout is the answer. `tests/test_repair_feedback.py` pins both halves: a mismatch repair carries the case
label and the input, carries neither output, and a `E0308` diagnostic still arrives intact. Every number in
the table above predates that change, and arms run after it are not comparable to arms run before it.


### The verification command is discoverable, not remembered

The repo had no `Makefile` and no `pyproject.toml`, so any tool asking "what is this project's verify
command" found nothing and asked for a one-off script instead. Three phony targets now name the entry points:
`test` runs the suite, `check` runs `scripts/check_and_verify.sh`, and `claims` runs the context-document
checker. The harness reads them as the project's verify commands, and the canonical gate keeps refusing a
dirty tree.

That also explained a stale verification notice that had been blamed on a frozen ledger. The ledger only
records *canonical* commands, and this repo had none, so `scripts/check_and_verify.sh` and a bare
`unittest discover` were classified as nothing at all while a piped one-liner could at least land as
`ad_hoc`. The newest event for this repo sat at `2026-12-01T02:09Z` through roughly thirty commits of
green runs. The first `make check` after the Makefile landed wrote event 121, `kind=check`, `scope=full`,
`status=passed`, and the state row moved with it. The writer was never dead; there was simply nothing it
recognised.

### What withholding the answer changed, measured

A 12-run arm at the same settings as the ablation above, run after `repair_safe` landed, so that every repair
that fires is a compile diagnostic and a mismatch is reported by label only:

| arm | revision | dev | both splits | contract `api-ok` |
| --- | --- | --- | --- | --- |
| with context, repairs carried the answer | `4aba2b2` | 4/12 | 3/12 | 5/11 |
| with context, repairs withheld it | `410fb97` | 2/12 | 1/12 | 2/10 |

No comparison separates: 4 v 2 is 0.32, and the contract 5/11 v 2/10 is 0.22. That is the expected shape of
a result at twelve runs, and it is worth stating plainly rather than reading the drop as harm: withholding the
expected bytes removes a confound, it does not improve the model. What changes is the meaning of a repaired
pass, and there were eight of those in the archive.

The run logs still show the full `C:` and `Rust:` lines for a mismatch, because the record is written before
the message is built and a reader needs it. The model does not: `repair_safe` is applied where the message is
constructed, and `tests/test_repair_feedback.py` pins that difference with a sentinel that must not appear in
the request while the log keeps it.

### Every Rust claim in the context document is compiled or run

The context document is 76 lines of prompt text, and a wrong line in it is worse than a missing one because
the model will follow it. `scripts/check_context_claims.py` therefore pairs each claim with a verbatim
anchor from the document and a snippet that settles it with the local `rustc`. The anchor is required, so a
claim cannot outlive the sentence it defends.

| claim | how it is settled |
| --- | --- |
| `checked_div`/`checked_rem` exist and return `Option<i32>` | prints `Some(3) Some(1)` |
| `7.checked_div(2)` is `Some(3)` and division by zero is `None` | prints `None` |
| `i32::MIN.checked_div(-1)` does not panic | prints `None`, not an overflow |
| `?` inside a `fn main()` returning `()` is `E0277` | the compiler prints `E0277` |
| `fn main() -> Result<(), Box<dyn std::error::Error>>` accepts `?` | prints `7` |
| integer operators panic on overflow in debug mode | exits non-zero with `attempt to add with overflow` |
| `wrapping_add` does not panic | prints `-2147483648` |
| `char as u8` truncates to the low eight bits | prints `233 2` for `'é'` |
| a `char` in a `u8` slot is `E0308` | the compiler prints `E0308` |
| `Read::bytes` yields `io::Result<u8>` | sums stdin `ab` to `195` |
| `b'\n'` is a `u8` literal needing no conversion | prints `10` |

All eleven hold against `rustc 1.100.0` on this machine, and the checker now runs inside
`scripts/check_and_verify.sh`, so a claim that stops being true turns the canonical verification red rather
than being noticed later.

One nuance the document does not yet state, found while writing the sixth claim: a *constant* expression that
overflows, `let y = i32::MAX + 1;`, is rejected at compile time with `error: this arithmetic operation will
overflow`, so the runtime panic appears only for values the compiler cannot see. The claim as written is true
and the test has to feed the value through stdin to exercise it, which is itself the evidence that the
sentence is incomplete. Correcting the document is a separate change, because its digest is pinned by
`check_pins.py` and quoted by every arm that sends it.

### A byte-versus-char paragraph moved the failures and not the passes

`length_prefixed` failed in a way the document invited: the first control run wrote `payload[collected % 8] = c`
into a `Vec<u8>` and took `expected u8, found char`, and a repair of that run compiled while rejecting valid
frames as `invalid length byte`. The document said to use byte-oriented `Read` and `Write` and never said that a
C `char` holds one byte while a Rust `char` is a Unicode scalar value, which is the distinction the program
needs. Six lines now say it, at digest `5a9436de`, and both arms below are 24 runs on the same fixture at cap
8000, attempts 3, temperature 0.1, reasoning effort low:

<!-- generated:context -->
| arm | runs | passed | build failed | case mismatch | capped | E0308 first |
| --- | --- | --- | --- | --- | --- | --- |
| b244dc8f (no byte paragraph) | 24 | 6 | 9 | 4 | 5 | 7 |
| 5a9436de (byte paragraph) | 24 | 5 | 8 | 0 | 11 | 2 |
<!-- /generated -->

Read the columns as a shift rather than a win: the first-error `E0308` count falls by five, the runs that
compiled and then disagreed with a case fall from four to none, and the capped count rises by six. Passes are
5 against 6, Fisher 1.000, and no single column reaches 0.05 (`E0308` 0.137, mismatches 0.109, capped 0.125).
The honest statement is that the paragraph changed which failure these runs hit, in the direction it was written
to change, and that the arm spent the freed budget on the cap instead of on passes. At 24 runs and eleven caps
this fixture cannot separate the arms, and the next version of this test needs either a bigger cap or a fixture
whose failures are not dominated by `token_limit`.

### The context document buys API facts, not correctness

Every arm in the archive sends `docs/c11-rust2021-context.txt`, 8,220 bytes of reviewed C11 and Rust 2021
notes, and no arm had ever run without it, so the guide could not say what it was worth. Two arms now differ
in exactly one flag, `--context-file`, at harness revision `4aba2b2`, LFM3 on `checked_divide`, cap 8000,
`--attempts 3`, temperature 0.1, reasoning effort low, 12 runs each:

| arm | dev passed | both splits | contract `api-ok` | contract labels |
| --- | --- | --- | --- | --- |
| with context | 4/12 | 3/12 | 5/11 | `signature` ×6, `api-ok` ×5 |
| without context | 2/12 | 2/12 | 0/10 | `signature` ×9, `no-checked-op` ×1 |

Passing cases and the both-splits count do not separate the arms: 4 against 2 of twelve is a table you would
see two times in three by chance (0.64), and 3 against 2 of twelve is no separation at all. The contract check
does separate them: none of the ten candidates built without the document both exposed the signature and used
the required operation, against five of eleven with it, and a table that lopsided or worse occurs 0.035 of the
time under the null.

The attribution is narrow and the document says so itself. Lines 39 to 41 state that `i32::checked_div` and
`i32::checked_rem` exist, are stable, and should be used rather than emulated with a guard around `/`. Both
arms carry the same contract, which asks for that operation, and nine of ten no-context candidates still
wrote the signature correctly while reaching for something else inside it. So the measured contribution of
these notes is not that they teach Rust, and not that they raise the pass rate at this sample size; it is that
they supply one API fact a 1.7B model does not hold reliably, and that fact is what the contract check reads.
A document whose remaining claims are never ablated should be described that way, and this section is the
first measurement of it rather than the last word.

### Two notes, twelve runs each, and no measurable difference

The three-run numbers in the section above are a first success, not a rate. Raising the same arm to
twelve runs put it at 1 of 12 passing both splits, and a second arm with one further measured note
(that `is_some()` discards the `Option`'s value, so the value cannot be `unwrap`ped out of the
`bool`) reached 2 of 12:

| axis | first arm (12 runs) | second arm (12 runs) | Fisher exact, two-sided |
| --- | --- | --- | --- |
| dev pass | 2/12 (0.02-0.48) | 3/12 (0.05-0.57) | p = 1.000 |
| both splits | 1/12 (0.00-0.38) | 2/12 (0.02-0.48) | p = 1.000 |
| contract | 2/10 (0.03-0.56) | 4/11 (0.11-0.69) | p = 0.635 |

Both arms move in the same direction and neither move is distinguishable from noise. `E0599` on a
`bool` remains the most common first error after the note that names it, which is evidence about the
model's capacity rather than about the note. Twelve runs is enough to stop calling a single pass a
result, and not enough to rank two prompts.

### Refusal is data, not a panic

The contract-satisfying candidates from the previous arm satisfied the contract and failed every
graded case, because they read input with `parse().expect(...)`. Checked with rustc 1.100.0 on the
input `nope`: that shape exits **101 with empty stdout**, while matching on the parse result and
printing the contract's own message exits **0 with `invalid` on stdout**. `Result::expect` is the
cause and the pinned rustdoc says so: "Panics if the value is an Err, with a panic message including
the passed message, and the content of the Err."

Stating that in the notes moved the arm from 0 of 3 candidates passing dev (0 of 3 both splits) to
**1 of 2 candidates passing both splits and the contract**, on the same fixture, model, cap and
system prompt:

| arm | candidates | dev pass | both splits | contract |
| --- | --- | --- | --- | --- |
| `runs-text-only` | 3 | 0 | 0 | 2 |
| `runs` (refusal block) | 2 | 1 | 1 | 1 |

Three runs per arm: a first success, not a rate. The intervals on one pass out of three and zero out
of three overlap, so the claim the table supports is that this notes set can produce a candidate that
satisfies both axes, which no earlier arm did, and nothing stronger.

### An arm summary reports the contract too, or says nobody looked

Behaviour and the contract are separate axes, and an arm summary that shows only the first invites
the reading this run disproved: 4 of 6 runs passed dev and 3 of 4 distinct programs passed both
splits, while **0 of 5 candidates** exposed the function the contract names. `grade_arm.py` takes
`--contract CONTRACT.md` and prints a third column (`api-ok`, `signature`, `no-checked-op`) and a
third rate whose denominators are the candidates that were actually checked, so a run that saved
nothing cannot dilute it. Without the flag the report says `contract  not checked`, because a blank
column reads as a clean one.

| arm | dev per distinct | both splits per distinct | contract per distinct |
| --- | --- | --- | --- |
| notes-example `runs-extra` | 3/4 (0.19-0.99) | 3/4 (0.19-0.99) | **0/4 (0.00-0.60)** |
| contract-in-prompt `runs-text-only` | 0/3 (0.00-0.71) | 0/3 (0.00-0.71) | **2/3 (0.09-0.99)** |

### A timed-out proof has to take its solver with it

`kani` is the parent and `cbmc` the grandchild, so killing the prover on timeout kills the wrong
process: one `cbmc` solver was still running four minutes after a 20 s box had closed, and a proof
run that is abandoned keeps a core busy for as long as nobody notices. `prove_candidate.py` now
starts the prover in its own session and kills the whole group on timeout, and
`test_a_timed_out_prover_takes_its_solver_with_it` fails on the old code (`the solver outlived the
proof's timeout`) and passes on this one.

The same box is why the `i32` division proof is reported as `timed-out` at 1800 s rather than
"still running": the second reading is not a verdict, and only the first one can be counted.

### The contract has to be in the prompt, not only in the proof

Eight candidates matched the reference byte for byte on every case and none defined the function the
contract requires, which is a strange thing for a model to get wrong until you look at the prompt: it
contained the C source, the notes, and a deterministic structure summary, and the contract was never
sent. The proof file called a function the model had no reason to write, and `--verify-rust` graded
the C behavior that was all it was asked for.

`--contract <file>` appends the fixture's contract to the prompt as data, after the notes, and
`repeat_arm.py` records its digest in the arm row as `contract_sha256` (or `none` when absent, and
refuses the arm when the path does not resolve, so a row cannot claim a contract it never sent). The
contract is the specification, so it is safe to show: it names `checked_div_rem`, the `i32` types, the
`undefined`/`invalid` words, and none of the split's stdin values.

Whether it fixes the API gap is a question for runs, not for the guide: see the arm recorded in
`_hermes-artifacts/2026-12-01-contract-in-prompt/`.

### Five of eight candidates passed both splits and satisfied no contract

The worked-example arm was extended to nine runs on the same digest. Eight candidates were saved and
five pass both splits on behavior, which looks like a large improvement over 0 of 12 with prose-only
notes. It is not a translation result. None of the eight defines `checked_div_rem`, the function the
contract's first sentence requires and its proof calls, so all eight would fail the proof at the type
check. Behavior grading cannot see this, and the number that matters is 0 of 8 against the contract,
not 5 of 8 against the cases.

```sh
python3 -B scripts/check_contract.py examples/C_source_files/checked_divide/contract.md \
    --candidate tests/fixtures/checked_divide/reference.rs
```

`check_contract.py` is the cheap gate that comes before the prover. It reads the `pub fn` lines out
of the contract's rust fence, compiles the candidate with a forced call through those exact types
(milliseconds, and a missing symbol is a compile error), and separately scans for the checked
operation the contract names, exiting 2 for a signature that compiles without it. The reference exits
0; the eight candidates exit 1. Two failure classes stay separate on purpose: a missing API and a
missing required operation are different corrections, and merging them into "did not pass" would
hide which one the model got wrong.

### A contract's operations decide whether its proof costs seconds or hours

Kani is fast enough to gate a corpus and slow enough to gate nothing, and which one it is depends on
the operation, not on the program's length. Measured here on the machine the arms run on, one
property each, `kani proof.rs` with default settings:

| property | wider operand | result |
| --- | --- | --- |
| `checked_div` + `checked_rem` agreement | `i8` | SUCCESSFUL in 1.0 s |
| wrapping add and multiply agreement | `i32` | SUCCESSFUL in 4.2 s |
| `checked_div` + `checked_rem` agreement | `i16` | exceeded 280 s |
| `checked_div` + `checked_rem` agreement | `i32` | no verdict within 1800 s, killed at the box |

So it is division, not operand width: a 32-bit add/multiply contract is proved in seconds while a
16-bit division contract is not proved in five minutes. `checked_divide`'s contract is in the last
row, and the number is final: 1800 s with no verdict, killed at the box, and a deliberately wrong
implementation of the same contract also reached 1500 s without being falsified. Its proof cannot sit
inline in an arm, and a candidate marked "not proved" because the prover was still running has told
you nothing, which is why `prove_candidate.py` reports `timed-out` as its own outcome (verified
against the real prover at a 20 s box: `reference.rs: timed-out`) rather than raising. Time-box the proof, report the box as the
outcome, and keep proof runs serialized: two concurrent `cbmc` processes each ran at about half a
core, which stretches every wall-clock number.

### Before an arm's number means anything, the fixture has to be passable

A zero pass rate reads the same whether the model cannot translate or the fixture asks for something
no correct translation produces. That second case was unruled-out for the arms below until a
hand-written `checked_divide` reference was graded against the same splits, where it passes 4/4 dev
and 4/4 held-out cases. So the arms' held-out zero is the model's result, not a broken expectation.

```sh
python3 -B scripts/check_fixture.py tests/fixtures/checked_divide \
    --source examples/C_source_files/checked_divide/checked_divide.c
```

The script refuses three ways, because each of them silently turns an arm summary into noise: a
fixture with no `reference.rs` exits 2, a reference that fails either split exits 1 and says the
zero rate means nothing about the model, and a stdin case that appears in both splits exits 1 before
compiling anything, since a shared case hands the held-out answer to the development split. The
reference compiles through `translator.py --verify-rust`, the same path `grade_arm.py` grades with,
so passing here is the same claim as passing there.

### The no-notes arm, run once against the pinned-notes arm

FABRICA's fourth item asks for an equal-budget no-notes arm before any claim about context quality.
Both arms ran on `checked_divide` with the same model, endpoint, 3 attempts, temperature 0.1, low
reasoning effort and a 5,000-token cap, 6 runs each; only the `--context-file` and its pinned digest
differed. Graded by `scripts/grade_arm.py` on dev and held-out cases:

| arm | dev, per run | dev, per distinct program | held-out |
| --- | --- | --- | --- |
| notes, digest `6a1c1ca9` | 3/6 (0.12-0.88) | 1/2 (0.01-0.99) | 0 of 6 runs, 0 of 2 programs |
| no notes | 1/6 (0.00-0.64) | 1/5 (0.01-0.72) | 0 of 6 runs, 0 of 5 programs |

Read three ways, because the headline supports none of them on its own:

- The three passing notes-on runs are **one program**: identical bytes three times at temperature
  0.1. Per-run 3/6 is one solution resampled.
- **The split verdict hides how close the arms were.** Each arm's best candidate passes 4/4 dev and
  3/4 held-out cases; the single failure is the same case in both, stdin `1 2 3`, where the reference
  prints `0 1` (a `scanf` scan stops after two conversions) and both candidates print `invalid`. So
  a dev pass is not a correct translation, and the held-out zero is one semantic gap, not four.
- **The notes already contained that rule and both arms diverged anyway.** Lines 28-32 of the pinned
  notes say trailing input is left unread and that requiring an exact field count diverges. A prose
  rule that is present in the context and still not acted on is the difference between documentation
  and behavior, and it is why the next measurement adds a worked example rather than more prose.
- **The notes changed the failure mode.** Without notes, 4 of 6 runs failed to compile (`E0433`
  unresolved crate, then `E0308`); with notes, all 6 compiled and half stopped at the cap.

Six runs per arm with one program behind each pass leaves intervals compatible with almost
anything. This is a direction, not a rate, and a second pass needs a cap the model can finish under
or a repair loop before the numbers mean more.
That single shared failure pointed at the notes rather than at the model's reach, and the fix that
worked was an example, not more prose. Adding one worked example on bytes that appear in neither
split (`12 5 99` uses 12 and 5, ignores 99) produced, in 3 runs on the new digest, one candidate that
passes 4/4 dev and 4/4 held-out: the only held-out pass in this effort, against 0 of 12 runs with the
prose-only notes. Run directly, that candidate answers `1 2 3` with `0 1` and `12 5 99` with `2 2`,
so it generalizes rather than echoing the example. Three runs is not a rate, and one caveat stands:
the candidate divides and takes the remainder with `/` and `%` after its own guard instead of the
`checked_div`/`checked_rem` the contract names, which `--verify-rust` does not check.

### What this harness implements from that method

`translator.py` computes a deterministic `structure_summary` of the visible C source before requesting a translation: `#include` names, single-line function definitions, identifiers called but not defined in the source, whether `argc` or `argv` are read, and whether file-scope state is declared. It scans the source text only. It never reads the case manifests, so no evaluation input can reach a prompt through this path; a test fails if any fixture stdin appears in a captured request payload. The summary labels itself `best-effort prompt guidance, not compiler IR`, mirroring FABRICA's statement that its own extractor's records are prompt guidance rather than compiler IR because parsing is best-effort. Multi-line definitions, macro expansion and multi-line file-scope initializers are not recovered. Pass `--no-structure-summary` to run the no-summary arm of a context study; the `--print-config` record carries the `structure_summary` flag so each arm shows which it used.

| FABRICA mechanic | Verified in the paper | This harness |
| --- | --- | --- |
| Every candidate staged in a fresh clone and built and run by the bundle's own unmodified scripts, so the agent cannot alter how it is tested | Yes | Already satisfied: the model's output is confined to `candidate.rs`, built and run by harness-owned fixed flag lists; flags are defined once in `translator.py` and recorded by `--print-config` |
| Evaluation inputs hidden from every prompt and repair | Yes | Already enforced by fixture separation; now covered by a test that fails if any fixture stdin reaches a request payload |
| Deterministic pre-generation extractor over visible files only | Yes, with the stated best-effort bound | Implemented as `structure_summary`, source text only, labeled prompt guidance rather than IR |
| Validity gate before any score; a winning edit must pass the held-out gate before acceptance | Yes | `grade_candidate` runs no case rows and counts no cases when the build fails, so a fast invalid candidate cannot become a result |
| Fixed frozen core keeps paired comparisons identical | Yes (28 of 49 tasks) | Pinned digests of source, manifest, notes and candidate in `inputs` and `--print-config` |
| Attempt budgets, multi-reviewer routing, device-cycle timing | Yes | Deliberately not borrowed: translation arms stay single-shot with the documented repair loop, and this harness grades stdout, stderr and exit code, not speed |

What is not borrowed: FABRICA optimizes accepted translations, routes failures by reviewer class, and scores device cycles. This harness grades behavior and nothing else, so an optimization or speed claim from FABRICA does not transfer, and its benchmark percentages are not evidence about C-to-Rust translation.

## Where a small text model fits

[Liquid's LFM3-1.7B model documentation](https://docs.liquid.ai/lfm/models/lfm3-1.7b) recommends it for structured outputs and domain specialization, not agentic coding. The first use to test is a structured review role: classify compiler vs behavior vs oracle failures and suggest the next development check. Do not give the model the grading decision. Benchmark the deterministic harness labels and the untuned model first. If the model still adds useful judgment but makes consistent classification errors, test an adapter on reviewed, non-sensitive examples and split by program family, not by adjacent rows of the same run. Keep all held-out program families out of training, retrieval and prompt development. Treat inference and adapter training separately. Liquid documents [MLX inference via `mlx-vlm`](https://docs.liquid.ai/deployment/on-device/mlx) and a [TRL/PEFT LoRA smoke test on CUDA](https://docs.liquid.ai/lfm/fine-tuning/trl) for `LiquidAI/LFM3-1.7B`. Neither establishes adapter training support for this Mac's installed quantization. Use held-out task accuracy and the quality of suggested checks, not perplexity, to decide whether an adapter would help.

Sequence fine-tuning **after** the arm is gradeable, not instead of fixing the arm. This sentence used to say that `--reasoning-effort low` moved LFM3's blocker. Measured afterwards, it does not: five of five runs on `csv_field_count` at cap 8000 with effort low were `token_limit` with `reasoning_tokens=0`, and the cap does not move it either, with zero passes at 8000, 16000 and 32000 and the failure merely changing shape at the largest. So the request settings are exhausted as an explanation, the arm is gradeable, and capability is the remaining untested lever. None of that authorises a download or a training run; an adapter still needs explicit approval, every tuning example must sit inside a program family held out of the final grading arm, and the arm must be judged on graded cases rather than on the shape of a reply.
