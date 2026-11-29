---
type: Decision
title: Toolchain
description: The Rust toolchain pin and the lint, supply-chain, and secrets-scan tools pkcore's gates use, with one-line reasons.
tags: [toolchain, rust, lint, security, dev-playbook]
timestamp: '2026-11-29T01:47:36Z'
---

# Toolchain

The Rust pin lives in `rust-toolchain.toml`. `Cargo.toml` and
`perf/Cargo.toml` carry the same value as `rust-version`, and `make doctor`
checks for it. CI's `pinned` matrix entry reads `rust-toolchain.toml`
through `.github/actions/rust-toolchain`. There is no `.tool-versions`.

| Tool | Version | Why |
|---|---|---|
| rust | 1.100.1 (`rust-toolchain.toml`) | One pinned toolchain for local work and the CI `pinned` job; CI also tests stable and beta. |
| rustfmt | ships with the pinned toolchain | Formatter; `make fmt`, checked by `make lint`. |
| clippy (pedantic) | ships with the pinned toolchain | Pedantic catches API-design and idiom issues `clippy::all` misses; a few justified `#[allow]`s cost less than the bugs. |
| cargo-deny | not pinned — `cargo install` | One tool for licenses, banned/duplicate crates, advisories, and source allow-listing (`deny.toml`). |
| cargo-audit | not pinned — `cargo install` | The dedicated RustSec client. `bin/security-scan` runs it next to `cargo deny check advisories`, because their data paths and update times differ. |
| cargo-watch | not pinned — `make install-watch` | Rebuild and retest on save (`make watch`). |
| betterleaks | not pinned — installed outside the toolchain (Homebrew or release binary) | Secrets scan behind `make betterleaks`, also run first by `bin/security-scan`. |

Miri is not used. It is slow, and pkcore has no `unsafe`-heavy code that
would pay for it.

The playbook's `ayce` would also run `security-scan`. pkcore's `ayce` does
not: it is a longer, repo-specific sweep, and the scan needs the network for
advisory data.
