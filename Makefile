.PHONY: lint check-purity-fs test-serial clean build test build_test fmt clippy actionlint create_docs ayce default help docs test-nightly clippy-nightly nightly tree tree-duplicates deny audit unused-deps install-tools doctor watch install-watch check-wasm check-purity generate-hups-bin audit-hups test-debug-json nextest heavy marathon mutants mutants-diff coverage coverage-open ci ci-fresh pokerbench-data validate-okf release-notes diary-links perf-build perf-native perf-report perf-profile perf-check perf-build-all perf-native-all perf-sweep perf-bench ontology ontology-report ontology-ledger ontology-checker

# Default target
default: ayce

# Default features are the pure kernel since 0.15.0 (docs/audits/KERNEL_PURITY_AUDIT.md
# fix 1). Dev targets build and test with `full`, which restores everything that
# used to be on by default — YAML, bots, rayon, JSON, CSV, file and console
# helpers — plus the SQLite/zstd `store` layer. test-kernel and check-purity
# are what cover the lean builds.
FULL := --features full

# Display help information
help:
	@echo "Available targets:"
	@echo "  make (default)       - Run ayce"
	@echo "  make build           - Build the project"
	@echo "  make clean           - Clean build artifacts"
	@echo "  make test            - Run tests"
	@echo "  make ci              - Mirror GitHub Actions test job (RUSTFLAGS=-Dwarnings)"
	@echo "  make ci-fresh        - Like ci, but 'cargo update' first to match CI's fresh deps"
	@echo "  make nextest         - Run tests with cargo-nextest (installs if missing)"
	@echo "  make heavy           - Run ignored heavy tests"
	@echo "  make marathon [N]    - Run N-hand bot marathon stress test (default 1000)"
	@echo "  make test-debug-json - Run tests with debug-json feature (save/load use JSON)"
	@echo "  make build_test      - Clean, build, nextest, and doc tests"
	@echo "  make fmt             - Format code"
	@echo "  make clippy          - Run clippy linter"
	@echo "  make lint            - fmt + clippy with warnings denied (the everyday gate)"
	@echo "  make actionlint      - Lint GitHub Actions workflow files"
	@echo "  make create_docs     - Build documentation"
	@echo "  make docs            - Build docs and open in browser"
	@echo "  make test-kernel     - the bare kernel, as CI runs it: the suite with only entropy, plus kernel_determinism with nothing"
	@echo "  make test-serial     - Run the test suite with parallel OFF (exercises the serial arms)"
	@echo "  make check-features  - cargo check each feature alone on top of --no-default-features"
	@echo "  make ayce            - Run fmt, actionlint, build_test, test-kernel, test-serial, check-features, check-purity, check-wasm, clippy, docs and ontology (needs DKSKILLS, a private checkout; without it use lint and test)"
	@echo "  make help            - Display this help message"
	@echo ""
	@echo "Nightly:"
	@echo "  make test-nightly    - Run all tests with nightly"
	@echo "  make clippy-nightly  - Run clippy with nightly and deny warnings"
	@echo "  make nightly         - Run nightly test and clippy checks"
	@echo "  make unused-deps     - Find unused dependencies with cargo-udeps"
	@echo ""
	@echo "Dependencies and Security:"
	@echo "  make tree            - Show dependency tree"
	@echo "  make tree-duplicates - Show duplicate dependencies"
	@echo "  make deny            - Run full cargo-deny checks"
	@echo "  make audit           - Run advisory-only security audit"
	@echo "  make security-scan   - Secrets scan (betterleaks) + cargo audit + cargo deny advisories"
	@echo "  make betterleaks     - Secrets scan only; dated report under docs/betterleaks/"
	@echo "  make open            - Open the repo's GitHub page in the browser"
	@echo "  make oracle-build    - Build the outside river solver from ORACLE_SRC (needs cmake and a C++17 compiler)"
	@echo "  make oracle-river    - Solve seven river spots with it and with pkcore; print the table"
	@echo "  make oracle-record   - The same, and write new recordings for tests/oracle_river.rs"
	@echo "  make check-docs      - Check that SECURITY.md supports the version in Cargo.toml"
	@echo "  make validate-okf    - Check .okf/ knowledge bundle conformance (OKF v0.1, strict)"
	@echo "  make ontology        - Check pkcore.ontology.toml against the code and tests (needs DKSKILLS)"
	@echo "  make ontology-report - The same check, with unpinned invariants as warnings"
	@echo "  make ontology-ledger - Regenerate docs/PKCORE_LEDGER.md (only when the check passes)"
	@echo "  make fuzz            - Fuzz a string parser (FUZZ_TARGET=card_strings|range_strings, nightly + cargo-fuzz)"
	@echo "  make fuzz-check      - fmt + clippy the fuzz/ crate"
	@echo "  make release-notes   - Preview release notes for TAG=vX.Y.Z"
	@echo "  make diary-links     - Regenerate docs/DIARY_LINKED.md (each docs/DIARY.md line linked to its commit)"
	@echo ""
	@echo "WebAssembly:"
	@echo "  make check-wasm         - Check the library compiles for wasm32-unknown-unknown"
	@echo "  make check-purity       - Fail on rusqlite/zstd/termion/dotenvy/serde_yaml_bw/rayon/clap/csv/serde_json in the default and --no-default-features builds; warn on the rest"
	@echo "  make check-purity-fs    - Fail on std::fs calls in the default and --no-default-features builds (run by check-purity)"
	@echo "  make generate-hups-bin  - Generate generated/hups.bin for WASM embedded store"
	@echo "  make audit-hups         - Count the preflop chart again without pkcore code; OLD=<file> also checks what changed"
	@echo ""
	@echo "Datasets:"
	@echo "  make pokerbench-data    - Download the full PokerBench dataset (EPIC-43, ~720MB)"
	@echo ""
	@echo "Performance (the standalone perf/ crate):"
	@echo "  make perf-native     - Measure the pure kernel, write docs/perf/results/"
	@echo "  make perf-native-all - The same with all perf features on"
	@echo "  make perf-sweep      - Measure the parallel workloads at several thread counts"
	@echo "  make perf-report     - Regenerate docs/perf/RESULTS.md from the results files"
	@echo "  make perf-bench      - The nano workloads under Criterion and Divan"
	@echo "  make perf-profile    - Profile one workload with samply: WORKLOAD=<name>"
	@echo "  make perf-check      - fmt + clippy + test the perf/ crate"
	@echo "  make perf-build      - Build the pure-kernel runner"
	@echo "  make perf-build-all  - Build the runner with all perf features on"
	@echo ""
	@echo "Tools and Workflow:"
	@echo "  make install-tools   - Install cargo-nextest, cargo-deny, cargo-audit, cargo-udeps, cargo-mutants, and cargo-llvm-cov"
	@echo "  make doctor          - Check which tools the targets here need are installed"
	@echo "  make watch           - Run cargo-watch for check/test loop (default features only; make test runs them all)"
	@echo "  make install-watch   - Install cargo-watch"
	@echo "  make mutants         - Run cargo-mutants on the whole codebase (slow)"
	@echo "  make mutants-diff    - Run cargo-mutants only on files changed vs main"
	@echo "  make coverage        - Generate HTML code coverage report"
	@echo "  make coverage-open   - Generate HTML coverage report and open in browser"
	@echo ""

