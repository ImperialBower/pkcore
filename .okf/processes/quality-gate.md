---
type: Process
title: Quality gate
description: What make lint, make ayce, and make security-scan run, what green means, and how the secrets scan, security.yaml, and Dependabot fit in.
tags: [quality-gate, make, ci, security, dev-playbook]
timestamp: '2026-12-23T00:00:00Z'
---

# Quality gate

**Everyday gate:** `make lint` (fmt + clippy, warnings denied) plus the tests
for the code you touched. **Full local gate:** `make ayce` — fmt, actionlint,
clean build + nextest, the bare-kernel tests, serial tests, per-feature
checks, `check-purity`, the wasm check, clippy, and docs. Green means every
step exits 0. `ayce` is slow; run it only when asked or before a release.

# Security scan

`make security-scan` runs `bin/security-scan`, the one definition of the
scan. It runs `bin/secrets-scan` (betterleaks) first, then `cargo audit` and
`cargo deny check advisories`. A found secret or a missing betterleaks fails
it before the dependency checks run. `.github/workflows/security.yaml` runs
the same script on pushes to `main`, on pull requests, and daily. It is the
only security-scan workflow, and its job name, `SecurityAudit`, is a required
check in the ruleset on `main`. `make ayce` does **not** run the scan.

`make betterleaks` runs only the secrets scan. It scans the git history and
writes a dated, redacted report to `docs/betterleaks/<YYYY-MM-DD>-betterleaks.json`.
The report never holds a secret's value, so it is safe to commit.

# Dependabot

`.github/dependabot.yml` opens weekly cargo PRs (minor and patch grouped) and
monthly GitHub Actions PRs. Dependabot **alerts** are a separate GitHub repo
setting. `make security-scan` does not read them.

# make open

`make open` opens the repo's `origin` page in the browser. It is not part of
`ayce` or of any CI workflow.
