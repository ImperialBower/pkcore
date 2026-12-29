# Defect: very small or very large weights give a wrong exploitability

**File:** `docs/defects/DEFECT_069_extreme_weights_break_the_solver.md`  
**Date:** 2026-12-29  
**Severity:** Low — needs weights near the limits of `f64`  
**Status:** Fixed in `0.27.2`  
**Introduced in:** `0.26.0`  
**Fixed in:** `0.27.2` (not yet committed)  
**Found by:** the automated review of 2026-12-28 in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md); proved by a failing test

---

## Summary

`Solver::new_weighted` says that only the ratio of the weights matters. With
every weight at `1e-200`, exploitability was `NaN`. With one range at `1e308` it
was `0`, which reads as a perfect solve. There was no error.

---

## Root Cause

A pair of hands is dealt in proportion to the product of two raw weights. The
product or the total went to 0 or to infinity.

---

## Fix

Each range is divided by its largest weight before the products are made. If
every pair that can be dealt still has weight 0, `new_weighted` returns
`SolverError::Range`. `export_profile` still gives the weights as they came in.

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `the_size_of_the_weights_does_not_matter` | three extreme scales give the same bits as plain weights |
| `weights_too_small_to_add_up_are_an_error` | the error, and a spot that is still fine |

---

## Prevention

Scale numbers that only matter as a ratio before multiplying them.

---

## Affected Code

| File | Change |
|------|--------|
| `src/analysis/gto/solver.rs` | `WeightedHands::scaled`, `Solver::new_weighted` |