# Clean build artifacts
clean:
	cargo clean

# Build the project
build:
	cargo build $(FULL)

# Run tests
test:
	cargo test $(FULL)

# Mirror the GitHub Actions test job exactly: warnings are hard errors and
# incremental compilation is off. Uses the CURRENT Cargo.lock.
ci:
	RUSTFLAGS="-Dwarnings" CARGO_INCREMENTAL=0 cargo test --all $(FULL)

# Like `ci`, but first re-resolves dependencies to the latest compatible
# versions. CI has no committed Cargo.lock and resolves fresh on every run,
# so this is what catches breakage from newer deps (e.g. a method deprecated
# in a point release) before it reaches GitHub.
ci-fresh:
	cargo update
	RUSTFLAGS="-Dwarnings" CARGO_INCREMENTAL=0 cargo test --all $(FULL)

# Run ignored heavy tests
heavy:
	cargo test $(FULL) --test heavy_tests -- --ignored

# Run the bot marathon stress test: `make marathon` (1000 hands) or
# `make marathon 10000`. `make marathon MARATHON_HANDS=10000` also works.
# The extra word is turned into the hand count and a no-op target.
ifeq (marathon,$(firstword $(MAKECMDGOALS)))
  MARATHON_ARG := $(word 2,$(MAKECMDGOALS))
  ifneq ($(MARATHON_ARG),)
    MARATHON_HANDS := $(MARATHON_ARG)
    $(eval $(MARATHON_ARG):;@:)
  endif
endif
MARATHON_HANDS ?= 1000

marathon:
	MARATHON_HANDS=$(MARATHON_HANDS) cargo test $(FULL) --test bot_marathon -- --include-ignored --nocapture

# Run tests with cargo-nextest (installs if not present)
nextest:
	@if ! cargo nextest --version >/dev/null 2>&1; then \
		echo "cargo-nextest is not installed."; \
		printf "Would you like to install it now? [y/N] "; \
		read answer; \
		if [ "$$answer" = "y" ] || [ "$$answer" = "Y" ]; then \
			cargo install --locked cargo-nextest; \
		else \
			echo "Skipping. Run 'cargo install cargo-nextest' to install manually."; \
			exit 1; \
		fi; \
	fi
	cargo nextest run $(FULL)

# Run tests with the debug-json feature enabled (SolverResult::save/load use JSON)
test-debug-json:
	cargo test --features full,debug-json

# Clean once, then build, run nextest, and run doc tests
build_test: clean build nextest
	cargo test --doc $(FULL)

# Format code
fmt:
	cargo fmt --all

# Run clippy linter
clippy:
	cargo clippy $(FULL)

