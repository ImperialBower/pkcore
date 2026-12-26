# Claude Instructions for pkcore

These instructions guide Claude to generate code that aligns with our project
standards for testing, documentation, and code quality.

Everything here is what the codebase *cannot* tell you on its own. Anything
derivable by reading the code, the manifest, or `--help` has deliberately been
left out — read the repo for that.

## Project Roadmap

The long-term vision for this library — including the poker table service, web spectator app, AI agents, OTel/Langfuse observability, and all architectural decisions — is documented in [`ROADMAP.md`](./ROADMAP.md). Read it at the start of any session involving that work.

## Goal

The project goal and its deliverables are in @docs/epics/GOALS.md. Name the
deliverable (`D-n`) a task serves before you start it.

## Testing Requirements

Stricter than Rust norms — both kinds of test are required, not just one:

- **Every public function must have at least one unit test** covering the happy path
- **Every public struct/enum must have tests** validating construction, methods, and trait implementations
- **Every public function and method must include at least one doc test** demonstrating basic usage
- Include edge cases, error conditions, and boundary conditions

### Test naming and placement — differs from the Rust default

- **No `test_` prefix on test function names.** Name the function after the
  behaviour: `hand_rank_value_does_not_allocate`, not
  `test_hand_rank_value`.
- Test modules are named `<path>__<type>_tests` — e.g. `arrays__five_tests`,
  `casino__table__position_tests`.
- Each test module carries `#[allow(non_snake_case)]` paired with
  `#[cfg(test)]`, because the double-underscore module name is not snake case.
- **Colocate tests in a `#[cfg(test)]` module in the same file** rather than a
  separate `tests/` directory. Integration tests under `tests/` are the
  exception, not the default.

## Code Quality Standards

### Error Handling

- **Never use `unwrap()`, `expect()`, or `panic!()` in library code**
- Acceptable in tests; not in production code
- Prefer `Result<T, E>` over `Option<T>` for operations that can fail with meaningful errors
- Create custom error types for domain-specific errors, and implement `std::error::Error` for them
- Use `?` for error propagation in library code

### Naming

- Avoid single-letter variable names except loop indices (i, j, k)
- Use full words: `cards` not `c`, `rank` not `r`

### Trait Implementations

- Implement `Display` for user-facing types
- Implement `Debug` for all public types
- Implement `Default` for types with a sensible default
- Implement `Clone` and `Copy` when semantically appropriate
- Document non-obvious trait behaviour at the implementation

## Changelog and version — required on every change

Every change that touches code is done only when these two are done as well,
**in this order**:

1. **Bump `version` in `Cargo.toml`** by semver:
   - patch — bug fix, docs, tests, internals with no public API change
   - minor — new public API, or new behaviour that is backward compatible
   - major — any breaking change to the public API
   Then run `cargo build` so `Cargo.lock` picks up the new `pkcore` version.
2. **Add a `CHANGELOG.md` entry under that new version number**, as
   `## [X.Y.Z] - YYYY-MM-DD` with today's date — **not** under
   `## [Unreleased]`. The bump in step 1 is what names the section, so the
   heading is always a real version. Do not create or add to an `[Unreleased]`
   section; if one is already there, fold it into the version you just bumped
   to. Put the entry in the correct Keep a Changelog group (`Added`, `Changed`,
   `Fixed`, `Removed`, `Deprecated`, `Security`). Describe the behaviour that
   changed and why, not the diff. Link the EPIC or DEFECT doc when one exists.

Do not skip either step because the change "is small". A pure documentation
edit that touches no code and no public API is the only exception, and it
still gets a changelog line if it changes what a user is told.

## Rust version pins — keep them in agreement

`rust-toolchain.toml`'s `channel`, `Cargo.toml`'s `rust-version`,
`perf/Cargo.toml`'s `rust-version`, and the `make doctor` toolchain check in
the `Makefile` MUST agree. CI's `pinned` matrix entry reads
`rust-toolchain.toml` through `.github/actions/rust-toolchain`, so it follows
on its own. Whenever any one changes, verify all of them.

## Verifying a change

The norm is `make lint` plus only the tests for the code you touched, for
example `cargo test --features full --lib -- bot::draw_equity`, and any doc
tests or integration tests for that code. Do not run `make ayce` or the whole
suite unless asked; it takes too long for everyday work.

## Commands you would not guess

Default features are the lean, pure kernel (0.15.0). Plain `cargo test` skips
the YAML, bot, rayon, JSON and CSV code; use `cargo test --features full` (what
`make test` runs) for the whole suite, and `--features full` on
`cargo run --example`. These do not work as you would guess either:

```bash
make lint           # the everyday gate: fmt + clippy with warnings denied
make ayce           # the full local gate: fmt, clippy, test, docs, plus the
                    # bare-kernel test and per-feature checks CI runs.
                    # Slow: run it only when asked or before a release
make check-purity   # assert no rusqlite/zstd/termion/dotenvy leak into
                    # --no-default-features (the domain-kernel gate), and no
                    # std::fs calls in the lean builds (check-purity-fs)
make perf-check     # fmt + clippy + test the standalone perf/ crate, which
                    # sits OUTSIDE the workspace and is not covered by `ayce`
make perf-native    # measure the kernel, write docs/perf/results/
```

`perf/` is its own workspace root (empty `[workspace]` table in its
`Cargo.toml`). Run its cargo commands from inside `perf/`, never from the repo
root.

## Knowledge Base & Agent Automation (OKF)

- This project leverages the Open Knowledge Format (OKF) specification for repository context.
- System documentation, architecture maps, and schemas live in the `.okf/` directory.
- Rules & Extension: For specific automated upkeep patterns and verification constraints, Claude must read and conform to `.okf/index.md` before executing project-wide refactors.
- Validation Gate: Always execute `/okf:validate .okf --strict` to verify link mapping integrity before declaring a documentation task complete.

## Cross-repository documents

Plans that span repositories are in [`pkdocs`](https://github.com/ImperialBower/pkdocs) (`../pkdocs` when checked out beside this one), not in this repository's own docs.
