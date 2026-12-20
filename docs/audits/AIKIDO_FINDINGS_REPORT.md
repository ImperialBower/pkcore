# Aikido Findings Report

**Compiled:** 2026-12-20, pkcore `0.25.1` (`main` @ `09cb9684`)
**Sources:** the live Aikido feed (Aikido MCP server, read 2026-12-20), and
the pkcore record: [`AIKIDO_TRIAL_EVALUATION`](AIKIDO_TRIAL_EVALUATION.md),
[`DEFECT_051`](../defects/DEFECT_051_aikido_pentest_table_guards.md),
`CHANGELOG.md` and git history.

This is the one list of everything Aikido found, in every repo and asset the
workspace covers. The live feed shows only **open** issues. A closed issue
returns `404`, so closed pkcore findings come from the repo record.

> **Headline:** pkcore has **no open Aikido issues**. All 11 pkcore findings
> are fixed. The 19 open issues are in the `bower` repo (15), the
> `electronicpanopticon.com` domain (3) and the GitHub org settings (1).

---

## 1. pkcore — all closed

| # | Aikido ID | Type | Finding | Fixed in | Record |
|---|---|---|---|---|---|
| F1 | `1156678529` | AI pentest | Gated seat (short all-in did not reopen) can still raise | `0.21.0` (PR #172) | DEFECT_051 |
| F2 | `1156678495` | AI pentest | Full-stack `Bet`/`Raise` skips the Pot-Limit / Fixed-Limit ceiling | `0.21.0` | DEFECT_051 |
| F3 | `1156678538` | AI pentest | Actions accepted after the street closes | `0.21.0` | DEFECT_051 |
| F4 | `1156678483` | AI pentest | Actions accepted before the hand starts | `0.21.0` | DEFECT_051 |
| F5 | `1156678532` | AI pentest | Equal blinds: big blind acts before UTG | `0.21.0` | DEFECT_051 |
| F6 | `1156678551` | AI pentest | `NaN` net passes the hand-history Money checks | `0.21.0`; closed by hand 2026-12-06 | DEFECT_051 |
| — | `1156678479` | AI pentest | `table0` example prints the password | `0.20.14` (PR #171); closed by hand 2026-12-06 | CHANGELOG |
| — | — | CI scan | `persist-credentials` left on in 16 workflow checkouts | `0.20.14` (PR #171) | CHANGELOG |
| — | — | CI scan | Untrusted release-tag contents run in the privileged publish job | `0.20.13` | CHANGELOG |
| — | `1155700015` | Dependency | `rand` 0.9.5 (`AIKIDO-2026-875754`) | `0.22.0` (PR #173, breaking) | Trial evaluation |
| — | `1329285080` | Dependency | New issue in `perf/Cargo.lock` (found after 2026-11-28) | Not in the open feed on 2026-12-20 | BACKLOG item 3 |

Notes:

- The `rand` finding was **never confirmed**. The only public advisory
  (`RUSTSEC-2026-0097`) lists 0.9.3+ as patched. The upgrade still cost a
  breaking release. Rule: check RustSec/GHSA before acting on an `AIKIDO-*` ID.
- A rescan does **not** close fixed issues. F6 and the password issue had to
  be closed by hand.
- Still open work: a new pentest of `main`, to prove F1–F6 do not come back
  (DEFECT_051 exit criterion 3). See `docs/BACKLOG.md` item 3.

---

## 2. bower repo (`main`) — 15 open

### Code findings

| Aikido ID | Severity | Type | Finding | Where | Fix advice |
|---|---|---|---|---|---|
| `1156678535` | 72 high | AI pentest | Untrusted output-repo Git metadata (hooks, config) runs code on push | `bower/src/forge.rs` | Push from a fresh, controlled repo; use `--no-verify`, an empty hooks path, and no system/global git config |
| `1502368002` | 70 high | SAST | Possible command injection through the `Command` API | `bower/src/runner.rs:84` | Pass structured arguments, not `format!` strings; allowlist inputs |
| `1156678481` | 52 medium | AI pentest | Tampered rendered site files are published after a marker-only freshness check | `bower/src/push.rs` | Keep a digest manifest of every published file; re-check it just before publishing |

### Dependency findings

| Aikido ID | Severity | Package | Installed → patched | Lockfile |
|---|---|---|---|---|
| `1357453687` | 70 high | `gix-fs` (GHSA-6p9q-f2xg-6pr5) | 0.22.1 → 0.23.0 | `Cargo.lock` |
| `1357453706` | 65 medium | `gix-fs` (GHSA-xw69-xv93-5fjv) | 0.22.1 → 0.24.1 | `Cargo.lock` |
| `1357453666` | 55 medium | `gix-commitgraph` (GHSA-989c-xj77-266r) | 0.39.0 → 0.42.0 | `Cargo.lock` |
| `1155693397` | 37 low | `rand` (AIKIDO-2026-875754) | 0.9.5 → 0.10.2 | `Cargo.lock` |
| `1155693448` | 37 low | `rand` (AIKIDO-2026-875754) | 0.9.5 → 0.10.2 | `docs/spikes/figures/m6-wasm-js/Cargo.lock` |
| `1155692379` | 35 low | `heapless` (AIKIDO-2025-10808) | 0.8.0 → 0.9.2 | `Cargo.lock` |
| `1357453731` | 25 low | `gix-mailmap` (GHSA-pmpw-wwcm-r8rc) | 0.34.1 → 0.35.0 | `Cargo.lock` |
| `1427596520` | 20 low | `smallvec` (GHSA-95wf-3g22-8397) | 1.15.2 → 2.0.0-rc.2 | `Cargo.lock` |
| `1357453634` | 20 low | `bumpalo` (GHSA-j7wg-xg3h-2pr6) | 3.20.3 → 3.20.4 | `Cargo.lock` |
| `1357453754` | 20 low | `bumpalo` (GHSA-j7wg-xg3h-2pr6) | 3.20.3 → 3.20.4 | `books/hello-playbook/figures/m7-rust-svg/Cargo.lock` |
| `1357453775` | 20 low | `bumpalo` (GHSA-j7wg-xg3h-2pr6) | 3.20.3 → 3.20.4 | `docs/spikes/figures/m6-wasm-js/Cargo.lock` |
| `1357453610` | 20 low | `bit-vec` (CVE-2026-68510) | 0.8.0 → 0.10.0 | `Cargo.lock` |

Notes:

- The three `gix-*` issues likely clear with one `gix` upgrade.
- `smallvec` 2.0.0-rc.2 is a release candidate. Check the advisory first.
- `rand` here is the same unconfirmed `AIKIDO-*` ID as in pkcore.

---

## 3. electronicpanopticon.com — 3 open

| Aikido ID | Severity | Finding | Fix advice |
|---|---|---|---|
| `1507813820` | 91 critical | No `Content-Security-Policy` header | Set a CSP header on the server or CDN |
| `1507813825` | 89 high | No `Strict-Transport-Security` (HSTS) header | Send a valid HSTS header |
| `1507813815` | 50 medium | No anti-clickjacking header | Set `X-Frame-Options: DENY` or CSP `frame-ancestors` |

One CSP header with `frame-ancestors 'none'` clears two of the three.

---

## 4. GitHub org settings — 1 open

| Aikido ID | Severity | Finding | Fix advice |
|---|---|---|---|
| `1156606528` | 60 medium | No IP allow list on the org (title shows "Unknown") | Enable the IP allow list. Needs GitHub Enterprise Cloud, so for a solo org this is likely an ignore |

---

## Links

Every issue opens at `https://app.aikido.dev/issues/single/<Aikido ID>`.