# The everyday gate: format, then clippy with warnings as errors, as ayce does.
# Pair it with only the tests for the code you touched; keep ayce for special
# occasions.
lint: export RUSTFLAGS := -Dwarnings
lint: fmt clippy

test-nightly:
	cargo +nightly test --all-targets --all-features

clippy-nightly:
	cargo +nightly clippy --lib --all-features -- -D warnings

nightly: test-nightly clippy-nightly

# Show dependency tree
tree:
	@echo "Showing dependency tree..."
	cargo tree --workspace

# Show duplicate dependencies
tree-duplicates:
	@echo "Showing duplicate dependencies..."
	cargo tree --workspace --duplicates

# Security checks with cargo-deny
deny:
	@echo "Running cargo-deny checks..."
	cargo deny check

# Security audit with cargo-deny (advisories only)
audit:
	@echo "Running security audit..."
	cargo deny check advisories

# Secrets scan + dependency vulnerability scan. bin/security-scan is the one
# definition; security.yaml calls the same script.
.PHONY: security-scan
security-scan: ## secrets scan (betterleaks) + dependency vulnerability scan
	./bin/security-scan

# SECURITY.md must support the minor version in Cargo.toml, and no other. CI runs
# this too.
.PHONY: check-docs
check-docs:
	@minor=$$(sed -n 's/^version = "\([0-9]*\.[0-9]*\)\..*/\1/p' Cargo.toml | head -1); \
	if [ -z "$$minor" ]; then echo "FAIL: no version in Cargo.toml"; exit 1; fi; \
	yes=$$(sed -n 's/^| *\([^|]*[^| ]\) *| *Yes *|$$/\1/p' SECURITY.md); \
	no=$$(sed -n 's/^| *\([^|]*[^| ]\) *| *No *|$$/\1/p' SECURITY.md); \
	if [ "$$yes" != "$$minor.x" ] || [ "$$no" != "< $$minor" ]; then \
		echo "FAIL: Cargo.toml is at $$minor. SECURITY.md supports '$$yes' and not '$$no'."; \
		echo "It needs '$$minor.x' (Yes) and '< $$minor' (No)."; \
		exit 1; \
	fi; \
	echo "OK: SECURITY.md supports $$minor.x"

# Validate the .okf/ knowledge bundle against the OKF v0.1 spec (strict: warnings fail too).
# scripts/okf_validate.py is vendored verbatim from the okf skill
# (github.com/scaccogatto/okf-skills, plugin v0.4.0); it carries PEP 723
# metadata, so uv runs it dependency-free. Falls back to python3 + pyyaml.
validate-okf:
	@echo "Validating .okf/ bundle (OKF v0.1, strict)..."
	@if command -v uv >/dev/null 2>&1; then \
		uv run scripts/okf_validate.py .okf --strict; \
	else \
		python3 -c 'import yaml' 2>/dev/null || python3 -m pip install --quiet pyyaml; \
		python3 scripts/okf_validate.py .okf --strict; \
	fi

# EPIC-124: check pkcore.ontology.toml, the kernel's written contract, against
# the code and the tests. The checker lives in a dkskills checkout; set DKSKILLS
# to point at it. In ayce since 0.25.0, so ayce needs that checkout too.
DKSKILLS ?= ../../folkengine/dkskills
ONTOLOGY_CHECK := $(DKSKILLS)/skills/kernel-ontology/scripts/check_ontology.py
PKCORE_LEDGER := docs/PKCORE_LEDGER.md

ontology-checker:
	@test -f $(ONTOLOGY_CHECK) || { echo "No checker at $(ONTOLOGY_CHECK). Set DKSKILLS to a folkengine/dkskills checkout."; exit 1; }

ontology: ontology-checker
	python3 $(ONTOLOGY_CHECK) .

ontology-report: ontology-checker
	python3 $(ONTOLOGY_CHECK) --report .

# The ledger is generated: regenerate it, never edit it. The checker prints
# no ledger while a HARD finding remains, so the old file stays in place.
ontology-ledger: ontology-checker
	@python3 $(ONTOLOGY_CHECK) --ledger . > $(PKCORE_LEDGER).tmp \
		&& mv $(PKCORE_LEDGER).tmp $(PKCORE_LEDGER) \
		&& echo "Wrote $(PKCORE_LEDGER)" \
		|| { cat $(PKCORE_LEDGER).tmp; rm -f $(PKCORE_LEDGER).tmp; exit 1; }

# EPIC-129: pkcore's river solver beside an outside one. The other program is
# never vendored; ORACLE_SRC points at a checkout. No other target needs these.
ORACLE_SRC ?= ../../noambrown/poker_solver
ORACLE_COMMIT ?= 6a10442
ORACLE_DIR := target/oracle
ORACLE_BIN := $(ORACLE_DIR)/river_solver_optimized

