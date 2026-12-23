# Plasticity Audit: pkcore

**Date:** 2026-12-23 · **Commit:** `f2156896` · **Mode:** read
**Kind:** library (published on crates.io, no binary target; the examples are its runnable face)

> The verdict, blockers and scores describe commit `f2156896`, before the fixes.
> All 17 findings were then fixed in 0.25.2. One part of P-2 stays: `make ayce`
> still needs the private checkout. See [Fixes applied](#fixes-applied).

## Verdict

A newcomer can get there, but not by the README's Setup section. That section
teaches `cargo make`, whose config file was deleted in March 2026. The command
still runs, and quietly does less than the README says. The real front door is
the `Makefile`, which the Setup section never mentions. A bare `make` runs
the full gate, and its last step needs a private repo, so it cannot pass for an
outsider. The first example, `the_hand`, should work as written. The GTO and bot
examples fail as written.

**Newcomer walk:** 6 steps · 4 guesses · 7 broken promises (2 before the first real use, 5 after)

## Blockers, in the order a newcomer hits them

1. **Setup teaches the wrong tool.** README.md:29-52 says to install
   `cargo make`. `Makefile.toml` was deleted in `51d4b405` (2026-03-22). Without
   it, cargo-make falls back to its built-in tasks: format, build, test. The
   promised clean, clippy and doc steps do not run. `cargo make docs` builds the
   docs and does not open them. Nothing fails, so nobody notices. Fix: P-1.
2. **Nothing says what to install.** The README names no Rust version. The pin is
   `1.100.1` (rust-toolchain.toml, Cargo.toml `rust-version`). `make doctor`
   checks the tools, and the README does not mention it. Fix: P-5.
3. **A bare `make` cannot pass for an outsider.** `default` is `ayce`
   (Makefile:4), and `ayce` ends with `ontology` (Makefile:312), which needs a
   checkout of `folkengine/dkskills` (Makefile:214). That repo is private. The
   failure comes last, after `cargo clean`, a full build and every test. Fix: P-2.
4. **The GTO command fails.** README.md:316 says `cargo run -- -p …`. The package
   has no binary. It needs `--example gto`. Fix: P-4.
5. **All four bot and replay commands fail.** README.md:474, 481, 489 and 492
   leave out features that `Cargo.toml` requires. Fix: P-3.
6. **`HUPS_DB_PATH` does nothing for most store examples.** README.md:68-70 says to
   export it before running "the examples that use the store". Only `preflop`
   reads it. `audit`, `export_hups_bin` and `insert_distinct` have the path
   written in the source. Fix: P-6.

## Scores

| Dimension | Score | Anchor matched | Δ |
|---|---|---|---|
| Front door | 3/5 | "A Makefile exists and the README names some targets, but … `help` shows only part of the list" (9 `perf-*` targets missing) | |
| Agreement | 2/5 | "At least one command in the primary docs fails" (five do; two more do less than stated) | |
| Install path | 2/5 | "A step is missing or wrong. A newcomer gets stuck unless they read source or CI" | |
| Use path | 3/5 | "It is shown but needs adapting (… a missing import or flag)". `the_hand`, `ckc` and `calc` have what they need; `gto` and the bot examples do not | |
| Simplicity | 3/5 | "two ways to do one job that behave differently" (`cargo make` and `make`; `make watch` and `make test`) | |
| Flexibility | 3/5 | "Some knobs exist but are undocumented, or a common variation needs a source … edit" (P-6, P-14) | |

## Findings

| ID | Dimension | Problem | Evidence | Smallest fix | Fixable here | Status |
|---|---|---|---|---|---|---|
| P-1 | Agreement | Setup teaches `cargo make`, which now runs built-in tasks, not the listed ones | README.md:29-52; `Makefile.toml` deleted in `51d4b405`; `cargo make --print-steps` in an empty crate lists format, build, test only, and `docs` runs `cargo doc --no-deps` | Replace those lines with `make help`, `make test`, `make lint`, `make docs` | yes | Fixed |
| P-2 | Install path | Bare `make` and `make ayce` need a private repo | Makefile:4, 214, 312, 347; `gh repo view folkengine/dkskills`: PRIVATE | Say in the README and in `make help` that `ayce` needs the dkskills checkout, and send newcomers to `make lint` and `make test`. Letting `ontology` skip with a warning, as `actionlint` does (Makefile:270-275), changes the target: owner's call | docs only | Fixed (docs only) |
| P-3 | Agreement | Four bot and replay commands lack required features | README.md:474 (needs `hand-histories`, `persistence`), 481 (needs `persistence`), 489 and 492 (need `bot-profiles`) | Use `--features full` in all four, and in the sentence at README.md:468-469 | yes | Fixed |
| P-4 | Agreement | GTO command has no binary to run | README.md:258, 316; `cargo metadata`: no bin target | `cargo run --example gto -- …` | yes | Fixed |
| P-5 | Install path | No prerequisites and no Rust version | README.md:27-52; rust-toolchain.toml: `1.100.1` | Add a Prerequisites line and name `make doctor` | yes | Fixed |
| P-6 | Flexibility | `HUPS_DB_PATH` is ignored by three store examples; `preflop` also panics without `DISTINCT_KEY_PATH`, which the README never names | README.md:68-70; examples/audit.rs:13, export_hups_bin.rs:18, insert_distinct.rs:49; preflop.rs:118, 183 | Correct the README: name `preflop` and both variables | yes | Fixed |
| P-7 | Agreement | `.env_EXAMPLE` is for a loader that is gone, and names two files that do not exist | .env_EXAMPLE:1-2; README.md:76-77; no `generated/heads_up.db` or `generated/distinct_shu3.csv` | Add a comment that nothing loads `.env`, and use the default `generated/hups.db` | yes | Fixed |
| P-8 | Front door | `make help` leaves out all 9 `perf-*` targets | `make help`; README.md:504-507 names four of them | Add a "Performance" block of `echo` lines | yes | Fixed |
| P-9 | Use path | A library README with no short library example. `cargo add pkcore` appears only inside a paragraph, and `full` is not explained | README.md:81; the tested snippet is at src/lib.rs, "Showing Remaining Card Combinations" | Add a "Use it" section with the install line, that snippet, and one line on `full` | yes | Fixed |
| P-10 | Agreement | Run lines in eight example headers, and one printed hint, lack required features | examples/unum.rs:4, pluribus.rs:5, pluriboom.rs:6 and 14-16, pluripop.rs:5, generate_bcm.rs:7, hup_dump.rs:4-5, export_hups_bin.rs:9, replay_play.rs:11 and 14; yaml_audit.rs:192 | Add the features each needs | yes | Fixed |
| P-11 | Agreement | `ayce` is weaker than CI on docs: a broken doc link passes locally and fails on GitHub | .github/workflows/basic.yaml:108 sets `RUSTDOCFLAGS: -Dwarnings`; Makefile:310-312 sets only `RUSTFLAGS` | Export `RUSTDOCFLAGS` for `ayce`. Changes the target: owner's call | yes | Fixed |
| P-12 | Simplicity | `make watch` tests without `full`, so it skips the YAML and bot tests that `make test` runs | Makefile:367 against Makefile:92 | Say so in its help line | yes | Fixed |
| P-13 | Agreement | A Makefile comment says `ontology` is "Not in ayce yet"; it is | Makefile:212-213 against Makefile:312 | Correct the comment | yes | Fixed |
| P-14 | Agreement | README says `bot_selfplay` plays up to 50 hands; it plays up to 500. The count is a constant, with no flag | README.md:471; examples/bot_selfplay.rs:29 | Change 50 to 500 | yes | Fixed |
| P-15 | Install path | `install-tools` does not install cargo-nextest, which `ayce` needs. `doctor` does not check betterleaks or cargo-audit, which `security-scan` needs | Makefile:315-324, 330-363; bin/security-scan | Add them. Changes both targets: owner's call | yes | Fixed |
| P-16 | Agreement | A quick-start guide for gRPC examples and a `grpc` feature that are gone | docs/features/GRPC_QUICK_START.md:6, 14 (also GRPC_DEALER.md:132, 137); no such example or feature in Cargo.toml | Add a "retired" note at the top of both files | yes | Fixed |
| P-17 | Use path | The README `calc` example holds 5♦ in a hand and on the board. `calc` does not check for repeats, so the printed odds are for an impossible deal | README.md:146, 176; src/play/game.rs:286-292 and 324-332 (only dead cards are checked); examples/calc.rs, "THE HAND" uses 5♠ | Change the turn card to `5s` and paste fresh output. Needs a real run | yes | Fixed |

## Fixes applied

All in 0.25.2. Three targets changed, with the owner's OK: `ayce`, `install-tools`
and `doctor`.

- **P-1, P-2, P-5** README.md: Setup now gives the prerequisites, four `make`
  commands, and the private-repo note on `make ayce`. Makefile: the same note in
  the `ayce` help line.
- **P-3, P-4, P-14** README.md: corrected commands and hand count.
- **P-6** README.md: which code reads `HUPS_DB_PATH`, and `DISTINCT_KEY_PATH`.
- **P-7** `.env_EXAMPLE`: a note that nothing loads it, and the default path.
- **P-8, P-12, P-13** Makefile: nine `perf-*` help lines, the `watch` help line, one
  comment.
- **P-9** README.md: a "Use it" section.
- **P-10** Eight example headers and the `yaml_audit` hint: added features.
- **P-11** Makefile: `ayce` builds the docs with `RUSTDOCFLAGS=-Dwarnings`.
- **P-15** Makefile: `install-tools` adds cargo-nextest and cargo-audit; `doctor`
  checks betterleaks and cargo-audit.
- **P-17** README.md: `calc` uses the real board (5♠, 8♠), with fresh output.
- **P-16** GRPC_QUICK_START.md and GRPC_DEALER.md: "Retired" note.

**Checks after the fixes:** the inventory script finds no broken command in the
primary docs. `make help` lists the `perf-*` targets. `make -n` passes for
`ayce` and `watch`. Each example with a corrected command builds with the features
that its command names. `gto`, `the_hand` and `simple_collections_example` ran and
exited 0. `make lint` passes, and so do the 10 tests in `replay_play` and
`yaml_audit`. `make validate-okf` passes. The docs build with warnings denied, and `calc` ran
with the new cards. Not run: `make test`, `make ayce`, `make install-tools`
(it installs outside the repo).

---

## Evidence

### Newcomer walk

Read mode: results come from the dry run, the recipe and the manifest. No step was run.

| # | Step, as documented | Where | Result | Guess needed |
|---|---|---|---|---|
| 1 | Clone the repo | not documented | — | Which Rust? Only in rust-toolchain.toml and Cargo.toml |
| 2 | `cargo install cargo-make` | README.md:32 | not run: writes outside the repo | — |
| 3 | `cargo make` | README.md:45 | runs built-in tasks; no clean, clippy or doc step (broken promise) | Is this the right tool? There is a `Makefile` too |
| 4 | `cargo make docs` | README.md:51 | builds the docs; does not open them (broken promise) | — |
| 5 | `make` | not in Setup; the Makefile is there to see | dry run ok; the `ontology` step fails without the private checkout | Which target first? `make help` is not named. Which tools? `make doctor` is not named |
| 6 | `cargo run --example the_hand` | README.md:114 | example exists and needs no extra feature: first real use | — |

A user of the crate has a shorter path: `cargo add pkcore` (README.md:81), then
docs.rs, where the examples are doc tests.

### Variations a regular would want

| Variation | Knob | Documented? |
|---|---|---|
| All features | `--features full` | In Cargo.toml and CLAUDE.md; not in the README (P-9) |
| A longer bot marathon | `make marathon 10000` | yes, in `make help` |
| Another HUP database | `HUPS_DB_PATH` | yes, but three examples ignore it (P-6) |
| More or fewer self-play hands | source edit: examples/bot_selfplay.rs:29 | no (P-14) |

### Broken promises

- README.md:45 `cargo make`, README.md:51 `cargo make docs`: run, but do less than stated.
- README.md:316, 474, 481, 489, 492: fail as written.

In other docs, only the gRPC guides (P-16) count. The other hits are plans,
history or commands for sibling repos.

### Hidden features

- `perf-*`: not in `make help` (P-8). `perf-profile`, `perf-sweep`,
  `perf-native-all`, `perf-build` and `perf-build-all` are not in the README either.
- Env vars the README does not name: `DISTINCT_KEY_PATH`, `PKCORE_75BCM_CSV_PATH`,
  `MARATHON_HANDS`, `MARATHON_DUMP_PATH`, `POKERBENCH_DATA_DIR`.
- `Cargo.lock` is ignored on purpose (library), so a fresh clone resolves newer
  dependencies than the author's. `make ci-fresh` reproduces that.

### Target inventory

| Target | Purpose line (`make help`) | In docs | Dry run | Note |
|---|---|---|---|---|
| `default` | Run ayce | — | ok | P-2: alias of `ayce` |
| `help` | Display this help message | 20 (1 primary) | ok |  |
| `clean` | Clean build artifacts | — | ok |  |
| `build` | Build the project | 1 (0 primary) | ok |  |
| `test` | Run tests | 7 (3 primary) | ok |  |
| `ci` | Mirror GitHub Actions test job (RUSTFLAGS=-Dwarnings) | 2 (0 primary) | ok |  |
| `ci-fresh` | Like ci, but 'cargo update' first to match CI's fresh deps | 1 (0 primary) | ok |  |
| `heavy` | Run ignored heavy tests | 9 (0 primary) | ok |  |
| `marathon` | Run N-hand bot marathon stress test (default 1000) | 7 (0 primary) | ok |  |
| `nextest` | Run tests with cargo-nextest (installs if missing) | — | ok | asks before it installs cargo-nextest |
| `test-debug-json` | Run tests with debug-json feature (save/load use JSON) | — | ok |  |
| `build_test` | Clean, build, nextest, and doc tests | — | ok |  |
| `fmt` | Format code | — | ok |  |
| `clippy` | Run clippy linter | — | ok |  |
| `lint` | fmt + clippy with warnings denied (the everyday gate) | 31 (4 primary) | ok |  |
| `test-nightly` | Run all tests with nightly | — | ok |  |
| `clippy-nightly` | Run clippy with nightly and deny warnings | — | ok |  |
| `nightly` | Run nightly test and clippy checks | — | ok |  |
| `tree` | Show dependency tree | — | ok |  |
| `tree-duplicates` | Show duplicate dependencies | — | ok |  |
| `deny` | Run full cargo-deny checks | — | ok |  |
| `audit` | Run advisory-only security audit | — | ok |  |
| `security-scan` | Secrets scan (betterleaks) + cargo audit + cargo deny advisories | 2 (2 primary) | ok | needs betterleaks, cargo-audit, cargo-deny |
| `validate-okf` | Check .okf/ knowledge bundle conformance (OKF v0.1, strict) | 1 (0 primary) | ok |  |
| `ontology-checker` | **none in `make help`** | — | ok | helper |
| `ontology` | Check pkcore.ontology.toml against the code and tests (needs DKSKILLS) | 21 (2 primary) | ok | P-2: needs a private repo |
| `ontology-report` | The same check, with unpinned invariants as warnings | 10 (0 primary) | ok | needs a private repo |
| `ontology-ledger` | Regenerate docs/PKCORE_LEDGER.md (only when the check passes) | 7 (0 primary) | ok | needs a private repo |
| `diary-links` | Regenerate DIARY_LINKED.md (each DIARY.md line linked to its commit) | — | ok |  |
| `unused-deps` | Find unused dependencies with cargo-udeps | — | ok |  |
| `create_docs` | Build documentation | — | ok |  |
| `docs` | Build docs and open in browser | 2 (1 primary) | ok |  |
| `actionlint` | Lint GitHub Actions workflow files | 6 (0 primary) | ok |  |
| `test-kernel` | the bare kernel, as CI runs it: the suite with only entropy, plus kernel_determinism with nothing | 2 (0 primary) | ok |  |
| `test-serial` | Run the test suite with parallel OFF (exercises the serial arms) | 5 (0 primary) | ok |  |
| `check-features` | cargo check each feature alone on top of --no-default-features | — | ok |  |
| `ayce` | Run fmt, actionlint, build_test, test-kernel, test-serial, check-features, check-purity, check-wasm, clippy, docs and ontology (needs DKSKILLS, a private checkout; without it use lint and test) | 47 (4 primary) | ok | P-2: last step needs a private repo; P-11: fixed |
| `install-tools` | Install cargo-nextest, cargo-deny, cargo-audit, cargo-udeps, cargo-mutants, and cargo-llvm-cov | — | ok | P-15: fixed |
| `doctor` | Check which tools the targets here need are installed | 7 (2 primary) | ok | P-15: fixed |
| `watch` | Run cargo-watch for check/test loop (default features only; make test runs them all) | 2 (0 primary) | ok | P-12: tests without `full`; the help line now says so |
| `install-watch` | Install cargo-watch | — | ok |  |
| `check-wasm` | Check the library compiles for wasm32-unknown-unknown | 23 (0 primary) | ok |  |
| `check-purity-fs` | Fail on std::fs calls in the default and --no-default-features builds (run by check-purity) | 1 (0 primary) | ok |  |
| `check-purity` | Fail on rusqlite/zstd/termion/dotenvy/serde_yaml_bw/rayon/clap/csv/serde_json in the default and --no-default-features builds; warn on the rest | 80 (1 primary) | ok |  |
| `generate-hups-bin` | Generate generated/hups.bin for WASM embedded store | 1 (0 primary) | ok |  |
| `pokerbench-data` | Download the full PokerBench dataset (EPIC-43, ~720MB) | — | ok | ~720 MB download; `POKERBENCH_DATA_DIR` moves it |
| `mutants` | Run cargo-mutants on the whole codebase (slow) | — | ok |  |
| `mutants-diff` | Run cargo-mutants only on files changed vs main | — | ok | writes /tmp/pkcore-diff.txt |
| `coverage` | Generate HTML code coverage report | — | ok |  |
| `coverage-open` | Generate HTML coverage report and open in browser | — | ok |  |
| `release-notes` | Preview release notes for TAG=vX.Y.Z | 3 (0 primary) | ok |  |
| `perf-build` | Build the pure-kernel runner | — | ok | P-8: fixed |
| `perf-native` | Measure the pure kernel, write docs/perf/results/ | 14 (2 primary) | ok | P-8: fixed |
| `perf-report` | Regenerate docs/perf/RESULTS.md from the results files | 8 (1 primary) | ok | P-8: fixed |
| `perf-profile` | Profile one workload with samply: WORKLOAD=<name> | 1 (0 primary) | ok | P-8: fixed |
| `perf-build-all` | Build the runner with all perf features on | — | ok | P-8: fixed |
| `perf-native-all` | The same with all perf features on | 5 (0 primary) | ok | P-8: fixed |
| `perf-sweep` | Measure the parallel workloads at several thread counts | 5 (0 primary) | ok | P-8: fixed |
| `perf-bench` | The nano workloads under Criterion and Divan | 2 (1 primary) | ok | P-8: fixed |
| `perf-check` | fmt + clippy + test the perf/ crate | 12 (2 primary) | ok | P-8: fixed |
| `fuzz` | Fuzz a string parser (FUZZ_TARGET=card_strings/range_strings, nightly + cargo-fuzz) | — | ok |  |
| `fuzz-check` | fmt + clippy the fuzz/ crate | — | ok |  |
| `betterleaks` | Secrets scan only; dated report under docs/betterleaks/ | 1 (1 primary) | ok |  |
| `open` | Open the repo's GitHub page in the browser | 1 (1 primary) | ok |  |

**Inventory run:** `python3 <skill-dir>/scripts/inventory.py . --trust-makefile`; make ran: yes (the one `$(eval …)`, Makefile:118, only turns the `marathon` hand count into a no-op target); cargo checked: yes. The script reports `cargo make` as unable to work; a check with cargo-make 0.37.24 showed that it falls back to built-in tasks.

## Notes (human)