.PHONY: oracle-build oracle-river oracle-record
oracle-build:
	@if [ ! -d "$(ORACLE_SRC)/cpp" ]; then \
		echo "No oracle at $(ORACLE_SRC). Clone https://github.com/noambrown/poker_solver there,"; \
		echo "or set ORACLE_SRC=<path>. Nothing else in this repo needs it."; \
		exit 1; \
	fi
	@found=$$(git -C "$(ORACLE_SRC)" rev-parse --short=7 HEAD) || exit 1; \
	if [ "$$found" != "$(ORACLE_COMMIT)" ]; then \
		echo "The oracle is at $$found, and the recordings are from $(ORACLE_COMMIT)."; \
		echo "Check out $(ORACLE_COMMIT) there, or set ORACLE_COMMIT=$$found."; \
		exit 1; \
	fi; \
	if [ -n "$$(git -C "$(ORACLE_SRC)" status --porcelain -- cpp)" ]; then \
		echo "The oracle at $(ORACLE_SRC) has local changes in cpp/."; \
		exit 1; \
	fi
	@cmake -S "$(ORACLE_SRC)/cpp" -B $(ORACLE_DIR) -DCFR_USE_DOUBLE=ON -DCMAKE_BUILD_TYPE=Release >/dev/null
	@cmake --build $(ORACLE_DIR) >/dev/null
	@echo "Oracle $(ORACLE_COMMIT) built: $(ORACLE_BIN)"

oracle-river: oracle-build
	@cargo run --quiet --release --features full --example oracle_river -- --bin $(ORACLE_BIN)

oracle-record: oracle-build
	@cargo run --quiet --release --features full --example oracle_river -- --bin $(ORACLE_BIN) --record

# Regenerate docs/DIARY_LINKED.md: every docs/DIARY.md line linked to the commit that wrote it.
diary-links:
	@python3 scripts/link_diary.py docs/DIARY.md docs/DIARY_LINKED.md

# Check for unused dependencies (requires nightly)
unused-deps:
	@echo "Checking for unused dependencies..."
	cargo +nightly udeps --workspace --all-features

# Create documentation. `ayce` sets DOC_ENV, so a rustdoc warning (a broken doc
# link) fails there, as it does in CI's Doc job.
create_docs:
	$(DOC_ENV) cargo doc --no-deps $(FULL)

# Open documentation in browser
docs: create_docs
	@DOC_PATH="./target/doc/pkcore/index.html"; \
	if command -v xdg-open >/dev/null 2>&1; then \
		xdg-open "$$DOC_PATH"; \
	elif command -v open >/dev/null 2>&1; then \
		open "$$DOC_PATH"; \
	else \
		echo "No supported opener found (tried xdg-open and open)."; \
		echo "Open $$DOC_PATH manually."; \
		exit 1; \
	fi

# All You Can Eat - Run all checks at CI strictness.
# Target-specific exports propagate to every prerequisite recipe (build,
# nextest, doc tests, clippy), so warnings become hard errors exactly like
# the GitHub Actions job. Standalone targets (e.g. `make test`) stay lenient.
# Lint GitHub Actions workflow files (auto-discovers .github/workflows/).
# Not a cargo tool — install with `brew install actionlint`, or see
# https://github.com/rhysd/actionlint#installation for other options.
# Missing tool = skip with a warning so `make ayce` works on machines without
# it; an actual lint failure still fails the build.
actionlint:
	@if command -v actionlint >/dev/null 2>&1; then \
		actionlint; \
	else \
		echo "WARNING: actionlint not installed — skipping workflow lint. Please install it: https://github.com/rhysd/actionlint#installation"; \
	fi

# Mirror the CI kernel job. `build_test` runs with `--features full`, which
# is how a test written against a feature-gated impl passed `ayce` and failed
# only on GitHub (2026-08-21). The bare kernel must build and pass its own
# tests with every default feature off, and each feature must compile alone.
#
# Since 0.15.0 the suite itself needs `entropy`: its tables are built with
# `Player::new`-style conveniences that mint random ids. So the suite runs with
# `entropy` on, and `tests/kernel_determinism.rs` — which uses only the seeded
# APIs — runs against the real entropy-free build.
test-kernel:
	cargo test --no-default-features --features entropy
	cargo test --no-default-features --test kernel_determinism

# Runs the library WITHOUT `parallel`, so the serial arms of the equity engine,
# range equity and turn evaluation are executed rather than merely compiled.
# `check-features` only type-checks them; this is what proves the serial fold
# and the rayon reduce agree (see
# `exact_enumerate__counts_are_identical_serial_or_parallel`).
test-serial:
	cargo test --no-default-features --features equity,bot-profiles,hand-histories,player-stats,entropy

# Each feature twice: the lib alone without `entropy` (so no core path leans on
# OS randomness), then lib and tests with it (the tests need it, see
# test-kernel).
check-features:
	@cargo check --no-default-features --lib || exit 1; \
	for f in hand-histories bot-profiles player-stats player-stats-persistence equity json csv persistence hup-charts terminal tabular entropy; do \
		echo "--- cargo check --no-default-features --features $$f --lib"; \
		cargo check --no-default-features --features $$f --lib || exit 1; \
		echo "--- cargo check --no-default-features --features $$f,entropy --lib --tests"; \
		cargo check --no-default-features --features $$f,entropy --lib --tests || exit 1; \
	done

ayce: export RUSTFLAGS := -Dwarnings
ayce: export CARGO_INCREMENTAL := 0
ayce: DOC_ENV := RUSTDOCFLAGS=-Dwarnings
ayce: fmt actionlint build_test test-kernel test-serial check-features check-purity check-wasm clippy create_docs check-docs ontology

# Install required tools
install-tools:
	@echo "Installing development tools..."
	cargo install --locked cargo-nextest
	cargo install cargo-deny
	cargo install --locked cargo-audit
	cargo install cargo-udeps
	cargo install --locked cargo-mutants
	cargo install cargo-llvm-cov
	rustup component add llvm-tools
	@echo ""
	@echo "✓ Tools installed!"
	@echo ""

# Check that the tools the targets in this file use are installed. Prints ✓ or
# ✗ per tool, with the install command for each ✗. Fails only when a tool that
# `make ayce` needs is missing; the other groups are for optional targets and
# for the WIT / component work of EPIC-91 (docs/epics/EPIC-91_Kernel_on_seL4.md).
doctor:
	@missing=0; \
	check() { \
		if sh -c "$$2" >/dev/null 2>&1; then \
			printf '  ✓ %s\n' "$$1"; \
		else \
			printf '  ✗ %s — %s\n' "$$1" "$$3"; \
			if [ "$$4" = required ]; then missing=1; fi; \
		fi; \
	}; \
	echo "Needed by make ayce:"; \
	check "rust 1.100.1" "rustup run 1.100.1 rustc --version" "rustup toolchain install 1.100.1" required; \
	check "rustfmt" "cargo fmt --version" "rustup component add rustfmt" required; \
	check "clippy" "cargo clippy --version" "rustup component add clippy" required; \
	check "wasm32-unknown-unknown" "rustup target list --installed | grep -qx wasm32-unknown-unknown" "rustup target add wasm32-unknown-unknown" required; \
	check "cargo-nextest" "cargo nextest --version" "cargo install --locked cargo-nextest" required; \
	check "python3" "command -v python3" "brew install python" required; \
	check "dkskills checkout" "test -f $(ONTOLOGY_CHECK)" "git clone folkengine/dkskills, then set DKSKILLS" required; \
	echo "Optional targets:"; \
	check "actionlint" "command -v actionlint" "brew install actionlint"; \
	check "uv or python3" "command -v uv || command -v python3" "brew install uv"; \
	check "nightly toolchain" "rustup run nightly rustc --version" "rustup toolchain install nightly"; \
	check "betterleaks" "command -v betterleaks" "brew install betterleaks"; \
	check "cargo-deny" "cargo deny --version" "make install-tools"; \
	check "cargo-audit" "cargo audit --version" "make install-tools"; \
	check "cargo-udeps" "cargo +nightly udeps --version" "make install-tools"; \
	check "cargo-mutants" "cargo mutants --version" "make install-tools"; \
	check "cargo-llvm-cov" "cargo llvm-cov --version" "make install-tools"; \
	check "llvm-tools" "rustup component list --installed | grep -q llvm-tools" "rustup component add llvm-tools"; \
	check "cargo-watch" "cargo watch --version" "make install-watch"; \
	check "samply" "command -v samply" "cargo install --locked samply"; \
	echo "WIT and components (EPIC-91):"; \
	check "wasm-tools" "command -v wasm-tools" "cargo install --locked wasm-tools"; \
	check "wit-bindgen" "command -v wit-bindgen" "cargo install --locked wit-bindgen-cli"; \
	check "wasmtime" "command -v wasmtime" "cargo install --locked wasmtime-cli"; \
	if [ $$missing -ne 0 ]; then echo "A tool make ayce needs is missing."; exit 1; fi

# Watch mode for development (requires cargo-watch)
watch:
	cargo watch -x "check --workspace" -x "test --workspace"

# Install cargo-watch
install-watch:
	cargo install cargo-watch

# Check that the library compiles for WebAssembly
# Three configurations, because they fail differently. The default build is
# what a plain browser dependency gets — since 0.15.0 it carries no `parallel`,
# so no rayon thread pool it has no threads to run (see the Parallelism section
# in src/lib.rs). The second is pkarena0-web's set, the YAML surfaces plus
# player-stats. The third is bowery's set (equity, hand-histories,
# bot-profiles; EPIC-93). The crate has no binaries, so each checks the library.
check-wasm:
	cargo check --target wasm32-unknown-unknown
	cargo check --target wasm32-unknown-unknown --no-default-features --features equity,bot-profiles,hand-histories,player-stats
	cargo check --target wasm32-unknown-unknown --no-default-features --features equity,hand-histories,bot-profiles

# Kernel purity gate (AUDIT_Fable_5.md III.1 / III.6.1): assert that neither the
# `--no-default-features` build nor the plain default build (what `cargo add
# pkcore` resolves) holds any crate on the HARD list. Checking the default tree
# is what makes "pure by default" (KERNEL_PURITY_AUDIT.md fix 1, 0.15.0) a
# tested property rather than a Cargo.toml comment.
#
# serde_yaml_bw used to be a documented exception: it arrived transitively via
# `pkstate`, so the bot-profiles/hand-histories gates could not actually keep a
# YAML parser out of a lean build. `pkstate` was dropped from Cargo.toml, which
# closed that edge — MURATORI_AUDIT.md (0.10.0) verified `cargo tree
# --no-default-features -e normal | grep -c serde_yaml_bw` returns 0. It is in
# the pattern below so a future first-party edge fails CI instead of being
# rediscovered by the next audit.
#
# This target is the single source of the purity gate — the CI job in
# basic.yaml invokes `make check-purity` rather than re-inlining the pipeline
# (audit P9j.4). The `::error::` prefix is a GitHub Actions annotation in CI and
# a harmless plain line locally.
# Two lists, on purpose. HARD is what the crate already keeps out of the pure
# build, and it fails the gate. WARN is the rest of the domain-kernel skill's
# banned set (docs/audits/KERNEL_PURITY_AUDIT.md) — those crates are still in the pure
# tree today, so naming them here reports without blocking. As each one leaves
# the pure tree, move it from WARN to HARD and the gate ratchets shut.
#
# `rand` and `postcard` are deliberately on neither list. A seeded PRNG is pure
# arithmetic, and cardpack needs `rand` non-optionally, so it can never leave.
# The OS entropy behind `rand::rng()` and `Uuid::new_v4()` is the real leak, and
# every path to it goes through `getrandom` — that is the name the ratchet
# closes on. `postcard` never appears in a public signature (audit §3).
PURITY_HARD := rusqlite|zstd|termion|dotenvy|serde_yaml_bw|rayon|clap|structopt|csv|serde_json
# The kernel build must also be free of OS entropy (audit fix 8, 0.15.0). The
# default build keeps it: the `entropy` feature is on by default, for the
# random-id and ambient-shuffle conveniences, so there it is only warned.
PURITY_HARD_KERNEL := $(PURITY_HARD)|getrandom
PURITY_WARN := serde_yaml|serde_cbor|ciborium|bincode|rmp|toml|ron|quick-xml|serde-xml-rs|plist|tokio|async-std|smol|reqwest|hyper|ureq|tonic|axum|actix-web|warp|rocket|sqlx|diesel|sled|redb|getrandom|fastrand|oorandom

# Match a whole crate name in a `cargo tree` line ("├── getrandom v0.3.4"), so a
# longer name that contains a banned one (`serde_json_lenient`) is not a match.
PURITY_MATCH = (^|[^[:alnum:]_-])($(1)) v[0-9]

# `$$mode` is left unquoted on purpose: empty, it expands to no argument at all,
# which is the plain default build.
# No filesystem calls in the lean builds (DEFECT_038). Clippy checks only the
# code each build compiles, with the extra config in .config/purity/.
check-purity-fs:
	@for mode in --no-default-features ""; do \
		label=$${mode:-default features}; \
		CLIPPY_CONF_DIR=.config/purity cargo clippy $$mode --lib --quiet -- \
			-A clippy::all -A warnings \
			-D clippy::disallowed_methods -D clippy::disallowed_types || { \
			echo "::error::Purity gate failed ($$label): file IO outside \`persistence\` (see above)."; \
			exit 1; }; \
		echo "Purity gate passed ($$label): no std::fs calls."; \
	done

check-purity: check-purity-fs
	@for mode in --no-default-features ""; do \
		label=$${mode:-default features}; \
		tree=$$(cargo tree $$mode -e no-dev) || exit 1; \
		if [ -n "$$mode" ]; then hard='$(call PURITY_MATCH,$(PURITY_HARD_KERNEL))'; names='$(PURITY_HARD_KERNEL)'; \
		else hard='$(call PURITY_MATCH,$(PURITY_HARD))'; names='$(PURITY_HARD)'; fi; \
		leaked=$$(echo "$$tree" | grep -iE "$$hard" || true); \
		if [ -n "$$leaked" ]; then \
			echo "::error::Purity gate failed ($$label) — these crates must stay out of the pure build:"; \
			echo "$$leaked"; \
			exit 1; \
		fi; \
		echo "Purity gate passed ($$label): none of $$names."; \
		watched=$$(echo "$$tree" | grep -iE '$(call PURITY_MATCH,$(PURITY_WARN))' || true); \
		if [ -n "$$watched" ]; then \
			echo "::warning::Not yet pure ($$label) — these banned crates survive:"; \
			echo "$$watched"; \
			echo "See docs/audits/KERNEL_PURITY_AUDIT.md. This does not fail the build yet."; \
		fi; \
	done

# Generate the embedded HUP binary store for WASM builds
generate-hups-bin:
	cargo run --features store --example export_hups_bin

# Count every heads-up matchup again, with no pkcore code, and compare it with
# generated/hups.bin and hups.db. Run it each time the chart changes. OLD is the
# chart from before, to check that only wrong rows changed.
audit-hups:
	cargo run --release --features store --example audit_hups -- $(if $(OLD),--old "$(OLD)")

# Download the full PokerBench dataset (EPIC-43) — both the test and train
# splits, CSV + JSON (~720 MB total) — into POKERBENCH_DATA_DIR (default
# ./data/pokerbench, which is gitignored). Re-runnable: existing files are
# skipped, so an interrupted run can simply be re-invoked. Used by the
# `pokerbench` feature's loaders and the ignored real-data integration tests.
pokerbench-data:
	@dir="$${POKERBENCH_DATA_DIR:-data/pokerbench}"; \
	base="https://huggingface.co/datasets/RZ412/PokerBench/resolve/main"; \
	mkdir -p "$$dir"; \
	for f in \
		preflop_1k_test_set_game_scenario_information.csv \
		preflop_1k_test_set_prompt_and_label.json \
		preflop_60k_train_set_game_scenario_information.csv \
		preflop_60k_train_set_prompt_and_label.json \
		postflop_10k_test_set_game_scenario_information.csv \
		postflop_10k_test_set_prompt_and_label.json \
		postflop_500k_train_set_game_scenario_information.csv \
		postflop_500k_train_set_prompt_and_label.json ; do \
		if [ -f "$$dir/$$f" ]; then \
			echo "exists, skipping: $$f"; \
		else \
			echo "downloading:    $$f"; \
			curl -fL --progress-bar -o "$$dir/$$f" "$$base/$$f" \
				|| { echo "FAILED: $$f"; rm -f "$$dir/$$f"; exit 1; }; \
		fi; \
	done; \
	echo "PokerBench dataset ready in $$dir"

# Run mutation testing on the full codebase (slow — can take hours)
mutants:
	@if ! cargo mutants --version >/dev/null 2>&1; then \
		echo "cargo-mutants is not installed."; \
		printf "Would you like to install it now? [y/N] "; \
		read answer; \
		if [ "$$answer" = "y" ] || [ "$$answer" = "Y" ]; then \
			cargo install --locked cargo-mutants; \
		else \
			echo "Skipping. Run 'cargo install cargo-mutants' to install manually."; \
			exit 1; \
		fi; \
	fi
	cargo mutants

# Run mutation testing only on files changed vs main (faster, good before pushing)
mutants-diff:
	@if ! cargo mutants --version >/dev/null 2>&1; then \
		echo "cargo-mutants is not installed. Run 'make install-tools' first."; \
		exit 1; \
	fi
	git diff main..HEAD > /tmp/pkcore-diff.txt
	cargo mutants --in-diff /tmp/pkcore-diff.txt

# Generate HTML code coverage report using cargo-llvm-cov.
# `--all-features` matches CI (basic.yaml coverage job and release.yml), which
# instruments feature-gated code (equity, generators, ...) — without it the
# local number permanently disagrees with the CI number.
coverage:
	@if ! cargo llvm-cov --version >/dev/null 2>&1; then \
		echo "cargo-llvm-cov is not installed."; \
		printf "Would you like to install it now? [y/N] "; \
		read answer; \
		if [ "$$answer" = "y" ] || [ "$$answer" = "Y" ]; then \
			cargo install cargo-llvm-cov; \
			rustup component add llvm-tools; \
		else \
			echo "Skipping. Run 'cargo install cargo-llvm-cov && rustup component add llvm-tools' to install manually."; \
			exit 1; \
		fi; \
	fi
	cargo llvm-cov --all-features --html
	@echo "Coverage report: target/llvm-cov/html/index.html"

# Generate HTML coverage report and open in browser
coverage-open: coverage
	@COV_PATH="./target/llvm-cov/html/index.html"; \
	if command -v xdg-open >/dev/null 2>&1; then \
		xdg-open "$$COV_PATH"; \
	elif command -v open >/dev/null 2>&1; then \
		open "$$COV_PATH"; \
	else \
		echo "No supported opener found (tried xdg-open and open)."; \
		echo "Open $$COV_PATH manually."; \
		exit 1; \
	fi

# Preview the release notes a tag would produce, without tagging anything.
# Same script the Release workflow runs, so local and CI cannot drift (P9j.4).
release-notes:
	@if [ -z "$(TAG)" ]; then \
		echo "Usage: make release-notes TAG=v0.3.2"; \
		exit 1; \
	fi
	@./scripts/release_notes.sh "$(TAG)"

# ---------------------------------------------------------------------------
# Performance harness (docs/superpowers/specs/2026-07-30-kernel-performance-
# harness-design.md). The perf crate is its own workspace root, so these
# targets cd into perf/ rather than using the root cargo invocation.
# ---------------------------------------------------------------------------
PKCORE_VERSION := $(shell grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
PERF_BIN := perf/target/release/perf
PERF_TARGET_DIR_ALL := target/all-features
PERF_BIN_ALL := perf/$(PERF_TARGET_DIR_ALL)/release/perf

# Phony, not a file target keyed on $(PERF_BIN): a bare `$(PERF_BIN):` rule
# with no prerequisites only reruns `cargo build` when the binary file is
# absent, so any perf/src edit was silently ignored by perf-native,
# perf-report, and perf-profile once the binary existed once. `cargo build`
# already does its own cheap up-to-date check; let it, rather than relying on
# make's file-timestamp tracking to decide whether a rebuild is needed.
.PHONY: perf-build
perf-build:
	cd perf && cargo build --release

# Measure the pure kernel on this host and write a results file.
perf-native: perf-build
	PKCORE_VERSION=$(PKCORE_VERSION) $(PERF_BIN) run \
		--utc "$$(date -u +%Y-%m-%dT%H:%M:%SZ)"

# Regenerate docs/perf/RESULTS.md from every committed results file.
perf-report: perf-build
	$(PERF_BIN) report

# Profile one workload with samply. Requires: cargo install samply
# Usage: make perf-profile WORKLOAD=eval.seven.hand_rank_value
# Uses the all-features binary: its catalog is a superset of the pure-kernel
# one, so every workload in docs/perf/RESULTS.md — including equity.* and
# dealeval.* — is profilable. The pure-kernel binary's catalog omits them,
# and `perf run <name>` inside samply then dies with "no workload matched".
perf-profile: perf-build-all
	@if [ -z "$(WORKLOAD)" ]; then \
		echo "usage: make perf-profile WORKLOAD=<name>  (see: $(PERF_BIN_ALL) list)"; \
		exit 1; \
	fi
	samply record $(PERF_BIN_ALL) run $(WORKLOAD) --trials 50 --stdout

# Build the perf runner with every workload feature enabled, into a distinct
# target directory from the pure-kernel build. Previously both builds shared
# perf/target/release, so `perf-build-all` silently overwrote the pure-kernel
# binary; a later `perf-native` (or `perf-report`, or `perf-profile`) would
# then run the all-features binary under the pure-kernel label, writing
# results whose `features` did not match what actually produced them.
perf-build-all:
	cd perf && cargo build --release --target-dir $(PERF_TARGET_DIR_ALL) --features "equity sim"

# Measure everything, all features on. Labelled so it sits alongside the
# pure-kernel run from `make perf-native` rather than overwriting it.
perf-native-all: perf-build-all
	PKCORE_VERSION=$(PKCORE_VERSION) $(PERF_BIN_ALL) run \
		--label all-features \
		--utc "$$(date -u +%Y-%m-%dT%H:%M:%SZ)"

# Rayon pool-size sweep over the parallel workloads (design Section 5).
perf-sweep: perf-build-all
	PKCORE_VERSION=$(PKCORE_VERSION) $(PERF_BIN_ALL) run \
		--sweep --label sweep \
		--utc "$$(date -u +%Y-%m-%dT%H:%M:%SZ)"

# The same nano workloads under Criterion and Divan, for side-by-side
# comparison with the custom harness (`make perf-native`). Educational, not a
# gate — see docs/perf/HARNESS_COMPARISON.md.
perf-bench:
	cd perf && cargo bench --bench criterion
	cd perf && cargo bench --bench divan

# Lint and test the perf crate. It sits outside `make ayce`, so this keeps it
# from rotting.
perf-check:
	cd perf && cargo fmt --check
	cd perf && cargo clippy --all-targets -- -D warnings
	cd perf && cargo clippy --all-targets --features "equity sim" -- -D warnings
	cd perf && cargo build --bins --features "equity sim"
	cd perf && cargo test
	cd perf && cargo test --features "equity sim"

# cargo-fuzz targets for the card and range string parsers. fuzz/ is its own
# workspace root, like perf/. Running needs nightly and `cargo install
# cargo-fuzz`; fuzz-check builds on the pinned toolchain.
# Usage: make fuzz FUZZ_TARGET=range_strings FUZZ_SECONDS=300
FUZZ_TARGET ?= card_strings
FUZZ_SECONDS ?= 60
.PHONY: fuzz fuzz-check
fuzz:
	cd fuzz && cargo +nightly fuzz run $(FUZZ_TARGET) -- -max_total_time=$(FUZZ_SECONDS)

fuzz-check:
	cd fuzz && cargo fmt --check
	cd fuzz && cargo clippy --bins -- -D warnings

.PHONY: betterleaks
betterleaks: ## secrets scan (betterleaks); dated report under docs/betterleaks/
	./bin/secrets-scan

.PHONY: open
open: ## open the repo's website (its origin remote on GitHub) in the default browser
	@url=$$(git remote get-url origin | sed -E 's#^git@([^:]+):#https://\1/#; s#\.git$$##'); \
	echo "opening $$url"; \
	if command -v open >/dev/null 2>&1; then open "$$url"; else xdg-open "$$url"; fi
